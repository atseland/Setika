// Motoren i webappen (W1, docs/webapp.md): WebAssembly i en Web Worker (`engine.worker.ts`). Her
// er sidens halvdel: kallene, filvelgeren, lagring til elevens fil eller nedlasting, avbryt, og en
// ny worker når motoren har stoppet.
import { ENGINE_PANIC, FILE_COMMANDS, FILE_READS, type Command } from "../generated/contract";
import type { EngineError } from "../generated/dto";
import { errorText, t } from "../i18n";
import { sharedMemory } from "../python/shared";
import { warnUser } from "../state/toast";
import {
  ACCEPT,
  type Dropped,
  download,
  fileAccess,
  type FileHandle,
  mayWrite,
  pickFile,
  pickOpenFile,
  pickSaveFile,
  readDropped,
  writeFile,
} from "./files";
import {
  adoptCopy,
  copiesWritten,
  dropCopy,
  hideCopy,
  moveCopy,
  replacedCopy,
  onStoreFailure,
  MAX_ORPHANS,
  examCopyFresh,
  openTab,
  type Stored,
  storeCopy,
  storeFailures,
  tabSurvivesReload,
} from "./persist";
import {
  ENGINE_NOT_RESTARTED,
  ENGINE_UNAVAILABLE,
  type FromWorker,
  type Snapshot,
  type ToWorker,
  type WebFile,
} from "./protocol";
import { sameCandidate, setProfileRefused, webProfile } from "./profile";
import { inTao, taoAnswer, taoBaseline, taoEngineState, taoSnapshot, taoStart } from "./tao";

/** Mappen `pnpm build:web` legger motoren i, ved siden av `index.html`. */
const ENGINE_URL = new URL("engine/", document.baseURI).href;

/** Plass 0: jobben som er avbrutt. Delt minne krever at siden er cross-origin-isolert. */
const cancelBuffer = sharedMemory(4);
const cancelFlag = cancelBuffer ? new Int32Array(cancelBuffer) : null;

/** Avbryt jobben `request` mens motoren regner (som `cancel_calculation` i appen). */
export function webCancel(request: number) {
  if (cancelFlag) Atomics.store(cancelFlag, 0, request);
}

/** Svaret når motoren stoppet under kallet; grensesnittet viser samme melding som i appen. */
const STOPPED = JSON.stringify({
  error: { code: ENGINE_PANIC, message: "engine panic", params: {} } satisfies EngineError,
});

/** Svaret når motoren ikke lot seg laste; grensesnittet sier fra én gang (`onUnavailable`). */
const UNAVAILABLE = JSON.stringify({
  error: {
    code: ENGINE_UNAVAILABLE,
    message: "engine unavailable",
    params: {},
  } satisfies EngineError,
});

/**
 * Svaret når en ny motor etter et stopp ikke lot seg laste. Kopien av dokumentet står i minnet
 * (`latest`), så neste kall prøver igjen; siden må ikke lastes på nytt, for da er kopien borte.
 */
const NOT_RESTARTED = JSON.stringify({
  error: {
    code: ENGINE_NOT_RESTARTED,
    message: "engineNotRestarted",
    params: {},
  } satisfies EngineError,
});

/**
 * Hver worker er en generasjon; den øker når motoren stopper. En ny motor gir oppgavene nye id-er
 * (`continue_task_ids` i `crates/setika-api/src/assignments/tasks.rs`). Et kall med `task` er merket med
 * generasjonen oppgavelisten grensesnittet hadde da kallet ble lagt i kø (`listed`); er det en
 * annen enn motorens, avvises det som i motoren («Oppgaven ble byttet»), også når det kommer fram
 * etter at listen er hentet på nytt (`followTasks` i `state/snapshot.ts`).
 */
let generation = 0;
let listed = 0;
const OLD_TASK = JSON.stringify({
  error: { code: "task.notActive", message: "task.notActive", params: {} } satisfies EngineError,
});

/** Generasjonen til motoren som kjører nå. */
export const webEngineGeneration = () => generation;
/** Generasjonen til oppgavelisten grensesnittet sist fikk; kall merkes med den. */
export const webTaskGeneration = () => listed;

let worker: Worker | undefined;
/** Workerne som har meldt `ready`: de som stopper uten det, fikk aldri lastet motoren. */
const started = new WeakSet<Worker>();
/**
 * Motoren lot seg ikke laste (nettet falt ut, eller filene mangler). Nye workere ville feilet på
 * samme måte, med en melding for hvert kall; eleven må laste siden på nytt (R3 T3-C-6).
 */
