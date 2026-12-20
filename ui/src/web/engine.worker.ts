// Motoren i webappen: WebAssembly-bygget av `crates/setika-web`, i en egen worker så en lang
// utregning ikke låser siden. Kommandoene kjøres én om gangen, i den rekkefølgen de kommer.
import type { FromWorker, Snapshot, ToWorker, WebFile } from "./protocol";

/** Det `wasm-bindgen` lager (`crates/setika-web/src/engine.rs`). */
type Engine = {
  default(init: { module_or_path: string }): Promise<unknown>;
  call(command: string, args: string): string;
  call_file(
    command: string,
    args: string,
    name: string | undefined,
    bytes: Uint8Array | undefined,
    saveName: string | undefined,
  ): { reply: string; files: WebFile[] };
  state(): string;
  dirty(): boolean;
  task_mark(): number;
  /** `{ error }` når dokumentet ikke lar seg lagre; et unntak er en panic. */
  snapshot(): Snapshot | { error: string };
  restore(document: Uint8Array, settings: string, extras: string, active: number): string;
  continue_task_ids(next: number): void;
  set_profile(name: string): string;
  set_cancel_flag(flag: Int32Array): void;
};

/** Hvor lenge etter siste endring kopien tas. */
const SNAPSHOT_DELAY_MS = 300;

const scope = self as unknown as {
  postMessage(message: FromWorker, transfer?: Transferable[]): void;
  onmessage: ((event: MessageEvent<ToWorker>) => void) | null;
  close(): void;
};
const post = (message: FromWorker, transfer: Transferable[] = []) =>
  scope.postMessage(message, transfer);

let engine: Engine | undefined;
/** Meldinger som kom før motoren var lastet. */
const early: ToWorker[] = [];
let lastState = "";
let timer: ReturnType<typeof setTimeout> | undefined;

/** Motoren har stoppet: siden starter en ny worker. Denne tar ikke imot mer. */
function crashed(reason: unknown) {
  engine = undefined;
  post({ type: "crashed", reason: String(reason) });
  scope.onmessage = null;
  scope.close();
}

/** Ta en kopi og send den til siden. `false` når den ikke lot seg ta. */
function snapshot(): boolean {
  timer = undefined;
  if (!engine) return false;
  try {
    const copy = engine.snapshot();
    // En vanlig feil (dokumentet lar seg ikke lagre) stopper ikke motoren; siden varsler eleven.
    if ("error" in copy) {
      post({ type: "copyFailed", error: copy.error });
      return false;
    }
    post({ type: "snapshot", snapshot: copy, state: lastState }, [copy.document.buffer]);
    return true;
  } catch (reason) {
    crashed(reason);
    return false;
  }
}

/** Kommandoer som bytter dokumentet: kopien tas med en gang, så den gamle ikke står lenge (E86 (2)). */
const REPLACING = ["open", "new_document"];

/** Tilstanden (`state`) da eleven sist lastet ned en kopi; endres den, gjelder ikke kopien lenger. */
let downloadedState: string | undefined;

/** Ta en ny kopi litt etter at innholdet eller «ulagret» har endret seg. `now` er `running.state()`. */
function watch(now: string, command: string) {
  if (now === lastState) return;
  lastState = now;
  clearTimeout(timer);
  timer = setTimeout(snapshot, REPLACING.includes(command) ? 0 : SNAPSHOT_DELAY_MS);
}

/** Det siden følger etter hvert kall: om noe er ulagret, id-en neste oppgave får, og om
 * dokumentet er uendret siden siste nedlastede kopi. `now` er `running.state()`. */
const after = (running: Engine, now: string) => ({
  dirty: running.dirty(),
  nextTask: running.task_mark(),
  downloaded: now === downloadedState,
  state: now,
});

