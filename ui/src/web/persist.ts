// Webappen husker dokumentet per fane (V1, E36 (1), docs/webapp.md «Lagring per fane»). Kopien
// motoren tar etter hver endring (`Snapshot`) legges i IndexedDB under id-en til fanen. Id-en ligger i
// `sessionStorage`, som følger fanen gjennom omlasting men ikke deles med andre faner og dør med
// fanen. En fane som lever, holder en Web Lock med id-en (den slippes av seg selv ved lukking og
// krasj), så en annen fane ser forskjell på en åpen fane og en forlatt kopi. `pagehide` skriver
// en markør i `localStorage` (synkron, ferdig før siden er borte); den skiller lukking fra krasj:
// etter en omlasting (også når samme adresse lastes på nytt i fanen, se `sameAddressAgain`) finner
// den nye siden markøren og tar kopien tilbake. Ellers betyr markøren slett,
// aldri vis: en lukket fane som åpnes igjen, og neste oppstart etter en lukking. Uten markør tilbys
// kopien som gjenoppretting, men fanen kan leve: nettleseren kan ha lagt den bort for å spare minne,
// uten `pagehide` og uten lås. Andre faner verken sletter eller flytter derfor kopien; de kopierer og
// skjuler den, og bare alderen sletter.
import { inSeb } from "../shared/seb";
import type { Snapshot } from "./protocol";

/** Mest antall forlatte kopier (fra krasj) som tilbys, de nyeste først. */
export const MAX_ORPHANS = 5;
/** Forlatte kopier sist skrevet for lenger siden enn dette, slettes (brukerens valg 2026-12-15, Q41). */
export const MAX_ORPHAN_AGE_MS = 24 * 60 * 60 * 1000;
/** Så lenge en markør fra `pagehide` venter før kopien slettes: en annen fane kan være midt i en omlasting. */
const CLOSED_GRACE_MS = 60 * 1000;
/** Så ofte en åpen fane rydder kopiene til lukkede faner. */
const SWEEP_EVERY_MS = 60 * 1000;
/** Så lenge en omlastet side venter på at den forrige siden slipper låsen. */
const RELOAD_WAIT_MS = 2000;
/**
 * Så mye lageret kan holde før skjulte kopier (forkastet eller gjenopprettet i en annen fane) slettes,
 * de eldste først (E89, forslag fra implementereren). Andre kopier slettes aldri for plassens skyld.
 */
export const MAX_STORED_BYTES = 100 * 1024 * 1024;

const DB_NAME = "setika-web";
const STORE = "copies";
const TAB_KEY = "setika.tab";
/** I `sessionStorage`: historikkens lengde og stien da siden sist ble forlatt. */
const LEFT_KEY = "setika.left";
const CLOSED_PREFIX = "setika.closed.";
/**
 * `setika.stale.<id>`: siden ble forlatt etter Ny eller Åpne før kopien av det nye dokumentet var
 * skrevet, så kopien som ligger, er av dokumentet eleven la bort (E86 (2)).
 */
const STALE_PREFIX = "setika.stale.";
/** `window.name` i en fane appen har gitt id: følger fanen gjennom omlasting, men ikke til en ny fane. */
const NAME_PREFIX = "setika-tab:";
const LOCK_PREFIX = "setika-tab-";
/** `setika.hidden.<nøkkel>`: `savedAt` til versjonen av en forlatt kopi som ikke skal tilbys mer. */
const HIDDEN_PREFIX = "setika.hidden.";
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
  /** `performance.now()` da kopien ble laget i denne siden (sammenlignes med `replacedAt`). */
  made?: number;
};

export type Opened = {
  /** Id-en til denne fanen. */
  tab: string;
  /** Kopiene denne fanen hadde før omlastingen (ingen uten omlasting). */
  resumed: Stored[];
  /** Kopier fra faner som krasjet, nyeste først. */
  orphans: Stored[];
  /** Hvor mange kopier som ville blitt tilbudt, men var for gamle og ble slettet. */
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
  unhide(tab);
  unstale(tab);
}