let unavailable = false;
/**
 * En ny motor etter et stopp lot seg ikke laste, og kopien står i minnet. Til en motor er klar,
 * gjelder oppgave-id-ene grensesnittet har, ingen motor, og kall med oppgave får `NOT_RESTARTED`.
 */
let notRestarted = false;
let retry: ReturnType<typeof setTimeout> | undefined;
/** Så ofte en motor som ikke lot seg laste igjen, prøves på nytt (uten at eleven må gjøre noe). */
const RETRY_MS = 3000;
let lost = () => {};
let loadFailed = () => {};
let rescueOffered: (reason: string) => void = () => {};
/** Grunnen til en kopi som venter på at eleven tar stilling til den, til grensesnittet har lyttet. */
let rescueReason: string | undefined;
/**
 * `handler` kalles med grunnen når en ny motor ikke kunne bygge opp kopien (se `rescued`), også for en
 * kopi fra før omlastingen.
 */
export const onRescue = (handler: (reason: string) => void) => {
  rescueOffered = handler;
  if (rescueReason !== undefined && rescued) handler(rescueReason);
};
/** `handler` kalles én gang, når motoren ikke lot seg laste. */
export const onUnavailable = (handler: () => void) => void (loadFailed = handler);
/** `handler` kalles når motoren stoppet uten at noe kall ventet (ellers får kallene feilen). */
export const onLost = (handler: () => void) => void (lost = handler);
let nextId = 1;
/** `ownFiles`: kalleren tar seg av filene motoren skrev (lagring til elevens fil); ellers lastes de ned. */
type Pending = {
  command: string;
  ownFiles: boolean;
  answer: (reply: string, files: WebFile[]) => void;
};
const pending = new Map<number, Pending>();
/**
 * Filen dokumentet hører til i nettlesere med File System Access: den eleven åpnet eller sist
 * lagret til. Lagre skriver hit uten dialog. Den følger dokumentet: Ny og Åpne bytter den.
 * Starter en ny motor fra en kopi av dette dokumentet, står den. Kan den nye motoren ha et annet
 * dokument (ingen kopi tatt etter siste Ny eller Åpne, eller kopien lot seg ikke bygge opp), glemmes
 * den, så Lagre spør igjen og aldri skriver et annet dokument over filen. Etter en omlasting finnes
 * den ikke (håndtaket lagres ikke), så Lagre spør hvor første gang.
 */
let documentFile: { handle: FileHandle } | null = null;
/** Er det tatt en kopi (`latest`) etter at dokumentet sist ble byttet (Ny, Åpne)? */
let copiedSinceReplaced = false;
/** Siste kopi av dokumentet og innstillingene; en ny worker starter fra den. */
let latest: Snapshot | null = null;
/** Kopien den siste workeren ble startet fra. */
let restoringFrom: Snapshot | null = null;
/**
 * Kopien en ny motor ikke kunne bygge opp (L5-C-6). Den tomme motoren tar snart nye kopier som
 * erstatter `latest`, så denne holdes for seg til eleven har lastet den ned eller forkastet den
 * (`webRescueDownload`, `webRescueDiscard`). Er det alt en kopi her, står den eldste.
 */
let rescued: Snapshot | null = null;
/** Har en worker i denne siden vært klar? */
let engineRan = false;
/** Er noe ulagret etter siste svar fra motoren? */
let dirty = false;
/** Er dokumentet uendret siden eleven sist lastet ned en kopi (siste svar fra motoren)? */
let downloaded = false;
/** Id-en til denne fanen i lageret (`persist.ts`); tom til `ready` er ferdig. */
let tab = "";
/** Den høyeste id-en neste oppgave skulle fått, fra alle svarene; en ny motor starter der. */
let nextTask = 1;
/** Kopien kunne ikke tas sist; eleven er varslet til en kopi lykkes igjen. */
let copyFailing = false;
/** Lagringen er ikke bekreftet på siden (`ui/src/document/files.ts`), selv om motoren har lagret. */
let unconfirmed = false;
/** Kopien under fanens nøkkel er ennå ikke flyttet til redningskopien, så den skal stå. */
let unmoved = false;
/** Flyttingen til redningskopien pågår. */
let moving = false;

