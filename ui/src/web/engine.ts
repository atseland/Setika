// Motoren i webappen (W1, docs/webapp.md): WebAssembly i en Web Worker (`engine.worker.ts`). Her
// er sidens halvdel: kallene, filvelgeren og nedlastingene, avbryt, og en ny worker når motoren
// har stoppet.
import { ENGINE_PANIC, FILE_COMMANDS, FILE_READS, type Command } from "../generated/contract";
import type { EngineError } from "../generated/dto";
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
 * Oppgave-id-ene telles fra 1 i hver motor (`tasks.rs`, `next_task_id`), så etter en stopp kan en id
 * fra før peke på en annen oppgave i den nye. Til grensesnittet har hentet oppgavene på nytt
 * (`task_list`, `followTasks` i `state.ts`), avvises derfor kall med `task`, som i motoren.
 */
let oldTasks = false;
const OLD_TASK = JSON.stringify({
  error: { code: "task.notActive", message: "task not active", params: {} } satisfies EngineError,
});

let worker: Worker | undefined;
let lost = () => {};
/** `handler` kalles når motoren stoppet uten at noe kall ventet (ellers får kallene feilen). */
export const onLost = (handler: () => void) => void (lost = handler);
let nextId = 1;
const pending = new Map<number, (reply: string) => void>();
/** Siste kopi av dokumentet og innstillingene; en ny worker starter fra den. */
let latest: Snapshot | null = null;

function startWorker(): Worker {
  const started = new Worker(new URL("./engine.worker.ts", import.meta.url), { type: "module" });
  started.onmessage = (event: MessageEvent<FromWorker>) => receive(started, event.data);
  started.onerror = (event) => stopped(started, event.message);
  const start: ToWorker = {
    type: "start",
    engineUrl: ENGINE_URL,
    cancel: cancelBuffer,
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
    pending.get(message.id)?.(message.reply);
    pending.delete(message.id);
  } else if (message.type === "snapshot") latest = message.snapshot;
  else if (message.type === "crashed") stopped(from, message.reason);
}

/** Motoren stoppet: kallene som ventet, får feilen, og neste kall starter en ny worker. */
function stopped(from: Worker, reason: string) {
  if (from !== worker) return;
  console.error(`motoren stoppet: ${reason}`);
  from.terminate();
  worker = undefined;
  oldTasks = true;
  const waiting = [...pending.values()];
  pending.clear();
  for (const answer of waiting) answer(STOPPED);
  if (waiting.length === 0) lost();
}

/**
 * Send en kommando til motoren. `args` er JSON. Svaret er JSON, `{ ok }` eller `{ error }`, som
 * fra testserveren. Kalleren sender én kommando om gangen (`posts` i `transport.ts`), så
 * filvelgeren holder igjen kommandoene etter, som en dialog i appen.
 */
export async function webCall(command: Command, args: string): Promise<string> {
  // Nettleserens utskrift lager PDF-en: «Lagre som PDF» i utskriftsdialogen. Om brukeren lagret
  // eller avbrøt, får siden ikke vite, så det meldes ikke som eksportert.
  if (command === "export_pdf") {
    window.print();
    return JSON.stringify({ ok: { done: false } });
  }
  const parsed = JSON.parse(args) as { path?: unknown; task?: unknown };
  if (command === "task_list") oldTasks = false;
  else if (oldTasks && parsed.task !== undefined) return OLD_TASK;
  let file: WebFile | undefined;
  const fromRecent = parsed.path != null;
  if (FILE_READS.includes(command) && !fromRecent) {
    file = (await pickFile(ACCEPT[command] ?? "")) ?? undefined;
  }
  const target = worker ?? startWorker();
  const id = nextId++;
  return new Promise((resolve) => {
    pending.set(id, resolve);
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

// Lukker brukeren fanen med ulagrede endringer, spør nettleseren først. Siden kan ikke vise egen
// tekst her, og kopien tas litt etter hver endring, så en endring rett før lukking kan mangle.
window.addEventListener("beforeunload", (event) => {
  if (latest?.dirty) event.preventDefault();
});
