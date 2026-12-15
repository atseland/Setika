// Webappen husker dokumentet per fane (V1, E36 (1), docs/webapp.md «Lagring per fane»). Kopien
// motoren tar etter hver endring (`Snapshot`) legges i IndexedDB under id-en til fanen. Id-en ligger i
// `sessionStorage`, som følger fanen gjennom omlasting men ikke deles med andre faner og dør med
// fanen. En fane som lever, holder en Web Lock med id-en (den slippes av seg selv ved lukking og
// krasj), så en annen fane ser forskjell på en åpen fane og en forlatt kopi. `pagehide` skriver
// en markør i `localStorage` (synkron, ferdig før siden er borte); den skiller lukking fra krasj:
// etter en omlasting finner den nye siden markøren og tar kopien tilbake, etter en lukking sletter
// neste oppstart kopien, og uten markør (krasj) tilbys den som gjenoppretting.
import type { Snapshot } from "./protocol";

/** Mest antall forlatte kopier (fra krasj) som beholdes; de eldste slettes først. */
export const MAX_ORPHANS = 5;
/** Mest samlet størrelse på de forlatte kopiene, i byte. */
export const MAX_ORPHAN_BYTES = 128 * 1024 * 1024;
/** Så gamle forlatte kopier slettes (skolemaskiner deles). */
export const MAX_ORPHAN_AGE_MS = 14 * 24 * 60 * 60 * 1000;
/** Så lenge en markør fra `pagehide` venter før kopien slettes: en annen fane kan være midt i en omlasting. */
const CLOSED_GRACE_MS = 60 * 1000;
/** Så ofte en åpen fane rydder kopiene til lukkede faner. */
const SWEEP_EVERY_MS = 60 * 1000;
/** Så lenge en omlastet side venter på at den forrige siden slipper låsen. */
const RELOAD_WAIT_MS = 2000;

const DB_NAME = "skolecas-web";
const STORE = "copies";
const TAB_KEY = "skolecas.tab";
const CLOSED_PREFIX = "skolecas.closed.";
const LOCK_PREFIX = "skolecas-tab-";

/**
 * En lagret kopi. `rescue`: kopien en ny motor ikke fikk bygd opp (`rescued` i `engine.ts`); den
 * lastes bare ned, og `reason` er grunnen eleven fikk.
 */
export type Stored = {
  key: string;
  tab: string;
  rescue: boolean;
  copy: Snapshot;
  reason?: string;
  savedAt: number;
  bytes: number;
};

export type Opened = {
  /** Id-en til denne fanen. */
  tab: string;
  /** Kopiene denne fanen hadde før omlastingen (ingen uten omlasting). */
  resumed: Stored[];
  /** Kopier fra faner som krasjet, nyeste først. */
  orphans: Stored[];
  /** Hvor mange kopier som ble slettet mot grensene over (antall, størrelse, alder). */
  removed: number;
};

// --- IndexedDB -------------------------------------------------------------------------------

const request = <T>(operation: IDBRequest<T>) =>
  new Promise<T>((done, failed) => {
    operation.onsuccess = () => done(operation.result);
    operation.onerror = () => failed(operation.error ?? new Error("IndexedDB-feil"));
  });

let database: Promise<IDBDatabase> | undefined;
function db(): Promise<IDBDatabase> {
  database ??= new Promise((done, failed) => {
    if (typeof indexedDB === "undefined") return failed(new Error("IndexedDB finnes ikke"));
    const opening = indexedDB.open(DB_NAME, 1);
    opening.onupgradeneeded = () => {
      opening.result.createObjectStore(STORE, { keyPath: "key" });
    };
    opening.onsuccess = () => done(opening.result);
    opening.onerror = () => failed(opening.error ?? new Error("kunne ikke åpne IndexedDB"));
    opening.onblocked = () => failed(new Error("IndexedDB er blokkert"));
  });
  return database;
}

async function store(mode: IDBTransactionMode) {
  return (await db()).transaction(STORE, mode).objectStore(STORE);
}

const readAll = async (): Promise<Stored[]> => request((await store("readonly")).getAll());

async function put(record: Stored) {
  const transaction = (await db()).transaction(STORE, "readwrite");
  transaction.objectStore(STORE).put(record);
  await new Promise<void>((done, failed) => {
    transaction.oncomplete = () => done();
    transaction.onerror = () => failed(transaction.error ?? new Error("kunne ikke lagre kopien"));
    transaction.onabort = () => failed(transaction.error ?? new Error("lagringen ble avbrutt"));
  });
}