/** Er noe ulagret i motoren nå (ikke bare i siste kopi), eller venter en kopi eleven ikke har tatt stilling til? */
export const webDirty = () => dirty || rescued !== null;
/** Har eleven lastet ned en kopi av dokumentet slik det er nå (`webDownloadDocument`)? Da går
 * ingenting tapt om siden lukkes eller lastes på nytt, selv om dokumentet ikke er lagret (T31). */
export const webDownloaded = () => downloaded && rescued === null;

/** Navnet kopien lastes ned under. */
export const RESCUE_NAME = "Setika-kopi.setika";
/** Last ned kopien som en `.setika`-fil. Den beholdes til `webRescueDiscard`. */
export const webRescueDownload = () => {
  if (rescued) download({ name: RESCUE_NAME, bytes: rescued.document });
};
/** Glem kopien (eleven har lastet den ned eller forkastet den), også i lageret. */
export const webRescueDiscard = () => {
  rescued = null;
  if (!tab) return;
  void dropCopy(tab, true).catch(console.warn);
  if (!unmoved) return;
  unmoved = false;
  if (latest) keep(latest);
  else void dropCopy(tab, false).catch(console.warn);
};

/** Skriv kopien til lageret for denne fanen (`persist.ts`). Før lageret er klart, er det ingenting å skrive til. */
function keep(copy: Snapshot) {
  if (!tab) return;
  // Kopien under fanens nøkkel er redningskopien til den er flyttet: prøv flyttingen igjen, så nye
  // kopier ikke venter på at eleven svarer i dialogen (E89).
  if (unmoved) {
    if (rescued && !moving) moveToRescue(tab, rescued);
    return;
  }
  // Ulagret til lagringen er bekreftet, så et krasj før det ikke sletter kopien (F3).
  storeCopy(tab, unconfirmed ? { ...copy, dirty: true } : copy);
}

/** Siden har en lagring som ikke er bekreftet, eller ikke lenger. */
export function webUnconfirmed(value: boolean) {
  if (value === unconfirmed) return;
  unconfirmed = value;
  if (latest) keep(latest);
}

// Kommer siden tilbake fra nettleserens hurtigbuffer, kan en ny start i fanen ha slettet kopien
// (`openTab`) mens dokumentet sto her: skriv den igjen, så en omlasting finner det eleven ser.
addEventListener("pageshow", (event) => {
  if (!event.persisted || !tab) return;
  if (latest) keep(latest);
  if (rescued && !unmoved) storeCopy(tab, rescued, true, rescueReason);
});

let storeFailing = false;
function storeFailed(reason: unknown) {
  // Motoren regner videre; bare kopien i nettleseren mangler. Eleven får vite det én gang.
  if (storeFailing) return;
  storeFailing = true;
  console.warn("kunne ikke lagre kopien i nettleseren:", reason);
  warnUser(() => t("web.keep.writeFailed"));
}
onStoreFailure(storeFailed);

/** En forlatt kopi fra en fane som krasjet, slik grensesnittet viser den (`RecoveryDialog`). */
export type OrphanInfo = {
  key: string;
  title: string;
  savedAt: number;
  bytes: number;
  /** Kopien ble ikke bygget opp av en motor (se `rescued`); den kan bare lastes ned. */
  unreadable: boolean;
};
export type OrphanOffer = { copies: OrphanInfo[]; removed: number };

let orphans: Stored[] = [];
let orphansRemoved = 0;
let orphansOffered: (offer: OrphanOffer) => void = () => {};
const offer = (): OrphanOffer => ({
  copies: orphans.map((o) => ({
    key: o.key,
    title: o.copy.title,
    savedAt: o.savedAt,
    bytes: o.bytes,
    unreadable: o.rescue,
  })),
  removed: orphansRemoved,
});
/** `handler` kalles med kopiene fra faner som krasjet, så snart lageret er lest (og ved hver endring). */
export const onOrphans = (handler: (offer: OrphanOffer) => void) => {
  orphansOffered = handler;
  if (orphans.length > 0 || orphansRemoved > 0) handler(offer());
};
let replaced = () => {};
/** `handler` kalles når motoren er byttet ut med en gjenopprettet kopi (ikke et stopp). */
export const onReplaced = (handler: () => void) => void (replaced = handler);

/** Navnet en kopi lastes ned under: tittelen, uten tegn filsystemer avviser. */
const copyName = (copy: Snapshot) =>
  `${copy.title.replace(/[\\/:*?"<>|]/g, " ").trim() || "Setika-kopi"}.setika`;

