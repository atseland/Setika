// Motoren i webappen (W1, docs/webapp.md): WebAssembly i en Web Worker (`engine.worker.ts`). Her
// er sidens halvdel: kallene, filvelgeren, lagring til elevens fil eller nedlasting, avbryt, og en
// ny worker når motoren har stoppet.
import { ENGINE_PANIC, FILE_COMMANDS, FILE_READS, type Command } from "../generated/contract";
import type { EngineError } from "../generated/dto";
import { errorText, t } from "../i18n";
import { warnUser } from "../state/toast";
import {
  ACCEPT,
  type Dropped,
  download,
  fileAccess,
  changedSince,
  type FileHandle,
  mayWrite,
  pickFile,
  pickOpenFile,
  pickSaveFile,
  readDropped,
  readStamp,
  type Stamp,
  writeFile,
} from "./files";
import {
  ENGINE_NOT_RESTARTED,
  ENGINE_UNAVAILABLE,
  type FromWorker,
  type Snapshot,
  type ToWorker,
  type WebFile,
} from "./protocol";

/** Mappen `pnpm build:web` legger motoren i, ved siden av `index.html`. */
const ENGINE_URL = new URL("engine/", document.baseURI).href;

/** Plass 0: jobben som er avbrutt. SharedArrayBuffer krever at siden er cross-origin-isolert. */
const cancelBuffer = globalThis.crossOriginIsolated ? new SharedArrayBuffer(4) : null;
const cancelFlag = cancelBuffer ? new Int32Array(cancelBuffer) : null;

/** Kan en lang utregning avbrytes? Bare når siden er isolert (se `serve-web.mjs`). */
export const webCanCancel = cancelFlag !== null;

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
 * (`continue_task_ids` i `crates/skolecas-api/src/assignments/tasks.rs`). Et kall med `task` er merket med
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
/** `handler` kalles med grunnen når en ny motor ikke kunne bygge opp kopien (se `rescued`). */
export const onRescue = (handler: (reason: string) => void) => void (rescueOffered = handler);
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
 * den, så Lagre spør igjen og aldri skriver et annet dokument over filen. `stamp`: filen slik den var
 * etter Åpne eller siste skriving; er den endret siden, spør Lagre før den skrives over.
 */
let documentFile: { handle: FileHandle; stamp: Stamp | null } | null = null;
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
/** Er noe ulagret etter siste svar fra motoren? */
let dirty = false;
/** Den høyeste id-en neste oppgave skulle fått, fra alle svarene; en ny motor starter der. */
let nextTask = 1;
/** Kopien kunne ikke tas sist; eleven er varslet til en kopi lykkes igjen. */
let copyFailing = false;

/** Er noe ulagret i motoren nå (ikke bare i siste kopi), eller venter en kopi eleven ikke har tatt stilling til? */
export const webDirty = () => dirty || rescued !== null;

/** Navnet kopien lastes ned under. */
export const RESCUE_NAME = "SkoleCAS-kopi.skcas";
/** Last ned kopien som en `.skcas`-fil. Den beholdes til `webRescueDiscard`. */
export const webRescueDownload = () => {
  if (rescued) download({ name: RESCUE_NAME, bytes: rescued.document });
};
/** Glem kopien (eleven har lastet den ned eller forkastet den). */
export const webRescueDiscard = () => void (rescued = null);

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
    if (notRestarted) {
      // Grensesnittet har ikke fulgt etter stoppet, for hentingen feilet: gjør det nå.
      notRestarted = false;
      generation++;
      lost();
    }
  } else if (message.type === "reply") {
    const call = pending.get(message.id);
    pending.delete(message.id);
    if (!call?.ownFiles) for (const file of message.files) download(file);
    dirty = message.dirty;
    nextTask = Math.max(nextTask, message.nextTask);
    if (call?.command === "task_list" && message.reply.startsWith('{"ok"')) listed = generation;
    call?.answer(message.reply, message.files);
  } else if (message.type === "snapshot") {
    latest = message.snapshot;
    copiedSinceReplaced = true;
    copyFailing = false;
  } else if (message.type === "copyFailed") {
    // Motoren regner videre; bare kopien mangler. Eleven får vite det én gang.
    if (copyFailing) return;
    copyFailing = true;
    const reason = errorText(JSON.parse(message.error) as EngineError);
    warnUser(() => t("engine.copyFailed", { reason }));
  } else if (message.type === "restoreFailed") {
    // Den nye motoren startet tom: filen hører ikke til det den har, og kopien beholdes for eleven.
    documentFile = null;
    rescued ??= restoringFrom;
    rescueOffered(errorText(JSON.parse(message.error) as EngineError));
  } else stopped(from, message.reason);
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
 * En worker stoppet før den var klar. Finnes ingen kopi, ble motoren aldri lastet: kallene som ventet,
 * får feilen, ingen nye workere startes, og eleven får beskjed én gang. Finnes kopien (motoren virket
 * og stoppet, og erstatteren lot seg ikke laste), svarer bare kallene som ventet, og neste kall
 * prøver igjen fra kopien, som før.
 */
