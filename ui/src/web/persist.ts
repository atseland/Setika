// Webappen husker dokumentet per fane (V1, E36 (1), docs/webapp.md «Lagring per fane»). Kopien
// motoren tar etter hver endring (`Snapshot`) legges i IndexedDB under id-en til fanen. Id-en ligger i
// `sessionStorage`, som følger fanen gjennom omlasting men ikke deles med andre faner og dør med
// fanen. En fane som lever, holder en Web Lock med id-en (den slippes av seg selv ved lukking og
// krasj), så en annen fane ser forskjell på en åpen fane og en forlatt kopi. `pagehide` skriver
// en markør i `localStorage` (synkron, ferdig før siden er borte); den skiller lukking fra krasj:
// etter en omlasting finner den nye siden markøren og tar kopien tilbake. Ellers betyr markøren slett,
// aldri vis: en lukket fane som åpnes igjen, og neste oppstart etter en lukking. Uten markør (krasj)
// tilbys kopien som gjenoppretting.
import type { Snapshot } from "./protocol";

/** Mest antall forlatte kopier (fra krasj) som beholdes; de eldste slettes først. */
export const MAX_ORPHANS = 5;
/** Mest samlet størrelse på de forlatte kopiene, i byte. */
export const MAX_ORPHAN_BYTES = 128 * 1024 * 1024;
/** Forlatte kopier sist skrevet for lenger siden enn dette, slettes (brukerens valg 2026-12-15, Q41). */
export const MAX_ORPHAN_AGE_MS = 24 * 60 * 60 * 1000;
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
/** Markøren til en fane som lever: like lang som tidsstemplet, så det får plass også i et fullt lager. */
const ALIVE = "0".repeat(13);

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
    opening.onerror = () => failed(opening.error ?? new Error("idb-open-failed"));
    opening.onblocked = () => failed(new Error("IndexedDB er blokkert"));
  });
  return database;
}

async function store(mode: IDBTransactionMode) {
  return (await db()).transaction(STORE, mode).objectStore(STORE);
}

async function put(record: Stored) {
  const transaction = (await db()).transaction(STORE, "readwrite");
  transaction.objectStore(STORE).put(record);
  await new Promise<void>((done, failed) => {
    transaction.oncomplete = () => done();
    transaction.onerror = () => failed(transaction.error ?? new Error("idb-store-failed"));
    transaction.onabort = () => failed(transaction.error ?? new Error("lagringen ble avbrutt"));
  });
}

async function remove(keys: string[]) {
  if (keys.length === 0) return;
  const transaction = (await db()).transaction(STORE, "readwrite");
  for (const key of keys) transaction.objectStore(STORE).delete(key);
  await new Promise<void>((done, failed) => {
    transaction.oncomplete = () => done();
    transaction.onerror = () => failed(transaction.error ?? new Error("idb-delete-failed"));
    transaction.onabort = () => failed(transaction.error ?? new Error("slettingen ble avbrutt"));
  });
}

const keysOf = (tab: string) => [tab, `${tab}/rescue`];

/** Kopiene til `tab` slik de ligger nå. */
async function read(tab: string): Promise<Stored[]> {
  const objects = await store("readonly");
  const found = await Promise.all(
    keysOf(tab).map((key) => request<Stored | undefined>(objects.get(key))),
  );
  return found.filter((record) => record !== undefined);
}

/** Slett kopiene til `tab`, og markøren først når de er borte. Kalles med låsen til `tab`. */
async function drop(tab: string) {
  await remove(keysOf(tab));
  unmark(tab);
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
    return text === null || text === ALIVE ? null : Number(text) || 0;
  } catch {
    return null;
  }
}

/** Skriv markøren: forlatt nå, eller i live. `false` når den ikke lar seg skrive. */
function mark(tab: string, closed: boolean): boolean {
  try {
    localStorage.setItem(CLOSED_PREFIX + tab, closed ? String(Date.now()) : ALIVE);
    return true;
  } catch {
    return false;
  }
}

function unmark(tab: string) {
  try {
    localStorage.removeItem(CLOSED_PREFIX + tab);
  } catch {
    // Markøren blir stående; kopiene den gjelder, er slettet.
  }
}