async function remove(keys: string[]) {
  if (keys.length === 0) return;
  const transaction = (await db()).transaction(STORE, "readwrite");
  for (const key of keys) transaction.objectStore(STORE).delete(key);
  await new Promise<void>((done, failed) => {
    transaction.oncomplete = () => done();
    transaction.onerror = () => failed(transaction.error ?? new Error("kunne ikke slette kopien"));
    transaction.onabort = () => failed(transaction.error ?? new Error("slettingen ble avbrutt"));
  });
}

// --- Fane-id, markør og låser ----------------------------------------------------------------

const newTab = () => crypto.randomUUID();

function sessionTab(): string | null {
  try {
    return sessionStorage.getItem(TAB_KEY);
  } catch {
    return null;
  }
}

function rememberTab(tab: string) {
  try {
    sessionStorage.setItem(TAB_KEY, tab);
  } catch {
    // Uten sessionStorage får hver omlasting en ny id, og kopien tilbys som gjenoppretting.
  }
}

/** Når siden sist ble forlatt, eller `null` (siden lever, eller den krasjet). */
function closedAt(tab: string): number | null {
  try {
    const text = localStorage.getItem(CLOSED_PREFIX + tab);
    return text === null ? null : Number(text) || 0;
  } catch {
    return null;
  }
}

function setClosed(tab: string, closed: boolean) {
  try {
    if (closed) localStorage.setItem(CLOSED_PREFIX + tab, String(Date.now()));
    else localStorage.removeItem(CLOSED_PREFIX + tab);
  } catch {
    // Uten localStorage ser en lukking ut som et krasj, og kopien tilbys.
  }
}

/** Alle markører, så de som mangler en kopi, også kan ryddes. */
function closedTabs(): string[] {
  try {
    return Object.keys(localStorage)
      .filter((key) => key.startsWith(CLOSED_PREFIX))
      .map((key) => key.slice(CLOSED_PREFIX.length));
  } catch {
    return [];
  }
}

/**
 * Hold låsen til `tab` til den returnerte funksjonen kalles (eller siden er borte). `null` når en
 * annen side har den. `wait`: vent så lenge på at en side som er i ferd med å forsvinne, slipper den.
 */
function hold(tab: string, wait = 0): Promise<(() => void) | null> {
  const locks = navigator.locks;
  return new Promise((done) => {
    let release = () => {};
    const held = new Promise<void>((resolve) => (release = resolve));
    const options: LockOptions =
      wait > 0 ? { signal: AbortSignal.timeout(wait) } : { ifAvailable: true };
    locks
      .request(LOCK_PREFIX + tab, options, (lock) => {
        if (!lock) {
          done(null);
          return undefined;
        }
        done(release);
        return held;
      })
      .catch(() => done(null));
  });
}

// --- Oppstart og rydding ---------------------------------------------------------------------

/**
 * Finn denne fanens id og kopier, og de forlatte kopiene. En omlasting har markøren fra `pagehide` og
 * beholder id-en; ellers (ny fane, duplisert fane, krasj) får fanen en ny id.
 */
export async function openTab(): Promise<Opened> {
  await db();
  let tab = sessionTab();
  let release: (() => void) | null = null;
  let resumed: Stored[] = [];
  if (tab !== null && closedAt(tab) !== null) {
    release = await hold(tab, RELOAD_WAIT_MS);
    if (release) {
      resumed = (await readAll()).filter((record) => record.tab === tab);
      setClosed(tab, false);
    }
  }
  if (!release) {
    tab = newTab();
    release = await hold(tab);
  }
  if (!tab || !release) throw new Error("fikk ikke låsen til fanen");
  rememberTab(tab);
  const mine = tab;
  // Siden går bort: sett markøren (synkront). Kommer siden tilbake fra hurtigbufferen, fjernes den.
  addEventListener("pagehide", (event) => {
    if (!event.persisted) setClosed(mine, true);
  });
  addEventListener("pageshow", (event) => {
    if (event.persisted) setClosed(mine, false);
  });
  const { orphans, removed } = await sweep(mine);
  setInterval(() => void sweepClosed(mine).catch(console.warn), SWEEP_EVERY_MS);
  return { tab: mine, resumed, orphans, removed };
}

/** Er `tab` en lukket fane (markør, lås ledig) som ikke lenger kan komme tilbake som en omlasting? */
async function closedForGood(tab: string): Promise<boolean> {
  const closed = closedAt(tab);
  if (closed === null || Date.now() - closed < CLOSED_GRACE_MS) return false;
  const release = await hold(tab);
  if (!release) return false;
  setClosed(tab, false);
  release();
  return true;
}