/** Ikke tilby denne kopien igjen. Selve kopien røres ikke (F11). */
export function hideCopy(orphan: Stored) {
  try {
    localStorage.setItem(HIDDEN_PREFIX + orphan.key, String(orphan.savedAt));
  } catch {
    // Da tilbys den igjen.
  }
}

/** Er denne versjonen av kopien skjult? En nyere fra fanen den tilhører, er det ikke. */
const hidden = (record: Stored): boolean => hiddenAt(record.key) === String(record.savedAt);

function hiddenAt(key: string): string | null {
  try {
    return localStorage.getItem(HIDDEN_PREFIX + key);
  } catch {
    return null;
  }
}

function unstale(tab: string) {
  try {
    localStorage.removeItem(STALE_PREFIX + tab);
  } catch {
    // Markøren gjelder en kopi som er borte.
  }
}

/** Ble siden forlatt mens kopien var av dokumentet før Ny eller Åpne? */
function stale(tab: string): boolean {
  try {
    return localStorage.getItem(STALE_PREFIX + tab) !== null;
  } catch {
    return false;
  }
}

function unhide(tab: string) {
  try {
    for (const key of keysOf(tab)) localStorage.removeItem(HIDDEN_PREFIX + key);
  } catch {
    // Uten localStorage er ingenting skjult.
  }
}

// --- Fane-id, markør og låser ----------------------------------------------------------------

const newTab = () => crypto.randomUUID();

function sessionTab(): string | null {
  try {
    const tab = sessionStorage.getItem(TAB_KEY);
    // En fane åpnet med `window.open` arver `sessionStorage`, også id-en og `setika.left`, men ikke
    // `window.name` (E86 (1)). Den er en ny fane.
    if (tab !== null && window.opener != null && window.name !== NAME_PREFIX + tab) return null;
    return tab;
  } catch {
    return null;
  }
}

