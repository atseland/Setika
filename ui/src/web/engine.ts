// Motoren i webappen (W1, docs/webapp.md): WebAssembly i en Web Worker (`engine.worker.ts`). Her
// er sidens halvdel: kallene, filvelgeren og nedlastingene, avbryt, og en ny worker når motoren
// har stoppet.
import { ENGINE_PANIC, FILE_COMMANDS, FILE_READS, type Command } from "../generated/contract";
import type { EngineError } from "../generated/dto";
import { errorText, t } from "../i18n";
import { warnUser } from "../toast";
import { ACCEPT, download, pickFile } from "./files";
import type { FromWorker, Snapshot, ToWorker, WebFile } from "./protocol";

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

/**
 * Hver worker er en generasjon; den øker når motoren stopper. En ny motor gir oppgavene nye id-er
 * (`continue_task_ids` i `crates/skolecas-api/src/tasks.rs`). Et kall med `task` er merket med
 * generasjonen oppgavelisten grensesnittet hadde da kallet ble lagt i kø (`listed`); er det en
 * annen enn motorens, avvises det som i motoren («Oppgaven ble byttet»), også når det kommer fram
 * etter at listen er hentet på nytt (`followTasks` i `state.ts`).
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
let lost = () => {};
/** `handler` kalles når motoren stoppet uten at noe kall ventet (ellers får kallene feilen). */
export const onLost = (handler: () => void) => void (lost = handler);
let nextId = 1;
const pending = new Map<number, { command: Command; answer: (reply: string) => void }>();
/** Siste kopi av dokumentet og innstillingene; en ny worker starter fra den. */
let latest: Snapshot | null = null;
/** Er noe ulagret etter siste svar fra motoren? */
let dirty = false;
/** Den høyeste id-en neste oppgave skulle fått, fra alle svarene; en ny motor starter der. */
let nextTask = 1;
/** Kopien kunne ikke tas sist; eleven er varslet til en kopi lykkes igjen. */
let copyFailing = false;

/** Er noe ulagret i motoren nå (ikke bare i siste kopi)? */
export const webDirty = () => dirty;

function startWorker(): Worker {
  const started = new Worker(new URL("./engine.worker.ts", import.meta.url), { type: "module" });
  started.onmessage = (event: MessageEvent<FromWorker>) => receive(started, event.data);
  started.onerror = (event) => stopped(started, event.message);
  const start: ToWorker = {
    type: "start",
    engineUrl: ENGINE_URL,
    cancel: cancelBuffer,
    // Ingen id grensesnittet har sett, brukes om igjen: heller ikke uten kopi, eller for oppgaver
    // lagt til etter kopien.
    nextTask,
    restore: latest,
  };
  started.postMessage(start);
  worker = started;
  return started;
}

function receive(from: Worker, message: FromWorker) {
  if (from !== worker) return;
  if (message.type === "reply") {
    for (const file of message.files) download(file);
    dirty = message.dirty;
    nextTask = Math.max(nextTask, message.nextTask);
    const call = pending.get(message.id);
    pending.delete(message.id);
    if (call?.command === "task_list" && message.reply.startsWith('{"ok"')) listed = generation;
    call?.answer(message.reply);
  } else if (message.type === "snapshot") {
    latest = message.snapshot;
    copyFailing = false;
  } else if (message.type === "copyFailed") {
    // Motoren regner videre; bare kopien mangler. Eleven får vite det én gang.
    if (copyFailing) return;
    copyFailing = true;
    const reason = errorText(JSON.parse(message.error) as EngineError);
    warnUser(() => t("engine.copyFailed", { reason }));
  } else if (message.type === "restoreFailed") {
    const reason = errorText(JSON.parse(message.error) as EngineError);
    warnUser(() => t("engine.restoreFailed", { reason }));
  } else if (message.type === "crashed") stopped(from, message.reason);
}

/** Motoren stoppet: kallene som ventet, får feilen, og neste kall starter en ny worker. */
function stopped(from: Worker, reason: string) {
  if (from !== worker) return;
  console.error(`motoren stoppet: ${reason}`);
  from.terminate();
  worker = undefined;
  generation++;
  const waiting = [...pending.values()];
  pending.clear();
  for (const { answer } of waiting) answer(STOPPED);
  if (waiting.length === 0) lost();
}

/**
 * Send en kommando til motoren. `args` er JSON. Svaret er JSON, `{ ok }` eller `{ error }`, som
 * fra testserveren. Kalleren sender én kommando om gangen (`posts` i `transport.ts`), så
 * filvelgeren holder igjen kommandoene etter, som en dialog i appen. `listedThen` er
 * [`webTaskGeneration`] da kallet ble lagt i kø.
 */
export async function webCall(command: Command, args: string, listedThen: number): Promise<string> {
  // Nettleserens utskrift lager PDF-en: «Lagre som PDF» i utskriftsdialogen. Om brukeren lagret
  // eller avbrøt, får siden ikke vite, så det meldes ikke som eksportert.
  if (command === "export_pdf") {
    window.print();
    return JSON.stringify({ ok: { done: false } });
  }
  const parsed = JSON.parse(args) as { path?: unknown; task?: unknown };
  if (command !== "task_list" && parsed.task !== undefined && listedThen !== generation)
    return OLD_TASK;
  let file: WebFile | undefined;
  const fromRecent = parsed.path != null;
  if (FILE_READS.includes(command) && !fromRecent) {
    // Uten fil svarer motoren som når velgeren lukkes uten valg.
    const picked = await pickFile(ACCEPT[command] ?? "");
    if (picked === "expired") warnUser(() => t("file.pickerExpired"));
    else file = picked ?? undefined;
  }
  const target = worker ?? startWorker();
  const id = nextId++;
  return new Promise((resolve) => {
    pending.set(id, { command, answer: resolve });
    const message: ToWorker = {
      type: "call",
      id,
      command,
      args,
      fileCommand: FILE_COMMANDS.includes(command),
      file,
    };
    target.postMessage(message);
  });
}