/** Last ned en forlatt kopi. Den beholdes til eleven forkaster den. Svaret er filnavnet. */
export function webOrphanDownload(key: string): string {
  const found = orphans.find((o) => o.key === key);
  if (!found) return "";
  const name = copyName(found.copy);
  download({ name, bytes: found.copy.document });
  return name;
}

/**
 * Last ned dokumentet slik det er nå, uten å lagre: filen dokumentet hører til, røres ikke, og det
 * regnes fortsatt som ulagret. Svaret er filnavnet, eller `null` når dokumentet ikke lot seg pakke.
 */
export async function webDownloadDocument(): Promise<string | null> {
  const suggested = await send("web_save_name", "{}");
  const name = (JSON.parse(suggested.reply) as { ok?: string }).ok ?? RESCUE_NAME;
  const { reply, files } = await send("web_download", "{}", { ownFiles: true });
  const written = files.at(0);
  if (!written) {
    const { error } = JSON.parse(reply) as { error: EngineError };
    warnUser(() => t("save.failed", { reason: errorText(error) }));
    return null;
  }
  download({ name, bytes: written.bytes });
  return name;
}

/**
 * Ta en kopi av dokumentet nå og vent til den er skrevet i nettleseren, så en omlasting henter fram
 * alt (T31). `false` når kopien ikke kan stoles på: den lot seg ikke ta eller skrive, fanens id
 * overlever ikke omlastingen, eller en kopi en ny motor ikke fikk bygd opp, venter på eleven.
 */
export async function webCopyNow(): Promise<boolean> {
  // En funksjon, så sjekken leses på nytt etter ventingen: en ny motor kan ha satt dem imens. Uten
  // fanens id etter omlastingen finner siden ikke kopien igjen.
  const trusted = () => tab !== "" && tabSurvivesReload(tab) && rescued === null && !unmoved;
  if (!trusted()) return false;
  const failed = storeFailures();
  const { reply } = await send("web_copy", "{}");
  if ((JSON.parse(reply) as { ok?: boolean }).ok !== true) return false;
  await copiesWritten();
  return storeFailures() === failed && trusted();
}

/** Forkast en forlatt kopi: den tilbys ikke mer, og slettes når den er for gammel (`persist.ts`). */
export function webOrphanDiscard(key: string) {
  const found = orphans.find((o) => o.key === key);
  if (!found) return;
  hideCopy(found);
  orphans = orphans.filter((o) => o !== found);
  orphansOffered(offer());
}

/**
 * Gjenopprett en forlatt kopi: den kopieres til denne fanens nøkkel, og motoren byttes ut med en ny
 * som starter fra den, som etter et stopp. Grensesnittet henter alt på nytt (`onReplaced`).
 * Dokumentet regnes som ulagret, og filen det kom fra er ukjent.
 */
export async function webOrphanRestore(key: string) {
  const found = orphans.find((o) => o.key === key && !o.rescue);
  // Aldri over ulagret arbeid: dialogen viser da ikke knappen.
  if (!found || !tab || dirty || unconfirmed) return;
  try {
    await adoptCopy(tab, found);
  } catch (reason) {
    console.warn("kunne ikke kopiere kopien:", reason);
    warnUser(() => t("web.keep.restoreFailed"));
    return;
  }
  const old = worker;
  worker = undefined;
  old?.terminate();
  const waiting = [...pending.values()];
  pending.clear();
  generation++;
  documentFile = null;
  copiedSinceReplaced = true;
  latest = found.copy;
  dirty = true;
  // En kopi av det forrige dokumentet kan ha kommet mens kopieringen pågikk.
  keep(found.copy);
  for (const { answer } of waiting) answer(STOPPED, []);
  startWorker();
  webOrphanDismiss();
  replaced();
}

/** I en eksamensprofil: de forlatte kopiene fra samme profil, til kandidatnummeret er kjent. */
let examCopies: Stored[] = [];

/**
 * Kandidatnummeret er skrevet inn i en eksamensprofil (KR11): tilby kopiene fra samme profil og
 * samme kandidatnummer i den vanlige dialogen, også i SEB. Svaret er hvor mange som tilbys.
 */
export function offerExamCopies(candidate: string): number {
  orphans = examCopies
    // Alderen sjekkes igjen nå: dialogen for kandidatnummeret kan ha stått lenge (R4).
    .filter((o) => examCopyFresh(o) && sameCandidate(o.copy.exam?.candidate ?? "", candidate))
    .slice(0, MAX_ORPHANS);
  examCopies = [];
  orphansRemoved = 0;
  if (orphans.length > 0) orphansOffered(offer());
  return orphans.length;
}