function rememberTab(tab: string) {
  try {
    sessionStorage.setItem(TAB_KEY, tab);
    window.name = NAME_PREFIX + tab;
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

const navigationType = () =>
  (performance.getEntriesByType("navigation")[0] as PerformanceNavigationTiming | undefined)?.type;

/** Er denne siden en omlasting (ikke en lukket fane åpnet igjen, eller navigert tilbake til)? */
const reloaded = () => navigationType() === "reload";

/** Husk hvor siden ble forlatt fra, til `sameAddressAgain`. */
function leave() {
  try {
    sessionStorage.setItem(LEFT_KEY, `${history.length} ${location.pathname}`);
  } catch {
    // Da regnes en ny lasting av samme adresse ikke som en omlasting.
  }
}

/**
 * Er samme adresse lastet på nytt i fanen uten å være en omlasting? Safe Exam Browser laster med
 * `load(url)` (Reload og Cmd+R), og Enter i adressefeltet gjør det samme; nettleseren melder
 * `navigate`. Kravene: siden ble forlatt nettopp (markøren er fersk) fra denne stien, og historikken
 * har høyst fått ett innslag til. Går eleven til en annen side og tilbake, har den fått to.
 */
function sameAddressAgain(tab: string): boolean {
  if (navigationType() !== "navigate" || closedForGood(tab)) return false;
  try {
    const [length, path] = (sessionStorage.getItem(LEFT_KEY) ?? "").split(" ");
    return path === location.pathname && history.length - Number(length) <= 1;
  } catch {
    return false;
  }
}

/** Laster nettleseren en fane den la bort for å spare minne (Chromium)? */
const discarded = () => (document as Document & { wasDiscarded?: boolean }).wasDiscarded === true;

/**
 * Finn denne fanens id og kopier, og de forlatte kopiene. Samme fane (id-en i `sessionStorage`, og
 * låsen ledig) tar sine egne kopier tilbake: etter en omlasting, et krasj, eller når nettleseren
 * hadde lagt den bort. Har den markøren uten å være noen av delene, er den lukket og åpnet igjen, og
 * kopiene slettes. Ellers (ny fane, duplisert fane) får fanen en ny id. Avvises når lageret eller
 * markøren ikke kan brukes: da huskes ingenting.
 */
export async function openTab(): Promise<Opened> {
  await db();
  let tab = sessionTab();
  let release: (() => void) | null = null;
  let resumed: Stored[] = [];
  if (tab !== null) {
    release = await hold(tab, RELOAD_WAIT_MS);
    if (release) {
      if (closedAt(tab) === null || reloaded() || discarded() || sameAddressAgain(tab)) {
        resumed = await read(tab);
        unhide(tab);
        if (stale(tab)) {
          // Kopien er av dokumentet før Ny eller Åpne: ikke hent det fram igjen.
          await remove([tab]);
          resumed = resumed.filter((record) => record.rescue);
          unstale(tab);
        }
      } else await drop(tab);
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
    leave();
    if (staleCopy) markStale(mine);
    if (!event.persisted && !mark(mine, true)) void remove(keysOf(mine)).catch(console.warn);
  });
  addEventListener("pageshow", (event) => {
    if (event.persisted) mark(mine, false);
  });
  const { orphans, removed } = await sweep(mine);
  setInterval(() => void sweepClosed(mine).catch(console.warn), SWEEP_EVERY_MS);
  // SEB tømmer `sessionStorage` mellom to elever, men ikke IndexedDB: der tilbys ingen andres kopi.
  if (inSeb()) return { tab: mine, resumed, orphans: [], removed: 0 };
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
  if ((await usage()) > MAX_STORED_BYTES) await trim(me);
}

/** Hvor mye nettstedet har lagret, så langt nettleseren sier det (0 når den ikke sier det). */
async function usage(): Promise<number> {
  try {
    // Mangler i eldre nettlesere og i testene.
    return (await (navigator.storage as StorageManager | undefined)?.estimate())?.usage ?? 0;
  } catch {
    return 0;
  }
}

/**
 * Hold lageret under `MAX_STORED_BYTES` ved å slette skjulte kopier, de eldste først (E89). En skjult
 * kopi har eleven forkastet eller gjenopprettet i en annen fane; en nyere versjon fra fanen den
 * tilhører, er ikke skjult og røres ikke. Slettes med låsen til fanen, og bare når kopien fortsatt
 * er den som ble skjult.
 */
async function trim(me: string) {
  const all: { key: string; tab: string; savedAt: number; bytes: number }[] = [];
  await new Promise<void>((done, failed) => {
    void store("readonly").then((objects) => {
      const cursor = objects.openCursor();
      cursor.onerror = () => failed(cursor.error ?? new Error("idb-cursor-failed"));
      cursor.onsuccess = () => {
        const at = cursor.result;
        if (!at) return done();
        const { key, tab, savedAt, bytes } = at.value as Stored;
        all.push({ key, tab, savedAt, bytes });
        at.continue();
      };
    }, failed);
  });
  let total = all.reduce((sum, record) => sum + record.bytes, 0);
  if (total <= MAX_STORED_BYTES) return;
  const hiddenOnes = all
    .filter((record) => record.tab !== me && hiddenAt(record.key) === String(record.savedAt))
    .sort((a, b) => a.savedAt - b.savedAt);
  for (const candidate of hiddenOnes) {
    if (total <= MAX_STORED_BYTES) break;
    const release = await hold(candidate.tab);
    if (!release) continue; // Fanen lever.
    try {
      const now = await request<Stored | undefined>((await store("readonly")).get(candidate.key));
      if (now && hidden(now)) {
        await remove([candidate.key]);
        localStorage.removeItem(HIDDEN_PREFIX + candidate.key);
        total -= now.bytes;
      }
    } catch (reason) {
      console.warn(reason);
    } finally {
      release();
    }
  }
}

const expired = (record: Stored) => Date.now() - record.savedAt > MAX_ORPHAN_AGE_MS;

/**
 * Rydd kopiene til faner uten lås. Kopier til lukkede faner (markør) slettes når markøren er eldre
 * enn `CLOSED_GRACE_MS`. Kopier uten markør slettes bare når de er for gamle; de ulagrede som ikke
 * er skjult, samles til gjenoppretting. Låsen slippes igjen med en gang, så fanen kan komme tilbake
 * også mens dialogen står.
 */
async function sweep(me: string): Promise<{ orphans: Stored[]; removed: number }> {
  const keys = (await request((await store("readonly")).getAllKeys())) as string[];
  const tabs = new Set([...keys.map((key) => key.split("/")[0] ?? key), ...markedTabs()]);
  tabs.delete(me);
  const found: Stored[] = [];
  let removed = 0;
  for (const tab of tabs) {
    const release = await hold(tab);
    if (!release) continue; // Fanen lever.
    // Lest etter at låsen er tatt: en annen side kan ha slettet kopiene i mellomtiden, og da er
    // markøren borte, så en gammel liste ville sett ut som et krasj.
    const records = await read(tab);
    // Det som ville blitt tilbudt; en tom eller lagret fane har ingenting å gjenopprette.
    const wanted = records.filter(
      (record) => (record.rescue || record.copy.dirty) && !hidden(record),
    );
    if (closedAt(tab) !== null) {
      if (closedForGood(tab)) await drop(tab).catch(console.warn);
    } else if (records.every(expired)) {
      await drop(tab).then(() => (removed += wanted.length), console.warn);
    } else found.push(...wanted);
    release();
  }
  await trim(me).catch(console.warn);
  found.sort((a, b) => b.savedAt - a.savedAt);
  return { orphans: found.slice(0, MAX_ORPHANS), removed };
}

// --- Skriving --------------------------------------------------------------------------------

const waiting = new Map<string, Stored>();
let writing = false;
/** Er kopien under fanens nøkkel av dokumentet før siste Ny eller Åpne (`replacedCopy`)? */
let staleCopy = false;
/** Når dokumentet sist ble byttet; en kopi skrevet før det, er av det gamle. */
let replacedAt = 0;

function markStale(tab: string) {
  try {
    localStorage.setItem(STALE_PREFIX + tab, "1");
  } catch {
    // Fullt lager: kopien ble slettet da dokumentet ble byttet, så langt nettleseren rakk.
  }
}

/**
 * Dokumentet i fanen er byttet (Ny, Åpne): kopien under fanens nøkkel er av det gamle, og slettes. Til
 * kopien av det nye er skrevet, merker `pagehide` den som gammel, så en omlasting ikke henter fram
 * det eleven la bort (E86 (2)).
 */
export function replacedCopy(tab: string) {
  staleCopy = true;
  replacedAt = performance.now();
  waiting.delete(tab);
  void remove([tab]).catch(console.warn);
}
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
  made: performance.now(),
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
        if (!record.rescue && (record.made ?? 0) > replacedAt) {
          staleCopy = false;
          unstale(record.tab);
        }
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

/**
 * Lag en egen kopi av en forlatt kopi under `tab`. Originalen blir liggende, for fanen den tilhører,
 * kan komme tilbake (F11); den skjules først når kopien er skrevet. Avvises når den ikke lar seg
 * skrive (fullt lager).
 */
export async function adoptCopy(tab: string, orphan: Stored) {
  waiting.delete(tab);
  await put(stored(tab, orphan.copy, false));
  // Kopien under fanens nøkkel er nå av dokumentet eleven gjenopprettet.
  staleCopy = false;
  unstale(tab);
  hideCopy(orphan);
}