/** En kopi av dokumentet som fil, uten at motoren lagrer (siden laster den ned). */
function copyDocument(running: Engine, id: number, now: string) {
  const copy = running.snapshot();
  const failed = "error" in copy;
  if (!failed) downloadedState = now;
  post(
    {
      type: "reply",
      id,
      reply: failed ? `{"error":${copy.error}}` : '{"ok":null}',
      files: failed ? [] : [{ name: "", bytes: copy.document }],
      ...after(running, now),
    },
    failed ? [] : [copy.document.buffer],
  );
}

function run(message: ToWorker) {
  if (message.type !== "call" || !engine) return;
  const running = engine;
  try {
    // Tilstanden leses én gang per kall (den hasher innstillingene): til svaret og til kopien.
    let now: string;
    if (message.command === "web_download") {
      now = running.state();
      copyDocument(running, message.id, now);
    } else if (message.command === "web_copy") {
      // Kopien tas nå, ikke etter pausen: siden skal lastes på nytt og hente den fram (T31). Den
      // sendes før svaret, så siden har den når svaret kommer.
      now = running.state();
      clearTimeout(timer);
      lastState = now;
      const copied = snapshot();
      if (engine !== running) return;
      const reply = `{"ok":${copied}}`;
      post({ type: "reply", id: message.id, reply, files: [], ...after(running, now) });
      return;
    } else if (message.fileCommand) {
      const { reply, files } = running.call_file(
        message.command,
        message.args,
        message.file?.name,
        message.file?.bytes,
        message.saveName,
      );
      now = running.state();
      // PDF-en i en prøve (`web/tao.ts`) hører til dokumentet slik det er nå: kopien går før svaret,
      // så siden vet hvilket dokument PDF-en ble laget fra, også om en endring venter på pausen.
      // Lot kopien seg ikke ta, sier svaret det, så prøven ikke får PDF-en med en eldre kopi.
      let copied = true;
      if (message.command === "export_pages_pdf" && files.length > 0) {
        clearTimeout(timer);
        lastState = now;
        copied = snapshot();
        if (engine !== running) return;
      }
      post(
        {
          type: "reply",
          id: message.id,
          reply,
          files,
          ...after(running, now),
          ...(copied ? {} : { copyFailed: true as const }),
        },
        files.map((f) => f.bytes.buffer),
      );
    } else {
      const reply = running.call(message.command, message.args);
      now = running.state();
      post({ type: "reply", id: message.id, reply, files: [], ...after(running, now) });
    }
    watch(now, message.command);
  } catch (reason) {
    // En panic i WebAssembly stopper hele instansen; den kan ikke brukes videre.
    crashed(reason);
  }
}

async function start(message: Extract<ToWorker, { type: "start" }>) {
  const glue = (await import(/* @vite-ignore */ `${message.engineUrl}setika_web.js`)) as Engine;
  await glue.default({ module_or_path: `${message.engineUrl}setika_web_bg.wasm` });
  if (message.cancel) glue.set_cancel_flag(new Int32Array(message.cancel));
  // Før noe annet: også en motor uten kopi skal ikke gi oppgave-id-er den forrige alt har gitt.
  glue.continue_task_ids(message.nextTask);
  // Profilen før kopien: hver ny motor i fanen låses til den samme (KR1).
  if (message.profile !== null) {
    const profiled = JSON.parse(glue.set_profile(message.profile)) as { error?: unknown };
    if (profiled.error !== undefined)
      post({ type: "profileFailed", error: JSON.stringify(profiled.error) });
  }
  if (message.restore) {
    const { document, settings, extras, active } = message.restore;
    const restored = JSON.parse(glue.restore(document, settings, extras, active)) as {
      error?: unknown;
    };
    // Motoren starter tom; siden sier fra, så eleven ikke tror dokumentet er der (R2-WEB L5-C-6).
    if (restored.error !== undefined)
      post({ type: "restoreFailed", error: JSON.stringify(restored.error) });
  }
  engine = glue;
  lastState = glue.state();
  post({ type: "ready", state: lastState });
  for (const waiting of early.splice(0)) run(waiting);
}

scope.onmessage = (event) => {
  const message = event.data;
  if (message.type === "start") start(message).catch(crashed);
  else if (engine) run(message);
  else early.push(message);
};