/** «Ikke nå»: slutt å tilby kopiene her. En ny fane tilbyr dem igjen. */
export function webOrphanDismiss() {
  orphans = [];
  orphansRemoved = 0;
  orphansOffered(offer());
}

/**
 * Lageret er lest, og fanen har fått sin id. Etter en omlasting er kopiene fra før satt tilbake
 * (`latest`, `rescued`), så den første motoren starter fra dem. Svarer ikke lageret, regner
 * motoren som før, og eleven får vite at ingenting huskes.
 */
const ready: Promise<void> = inTao
  ? // I en prøve (`?tao=1`) eier PCI-en tilstanden: ingen kopi i nettleseren og ingen gjenoppretting her.
    taoStart().then((state) => {
      latest = state;
    })
  : openTab(webProfile).then(
      (opened) => {
        tab = opened.tab;
        examCopies = opened.exam;
        for (const record of opened.resumed) {
          if (record.rescue) {
            rescued = record.copy;
            rescueReason = record.reason ?? "";
          } else {
            latest = record.copy;
            copiedSinceReplaced = true;
            // Motorens svar retter dette; til da gjelder det kopien sa.
            dirty = record.copy.dirty;
          }
        }
        orphans = opened.orphans;
        orphansRemoved = opened.removed;
        if (orphans.length > 0 || orphansRemoved > 0) orphansOffered(offer());
        if (rescued && rescueReason !== undefined) rescueOffered(rescueReason);
      },
      (reason) => {
        console.warn("lageret i nettleseren kan ikke brukes:", reason);
        warnUser(() => t("web.keep.unavailable"));
      },
    );

function startWorker(): Worker {
  const spawned = new Worker(new URL("./engine.worker.ts", import.meta.url), { type: "module" });
  spawned.onmessage = (event: MessageEvent<FromWorker>) => receive(spawned, event.data);
  spawned.onerror = (event) => stopped(spawned, event.message);
  const start: ToWorker = {
    type: "start",
    engineUrl: ENGINE_URL,
    cancel: cancelBuffer,
    // Ingen id grensesnittet har sett, brukes om igjen: heller ikke uten kopi, eller for oppgaver
    // lagt til etter kopien.
    nextTask,
    profile: webProfile,
    restore: latest,
  };
  restoringFrom = latest;
  spawned.postMessage(start);
  worker = spawned;
  return spawned;
}

function receive(from: Worker, message: FromWorker) {
  if (from !== worker) return;
  if (message.type === "ready") {
    started.add(from);
    engineRan = true;
    if (inTao) taoBaseline(message.state);
    if (notRestarted) {
      // Grensesnittet har ikke fulgt etter stoppet, for hentingen feilet: gjør det nå.
      notRestarted = false;
      generation++;
      lost();
    }
  } else if (message.type === "reply") {
    const call = pending.get(message.id);
    pending.delete(message.id);
    if (!call?.ownFiles)
      for (const file of message.files)
        if (
          !(
            inTao &&
            call?.command === "export_pages_pdf" &&
            taoAnswer(file, message.copyFailed !== true)
          )
        )
          download(file);
    dirty = message.dirty;
    downloaded = message.downloaded;
    if (inTao) taoEngineState(message.state);
    nextTask = Math.max(nextTask, message.nextTask);
    if (call?.command === "task_list" && message.reply.startsWith('{"ok"')) listed = generation;
    call?.answer(message.reply, message.files);
  } else if (message.type === "snapshot") {
    latest = message.snapshot;
    copiedSinceReplaced = true;
    copyFailing = false;
    if (inTao) taoSnapshot(latest, message.state);
    else keep(latest);
  } else if (message.type === "copyFailed") {
    // Motoren regner videre; bare kopien mangler. Eleven får vite det én gang.
    if (copyFailing) return;
    copyFailing = true;
    const reason = errorText(JSON.parse(message.error) as EngineError);
    warnUser(() => t("engine.copyFailed", { reason }));
  } else if (message.type === "profileFailed") {
    setProfileRefused(errorText(JSON.parse(message.error) as EngineError));
  } else if (message.type === "restoreFailed") {
    // Den nye motoren startet tom: filen hører ikke til det den har, og kopien beholdes for eleven.
    documentFile = null;
    rescueReason = errorText(JSON.parse(message.error) as EngineError);
    // Kopien som ikke lot seg bygge opp, ligger nå for seg (som `rescued`); den tomme motoren
    // starter fra ingenting, og lageret har ikke lenger to kopier som peker på samme dokument.
    const failed = restoringFrom;
    const rescue = !rescued && failed !== null;
    if (latest === failed) {
      latest = null;
      if (tab && !rescue) void dropCopy(tab, false).catch(console.warn);
    }
    if (rescue) {
      rescued = failed;
      if (tab) moveToRescue(tab, failed);
    }
    rescueOffered(rescueReason);
  } else stopped(from, message.reason);
}