/** Slett kopiene til lukkede faner, uten å lese dem: kalles av en åpen fane med jevne mellomrom. */
async function sweepClosed(me: string) {
  const keys = (await request((await store("readonly")).getAllKeys())) as string[];
  const tabs = new Set(keys.map((key) => key.split("/")[0] ?? key));
  const doomed: string[] = [];
  for (const tab of new Set([...tabs, ...closedTabs()])) {
    if (tab === me || !(await closedForGood(tab))) continue;
    doomed.push(...keys.filter((key) => key === tab || key === `${tab}/rescue`));
  }
  await remove(doomed);
}

/**
 * Rydd kopiene til faner som ikke lever. Kopier til lukkede faner (markør) slettes når markøren er
 * eldre enn `CLOSED_GRACE_MS`. Med `collect` samles også kopier uten markør (krasj) til gjenoppretting,
 * med grensene øverst; de som ikke har noe ulagret, slettes. Låsen til en samlet kopi holdes til
 * eleven har svart.
 */
async function sweep(me: string): Promise<{ orphans: Stored[]; removed: number }> {
  const all = (await readAll()).filter((record) => record.tab !== me);
  const byTab = new Map<string, Stored[]>();
  for (const record of all) byTab.set(record.tab, [...(byTab.get(record.tab) ?? []), record]);
  const found: { tab: string; records: Stored[]; release: () => void }[] = [];
  const doomed: string[] = [];
  let removed = 0;
  for (const [tab, records] of byTab) {
    const release = await hold(tab);
    if (!release) continue; // Fanen lever.
    const closed = closedAt(tab);
    if (closed !== null) {
      if (Date.now() - closed < CLOSED_GRACE_MS) {
        release();
        continue;
      }
      doomed.push(...records.map((record) => record.key));
      setClosed(tab, false);
      release();
    } else if (records.every((record) => !record.rescue && !record.copy.dirty)) {
      // Ingenting ulagret: en tom eller lagret fane som krasjet, har ingenting å gjenopprette.
      doomed.push(...records.map((record) => record.key));
      release();
    } else found.push({ tab, records, release });
  }
  for (const tab of closedTabs()) if (!byTab.has(tab) && tab !== me) setClosed(tab, false);
  const newest = (records: Stored[]) => Math.max(...records.map((record) => record.savedAt));
  const size = (records: Stored[]) => records.reduce((sum, record) => sum + record.bytes, 0);
  found.sort((a, b) => newest(b.records) - newest(a.records));
  const kept: typeof found = [];
  let bytes = 0;
  for (const entry of found) {
    const tooOld = Date.now() - newest(entry.records) > MAX_ORPHAN_AGE_MS;
    const tooMany = kept.length >= MAX_ORPHANS;
    const tooBig = bytes + size(entry.records) > MAX_ORPHAN_BYTES;
    if (tooOld || tooMany || tooBig) {
      doomed.push(...entry.records.map((record) => record.key));
      entry.release();
      removed += entry.records.length;
    } else {
      kept.push(entry);
      bytes += size(entry.records);
    }
  }
  await remove(doomed);
  const orphans = kept.flatMap((entry) => entry.records);
  orphans.sort((a, b) => b.savedAt - a.savedAt);
  return { orphans, removed };
}

// --- Skriving --------------------------------------------------------------------------------

const waiting = new Map<string, Stored>();
let writing = false;
let failure: (reason: unknown) => void = () => {};
/** `handler` kalles når en kopi ikke lot seg skrive (f.eks. fullt lager). */
export const onStoreFailure = (handler: (reason: unknown) => void) => void (failure = handler);

/**
 * Skriv kopien av dokumentet for `tab` (`rescue`: kopien en ny motor ikke fikk bygd opp). Skrivinger
 * som venter på en tidligere, slås sammen: bare den nyeste for hver nøkkel skrives.
 */
export function storeCopy(tab: string, copy: Snapshot, rescue = false, reason?: string) {
  const key = rescue ? `${tab}/rescue` : tab;
  waiting.set(key, {
    key,
    tab,
    rescue,
    copy,
    reason,
    savedAt: Date.now(),
    bytes: copy.document.byteLength,
  });
  void drain();
}

async function drain() {
  if (writing) return;
  writing = true;
  try {
    while (waiting.size > 0) {
      const [key, record] = waiting.entries().next().value as [string, Stored];
      waiting.delete(key);
      try {
        await put(record);
      } catch (reason) {
        failure(reason);
      }
    }
  } finally {
    writing = false;
  }
}

/** Slett kopiene som er skrevet eller venter for `tab` og `rescue`. */
export async function dropCopy(tab: string, rescue: boolean) {
  const key = rescue ? `${tab}/rescue` : tab;
  waiting.delete(key);
  await remove([key]);
}

/** Slett en forlatt kopi (eleven har gjenopprettet eller forkastet den). */
export const dropOrphan = (orphan: Stored) => remove([orphan.key]);