/** Alle markører, så de som mangler en kopi, også kan ryddes. */
function markedTabs(): string[] {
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

/** Er denne siden en omlasting (ikke en lukket fane åpnet igjen, eller navigert tilbake til)? */
const reloaded = () =>
  (performance.getEntriesByType("navigation")[0] as PerformanceNavigationTiming | undefined)
    ?.type === "reload";

/**
 * Finn denne fanens id og kopier, og de forlatte kopiene. En omlasting har markøren fra `pagehide` og
 * beholder id-en og kopiene. Har en side med markør kommet tilbake på annet vis, slettes kopiene.
 * Ellers (ny fane, duplisert fane, krasj) får fanen en ny id. Avvises når lageret eller markøren ikke
 * kan brukes: da huskes ingenting.
 */
export async function openTab(): Promise<Opened> {
  await db();
  let tab = sessionTab();
  let release: (() => void) | null = null;
  let resumed: Stored[] = [];
  if (tab !== null && closedAt(tab) !== null) {
    release = await hold(tab, RELOAD_WAIT_MS);
    if (release) {
      if (reloaded()) resumed = await read(tab);
      else await drop(tab);
    }
  }
  if (!release) {
    tab = newTab();
    release = await hold(tab);
  }
  if (!tab || !release) throw new Error("tab-lock-missing");
  // Uten markør ville en lukking sett ut som et krasj, og lukket arbeid blitt tilbudt neste elev.
  if (!mark(tab, false)) throw new Error("tab-marker-unwritable");
  rememberTab(tab);
  const mine = tab;
  // Siden går bort: sett markøren (synkront). Går ikke det, slettes kopien, så langt nettleseren
  // rekker. Kommer siden tilbake fra hurtigbufferen, lever den igjen.
  addEventListener("pagehide", (event) => {
    if (!event.persisted && !mark(mine, true)) void remove(keysOf(mine)).catch(console.warn);
  });
  addEventListener("pageshow", (event) => {
    if (event.persisted) mark(mine, false);
  });
  const { orphans, removed } = await sweep(mine);
  setInterval(() => void sweepClosed(mine).catch(console.warn), SWEEP_EVERY_MS);
  return { tab: mine, resumed, orphans, removed };
}

/** Er `tab` lukket så lenge at den ikke lenger kan være midt i en omlasting? */
function closedForGood(tab: string): boolean {
  const closed = closedAt(tab);
  return closed !== null && Date.now() - closed >= CLOSED_GRACE_MS;
}

/** Slett kopiene til lukkede faner, uten å lese dem: kalles av en åpen fane med jevne mellomrom. */
async function sweepClosed(me: string) {
  for (const tab of markedTabs()) {
    if (tab === me || !closedForGood(tab)) continue;
    const release = await hold(tab);
    if (!release) continue;
    if (closedForGood(tab)) await drop(tab).catch(console.warn);
    release();
  }
}

/** Låsene til kopiene som tilbys i denne fanen. */
const offered: (() => void)[] = [];
/** Slipp de tilbudte kopiene, så en annen fane kan tilby dem. */
export const releaseOrphans = () => {
  for (const release of offered.splice(0)) release();
};

/**
 * Rydd kopiene til faner som ikke lever. Kopier til lukkede faner (markør) slettes når markøren er
 * eldre enn `CLOSED_GRACE_MS`. Kopier uten markør (krasj) samles til gjenoppretting, med grensene
 * øverst; de som ikke har noe ulagret, slettes. Låsen til en samlet kopi holdes til eleven har svart.
 */
async function sweep(me: string): Promise<{ orphans: Stored[]; removed: number }> {
  const keys = (await request((await store("readonly")).getAllKeys())) as string[];
  const tabs = new Set([...keys.map((key) => key.split("/")[0] ?? key), ...markedTabs()]);
  tabs.delete(me);
  const found: { tab: string; records: Stored[]; release: () => void }[] = [];
  let removed = 0;
  for (const tab of tabs) {
    const release = await hold(tab);
    if (!release) continue; // Fanen lever.
    // Lest etter at låsen er tatt: en annen side kan ha slettet kopiene i mellomtiden, og da er
    // markøren borte, så en gammel liste ville sett ut som et krasj.
    const records = await read(tab);
    const closed = closedAt(tab);
    const clean = records.every((record) => !record.rescue && !record.copy.dirty);
    if (closed === null && !clean) {
      found.push({ tab, records, release });
      continue;
    }
    // Lukket, eller ingenting ulagret: en tom eller lagret fane som krasjet, har ingenting å
    // gjenopprette.
    if (closed === null || closedForGood(tab)) await drop(tab).catch(console.warn);
    release();
  }
  const newest = (records: Stored[]) => Math.max(...records.map((record) => record.savedAt));
  const size = (records: Stored[]) => records.reduce((sum, record) => sum + record.bytes, 0);
  found.sort((a, b) => newest(b.records) - newest(a.records));
  const orphans: Stored[] = [];
  let count = 0;
  let bytes = 0;
  for (const entry of found) {
    const tooOld = Date.now() - newest(entry.records) > MAX_ORPHAN_AGE_MS;
    const tooMany = count >= MAX_ORPHANS;
    const tooBig = bytes + size(entry.records) > MAX_ORPHAN_BYTES;
    if (tooOld || tooMany || tooBig) {
      await drop(entry.tab).catch(console.warn);
      entry.release();
      removed += entry.records.length;
    } else {
      orphans.push(...entry.records);
      offered.push(entry.release);
      count++;
      bytes += size(entry.records);
    }
  }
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
  const record = stored(tab, copy, rescue, reason);
  waiting.set(record.key, record);
  void drain();
}

const stored = (tab: string, copy: Snapshot, rescue: boolean, reason?: string): Stored => ({
  key: rescue ? `${tab}/rescue` : tab,
  tab,
  rescue,
  copy,
  reason,
  savedAt: Date.now(),
  bytes: copy.document.byteLength,
});

/**
 * Flytt kopien under nøkkelen `from` til `tab` (`rescue` som i [`storeCopy`]) i én transaksjon:
 * feiler skrivingen (fullt lager), står originalen, og kallet avvises.
 */
export async function moveCopy(
  from: string,
  tab: string,
  copy: Snapshot,
  rescue = false,
  reason?: string,
) {
  const moved = stored(tab, copy, rescue, reason);
  // Ventende skrivinger under nøklene gjelder det som ligger der nå.
  waiting.delete(moved.key);
  waiting.delete(from);
  const transaction = (await db()).transaction(STORE, "readwrite");
  const objects = transaction.objectStore(STORE);
  objects.put(moved);
  objects.delete(from);
  await new Promise<void>((done, failed) => {
    transaction.oncomplete = () => done();
    transaction.onerror = () => failed(transaction.error ?? new Error("idb-store-failed"));
    transaction.onabort = () => failed(transaction.error ?? new Error("idb-store-failed"));
  });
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