/** Flytt kopien til redningskopien. Går det ikke (fullt lager), står den der den er. */
function moveToRescue(tab: string, copy: Snapshot) {
  unmoved = true;
  moving = true;
  void moveCopy(tab, tab, copy, true, rescueReason).then(
    () => {
      moving = false;
      // Eleven kan ha forkastet kopien mens flyttingen pågikk.
      if (!unmoved) return void dropCopy(tab, true).catch(console.warn);
      unmoved = false;
      if (latest) keep(latest);
    },
    (reason) => {
      moving = false;
      // Prøves igjen ved neste kopi (`keep`); til da tas ingen nye kopier, og eleven får vite det.
      storeFailed(reason);
    },
  );
}

/** Motoren stoppet: kallene som ventet, får feilen, og neste kall starter en ny worker. */
function stopped(from: Worker, reason: string) {
  if (from !== worker) return;
  console.error(`motoren stoppet: ${reason}`);
  from.terminate();
  worker = undefined;
  if (!started.has(from)) return notStarted();
  generation++;
  // Den nye motoren starter fra en kopi av et tidligere dokument, eller tom (se `documentFile`).
  if (!copiedSinceReplaced) documentFile = null;
  const waiting = [...pending.values()];
  pending.clear();
  for (const { answer } of waiting) answer(STOPPED, []);
  if (waiting.length === 0) lost();
}

/** Dokumentet eleven slapp på siden; neste `open` bruker det i stedet for filvelgeren. */
let offered: Dropped | null = null;

/** Gi neste `open` filen eleven slapp på siden. `null` fjerner tilbudet (åpningen ble ikke gjort). */
export const webOfferFile = (dropped: Dropped | null) => void (offered = dropped);

/**
 * En worker stoppet før den var klar. Har ingen motor virket i siden, ble motoren aldri lastet: kallene
 * som ventet, får feilen, ingen nye workere startes, og eleven får beskjed én gang. Har en motor
 * virket og stoppet, og erstatteren lot seg ikke laste, svarer bare kallene som ventet, og neste
 * kall prøver igjen fra kopien (eller tomt, uten kopi), som før.
 */
function notStarted() {
  const waiting = [...pending.values()];
  pending.clear();
  // En kopi fra lageret (omlasting) betyr ikke at motoren har virket i denne siden. Etter Ny eller
  // Åpne kan kopien mangle selv om motoren har virket; da starter neste forsøk tomt.
  if (engineRan) {
    for (const { answer } of waiting) answer(NOT_RESTARTED, []);
    notRestarted = true;
    retry ??= setTimeout(() => {
      retry = undefined;
      if (notRestarted && !worker) startWorker();
    }, RETRY_MS);
    return;
  }
  unavailable = true;
  for (const { answer } of waiting) answer(UNAVAILABLE, []);
  loadFailed();
}

/** En velger som ble åpnet før køen (E36 (4)), med svaret den ga. */
export type EarlyPick =
  | { kind: "save"; picked: Awaited<ReturnType<typeof pickSaveFile>> }
  | { kind: "open"; picked: Awaited<ReturnType<typeof pickOpenFile>> }
  | { kind: "read"; picked: Awaited<ReturnType<typeof pickFile>> };

/**
 * Åpne filvelgeren kommandoen trenger nå, mens klikket eller tasten ennå gir brukeraktivering
 * (ca. 5 s i Chromium), og ikke når motorkøen kommer til kommandoen: er motoren opptatt lenger,
 * avviser nettleseren velgeren (E36 (4), W20). `undefined` når kommandoen ikke trenger noen velger
 * nå; da velger `webCall` som før. `suggestedName` er navnet lagringsdialogen foreslår.
 */