function notStarted() {
  const waiting = [...pending.values()];
  pending.clear();
  if (latest) {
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

/**
 * Send en kommando til motoren. `args` er JSON. Svaret er JSON, `{ ok }` eller `{ error }`, som
 * fra testserveren. Kalleren sender én kommando om gangen (`posts` i `backend/transport.ts`), så
 * filvelgeren holder igjen kommandoene etter, som en dialog i appen. `listedThen` er
 * [`webTaskGeneration`] da kallet ble lagt i kø.
 */
export async function webCall(command: Command, args: string, listedThen: number): Promise<string> {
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
  if (command === "save" && fileAccess()) return saveToFile(args);
  let file: WebFile | undefined;
  let opened: { handle: FileHandle; stamp: Stamp } | undefined;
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
      if (read.handle && read.stamp) opened = { handle: read.handle, stamp: read.stamp };
    } else if (command === "open" && fileAccess()) {
      const picked = await pickOpenFile();
      if (picked === "expired") warnUser(() => t("file.pickerExpired"));
      else if (picked) opened = { handle: picked.handle, stamp: picked.stamp };
      if (picked && picked !== "expired") file = picked.file;
    } else {
      const picked = await pickFile(ACCEPT[command] ?? "");
      if (picked === "expired") warnUser(() => t("file.pickerExpired"));
      else file = picked ?? undefined;
    }
  }
  const { reply } = await send(command, args, { file });
  // Dokumentet er byttet, og filen det hører til, følger med: ingen etter Ny, eller etter Åpne uten
  // File System Access. En fil som ikke lot seg åpne, bytter ingenting.
  if ((command === "open" && isDone(reply)) || (command === "new_document" && isOk(reply))) {
    documentFile = opened ?? null;
    copiedSinceReplaced = false;
  }
  return reply;
}

const NOT_DONE = JSON.stringify({ ok: { done: false } });
/** Filen er endret utenfra: grensesnittet spør som i desktop-appen («Filen er endret»). */
const CHANGED_ON_DISK = JSON.stringify({
  error: {
    code: "file.changedOnDisk",
    message: "file.changedOnDisk",
    params: {},
  } satisfies EngineError,
});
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
async function saveToFile(args: string): Promise<string> {
  const options = JSON.parse(args) as { saveAs?: boolean; copy?: boolean; overwrite?: boolean };
  const known = options.saveAs || options.copy ? null : documentFile;
  // Er filen endret utenfra (f.eks. lagret fra en annen fane), spør eleven før den skrives over.
  // «Skriv over» kommer tilbake med `overwrite`; en fil eleven velger nå, sjekkes ikke.
  if (known?.stamp && !options.overwrite && (await changedSince(known.handle, known.stamp)))
    return CHANGED_ON_DISK;
  let handle = known?.handle ?? null;
  const choose = handle === null;
  if (!handle) {
    const suggested = await send("web_save_name", JSON.stringify({ copy: options.copy === true }));
    // Lagre som og kopi starter i mappen filen dokumentet hører til ligger i.
    const picked = await pickSaveFile(
      (JSON.parse(suggested.reply) as { ok?: string }).ok ?? "",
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
  // Feiler skrivingen, er filen som før, så det som var kjent om den, gjelder fortsatt.
  const current = { handle: file, stamp: known?.handle === file ? known.stamp : null };
  documentFile = current;
  const written = files.at(-1);
  // Uten fil fra motoren (skal ikke skje) er ingenting skrevet, og det meldes som en skrivefeil.
  const result = written ? await writeFile(file, written.bytes) : t("file.webNoFile");
  if (result !== undefined) return failed(result);
  // Filen slik denne fanen skrev den; neste Lagre sammenligner med dette.
  current.stamp = await readStamp(file);
  return reply;
}