export function webPickNow(
  command: Command,
  args: string,
  suggestedName?: string,
): Promise<EarlyPick> | undefined {
  if (unavailable) return undefined;
  const parsed = JSON.parse(args) as { path?: unknown; saveAs?: boolean };
  if (command === "save") {
    // Lagre til filen dokumentet hører til trenger ingen velger. Navneforslaget gir `runSave`
    // (`pickBeforeQueue`); uten det velger `webCall` som før.
    if (suggestedName === undefined || !fileAccess() || (!parsed.saveAs && documentFile))
      return undefined;
    return pickSaveFile(suggestedName, documentFile?.handle).then((picked) => ({
      kind: "save",
      picked,
    }));
  }
  if (!FILE_READS.includes(command) || parsed.path != null || (command === "open" && offered))
    return undefined;
  if (command === "open" && fileAccess())
    return pickOpenFile().then((picked) => ({ kind: "open", picked }));
  return pickFile(ACCEPT[command] ?? "").then((picked) => ({ kind: "read", picked }));
}

/**
 * Send en kommando til motoren. `args` er JSON. Svaret er JSON, `{ ok }` eller `{ error }`, som
 * fra testserveren. Kalleren sender én kommando om gangen (`posts` i `backend/transport.ts`), så
 * filvelgeren holder igjen kommandoene etter, som en dialog i appen. `listedThen` er
 * [`webTaskGeneration`] da kallet ble lagt i kø.
 */
export async function webCall(
  command: Command,
  args: string,
  listedThen: number,
  early?: Promise<EarlyPick>,
): Promise<string> {
  // Den første motoren starter fra kopien lageret har (omlasting), så lageret leses først.
  await ready;
  // Nettleserens utskrift lager PDF-en: «Lagre som PDF» i utskriftsdialogen. Om brukeren lagret
  // eller avbrøt, får siden ikke vite, så det meldes ikke som eksportert.
  if (command === "export_pdf") {
    window.print();
    return NOT_DONE;
  }
  if (unavailable) return UNAVAILABLE;
  const parsed = JSON.parse(args) as { path?: unknown; task?: unknown };
  if (notRestarted && command !== "task_list" && parsed.task !== undefined) return NOT_RESTARTED;
  if (command !== "task_list" && parsed.task !== undefined && listedThen !== generation)
    return OLD_TASK;
  const picked = await early;
  if (command === "save" && fileAccess())
    return saveToFile(args, picked?.kind === "save" ? picked.picked : undefined);
  let file: WebFile | undefined;
  let opened: { handle: FileHandle } | undefined;
  const fromRecent = parsed.path != null;
  if (FILE_READS.includes(command) && !fromRecent) {
    // Uten fil svarer motoren som når velgeren lukkes uten valg.
    if (command === "open" && offered) {
      // Slått av filvelgeren: filen er allerede valgt (slipp), og tilbudet gjelder bare denne åpningen.
      const dropped = offered;
      offered = null;
      // Leses nå, etter spørsmålet om lagring: fila kan være lagret på nytt siden slippet.
      const read = await readDropped(dropped);
      file = read.file;
      if (read.handle) opened = { handle: read.handle };
    } else if (command === "open" && fileAccess()) {
      const chosen = picked?.kind === "open" ? picked.picked : await pickOpenFile();
      if (chosen === "expired") warnUser(() => t("file.pickerExpired"));
      else if (chosen) opened = { handle: chosen.handle };
      if (chosen && chosen !== "expired") file = chosen.file;
    } else {
      const chosen =
        picked?.kind === "read" ? picked.picked : await pickFile(ACCEPT[command] ?? "");
      if (chosen === "expired") warnUser(() => t("file.pickerExpired"));
      else file = chosen ?? undefined;
    }
  }
  const { reply } = await send(command, args, { file });
  // Dokumentet er byttet, og filen det hører til, følger med: ingen etter Ny, eller etter Åpne uten
  // File System Access. En fil som ikke lot seg åpne, bytter ingenting.
  if ((command === "open" && isDone(reply)) || (command === "new_document" && isOk(reply))) {
    documentFile = opened ?? null;
    copiedSinceReplaced = false;
    // Kopien i minnet er også av det gamle: et stopp før neste kopi starter tomt, ikke fra det eleven
    // la bort, og en ny bekreftelse skriver det ikke tilbake i lageret (rettingsrunden F3).
    latest = null;
    // Kopien i lageret er av dokumentet eleven la bort (E86 (2)); redningskopien står.
    if (tab && !unmoved) replacedCopy(tab);
  }
  return reply;
}

const NOT_DONE = JSON.stringify({ ok: { done: false } });
const isOk = (reply: string) => reply.startsWith('{"ok"');
const isDone = (reply: string) =>
  (JSON.parse(reply) as { ok?: { done?: unknown } }).ok?.done === true;

/**
 * Send et kall til workeren. `file`: filen brukeren valgte. `saveName`: navnet på filen motoren
 * lagrer til (`save_name` i `call_file`), og `ownFiles`: kalleren tar seg av det motoren skrev, i
 * stedet for at det lastes ned.
 */
function send(
  command: string,
  args: string,
  {
    file,
    saveName,
    ownFiles = false,
  }: { file?: WebFile; saveName?: string; ownFiles?: boolean } = {},
): Promise<{ reply: string; files: WebFile[] }> {
  if (unavailable) return Promise.resolve({ reply: UNAVAILABLE, files: [] });
  const target = worker ?? startWorker();
  const id = nextId++;
  return new Promise((resolve) => {
    pending.set(id, { command, ownFiles, answer: (reply, files) => resolve({ reply, files }) });
    const message: ToWorker = {
      type: "call",
      id,
      command,
      args,
      fileCommand: (FILE_COMMANDS as readonly string[]).includes(command),
      file,
      saveName,
    };
    target.postMessage(message);
  });
}

/**
 * Lagre dokumentet til en fil på elevens maskin (File System Access, B19): til filen dokumentet
 * hører til, eller ved Lagre som, kopi og første lagring til filen eleven velger i lagringsdialogen.
 * Motoren lagrer under filens navn (`saveName`), så det blir dokumentets navn, og siden skriver det
 * motoren lagret, til filen. Svaret er `done: true` først når filen er skrevet. Avbryter eleven, er
 * svaret `done: false`, og motoren er ikke spurt. Mangler tillatelsen eller feiler skrivingen, er
 * svaret en feil (`file.webWriteDenied`, `file.webWriteFailed`), og grensesnittet regner dokumentet
 * som ulagret (`runSave` i `ui/src/document/files.ts`), selv om motoren har lagret.
 */
async function saveToFile(
  args: string,
  early?: Awaited<ReturnType<typeof pickSaveFile>>,
): Promise<string> {
  const options = JSON.parse(args) as { saveAs?: boolean };
  // Filen skrives uten å sjekke om den er endret utenfra (brukerens valg 2026-12-15, Q22). En fil
  // eleven valgte før køen (`webPickNow`), gjelder.
  const known = options.saveAs || early !== undefined ? null : documentFile;
  let handle = known?.handle ?? null;
  const choose = handle === null;
  if (!handle) {
    // Uten velger fra før (filen dokumentet hørte til, ble borte i køen) spørres det nå.
    const suggested = early === undefined ? await send("web_save_name", "{}") : undefined;
    // Lagre som starter i mappen filen dokumentet hører til ligger i.
    // `null`: eleven avbrøt velgeren før køen; den åpnes ikke på nytt (A2).
    const picked =
      early !== undefined
        ? early
        : await pickSaveFile(
            (JSON.parse(suggested?.reply ?? "{}") as { ok?: string }).ok ?? "",
            documentFile?.handle,
          );
    if (picked === "expired") warnUser(() => t("file.pickerExpired"));
    if (!picked || picked === "expired") return NOT_DONE;
    handle = picked;
  }
  const file = handle;
  const failed = async (reason: string | null) =>
    (await send("web_write_failed", JSON.stringify({ name: file.name, reason }))).reply;
  let allowed: boolean;
  try {
    allowed = await mayWrite(file);
  } catch (reason) {
    return failed(reason instanceof Error ? reason.message : String(reason));
  }
  if (!allowed) return failed(null);
  // En fil eleven nettopp valgte, er ny for motoren: den lagrer dit selv om dokumentet har en fil.
  const saveArgs = choose ? JSON.stringify({ ...options, saveAs: true }) : args;
  const { reply, files } = await send("save", saveArgs, { saveName: file.name, ownFiles: true });
  if (!isDone(reply)) return reply;
  // Motoren har nå filens navn, så neste Lagre går hit, også om skrivingen under feiler.
  documentFile = { handle: file };
  const written = files.at(-1);
  // Uten fil fra motoren (skal ikke skje) er ingenting skrevet, og det meldes som en skrivefeil.
  const result = written ? await writeFile(file, written.bytes) : t("file.webNoFile");
  if (result !== undefined) return failed(result);
  return reply;
}
