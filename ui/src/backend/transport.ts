// Veien til motoren, en av tre: Tauri-kommandoer i appen, WebAssembly i en Web Worker i webappen
// (`pnpm build:web`, `web/engine.ts`), og ellers HTTP mot testserveren
// (crates/setika-api/examples/e2e_server.rs).
import { Channel, invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { untrack } from "solid-js";
import { ENGINE_PANIC, FILE_COMMANDS, type Command } from "../generated/contract";
import type { Commands } from "../generated/commands";
import type { EngineError, SurfaceKind } from "../generated/dto";
import { errorText, t } from "../i18n";
import { carriedThroughQueues, serial } from "./queue";
import { ENGINE_NOT_RESTARTED, ENGINE_UNAVAILABLE } from "../web/protocol";
import { type Dropped, fileAccess } from "../web/files";
import type { OrphanOffer } from "../web/engine";

export const inApp = "__TAURI_INTERNALS__" in window;
/** Webappen (W1, docs/webapp.md): bygget med `vite build --mode web`. */
export const inWeb = import.meta.env.MODE === "web" && !inApp;
/**
 * Lagrer webappen til en fil eleven har valgt (File System Access, Chromium)? Da vet siden når filen
 * er skrevet. Ellers er lagring en nedlasting siden ikke får vite utfallet av.
 */
export const webFileAccess = () => inWeb && fileAccess();
/**
 * Motoren i webappen. Lastes bare der, så appen og testbygget ikke får den med: modusen står først,
 * så Vite ser at betingelsen er usann i de byggene og fjerner importen.
 */
const web = import.meta.env.MODE === "web" && !inApp ? import("../web/engine") : undefined;
/** Motoren i webappen når den er lastet, til det som må leses med en gang. */
let loaded: Awaited<typeof web>;
void web?.then((engine) => (loaded = engine));

/** Generasjonen til webappens motor; øker hver gang den har stoppet (`web/engine.ts`). */
export const webGeneration = () => loaded?.webEngineGeneration() ?? 0;

/** Kan en lang CAS-utregning avbrytes? I webappen krever det at siden er cross-origin-isolert. */
export const canCancel = inApp || (inWeb && globalThis.crossOriginIsolated === true);
export const cancelCalculation = (request: number): Promise<void> =>
  web
    ? web.then((engine) => engine.webCancel(request))
    : invoke<void>("cancel_calculation", { request });

// Grunnlaget for `window.__setikaIdle()`, som nettlesertestene venter på: antall kall og
// utsatte sendinger som er underveis, og hvor mange som noen gang er startet.
let busy = 0;
let started = 0;

/** Merk at noe er underveis, til den returnerte funksjonen kalles. */
export function track(): () => void {
  busy++;
  started++;
  let done = false;
  return () => {
    if (!done) busy--;
    done = true;
  };
}

const frame = () => new Promise((done) => requestAnimationFrame(done));
/** Ferdig når ingenting er underveis, og ingenting nytt starter mens skjermen tegnes (ikke i appen,
 * der kallene ikke telles). */
export const idle = async () => {
  for (;;) {
    const before = started;
    await new Promise((done) => setTimeout(done));
    await frame();
    await frame();
    if (busy === 0 && started === before) return;
  }
};
if (!inApp) Object.assign(window, { __setikaIdle: idle });

/**
 * Kan noe gå tapt om webappen lukkes nå: noe ulagret i motoren, eller et kall eller en utsatt
 * sending som er underveis? Leses med en gang, i `beforeunload` (`files.ts`).
 */
export const webUnsaved = () => busy > 0 || (loaded?.webDirty() ?? false);
/** Webappen: er dokumentet slik det er nå, lastet ned som kopi? Leses i `beforeunload` (`files.ts`). */
export const webDownloaded = () => busy === 0 && (loaded?.webDownloaded() ?? false);

/** Webappen: en lagring er ikke bekreftet ennå, eller ikke lenger (`document/files.ts`). */
export const webUnconfirmed = (value: boolean) => loaded?.webUnconfirmed(value);
/** Webappen: last ned dokumentet uten å lagre. Filnavnet, eller `null` når det ikke gikk. */
export const downloadCopy = async () => (await loaded?.webDownloadDocument()) ?? null;
/** Webappen: ta en kopi nå og vent til den er skrevet, før siden lastes på nytt. `false` når den
 * ikke kan stoles på (T31). */
export const copyBeforeReload = async () => (await loaded?.webCopyNow()) ?? false;

/** `handler` kalles med grunnen når en ny motor i webappen ikke kunne bygge opp kopien. */
export const onEngineRescue = (handler: (reason: string) => void) =>
  void web?.then((engine) => engine.onRescue(handler));
/** Last ned kopien motoren ikke kunne bygge opp; den beholdes til `rescueDiscard`. Returnerer filnavnet. */
export const rescueDownload = () => {
  loaded?.webRescueDownload();
  return loaded?.RESCUE_NAME ?? "";
};
export const rescueDiscard = () => loaded?.webRescueDiscard();

/** `handler` kalles med kopiene fra faner som krasjet, når lageret er lest (og ved hver endring). */
export const onEngineOrphans = (handler: (offer: OrphanOffer) => void) =>
  void web?.then((engine) => engine.onOrphans(handler));
/** `handler` kalles når motoren er byttet ut med en gjenopprettet kopi. */
export const onEngineReplaced = (handler: () => void) =>
  void web?.then((engine) => engine.onReplaced(handler));
/** Last ned en forlatt kopi; den beholdes. Returnerer filnavnet. */
export const orphanDownload = (key: string) => loaded?.webOrphanDownload(key) ?? "";
/** Skjul en forlatt kopi; den slettes når den er 1 dag gammel. */
export const orphanDiscard = (key: string) => loaded?.webOrphanDiscard(key);
/** Gjenopprett en forlatt kopi i denne fanen. */
export const orphanRestore = (key: string) => loaded?.webOrphanRestore(key);
/** «Ikke nå»: slipp kopiene, så en annen fane kan tilby dem. */
export const orphanDismiss = () => loaded?.webOrphanDismiss();

/** Appen utfører kommandoene i den rekkefølgen de sendes. Testserveren tar hver forbindelse for
 * seg, så her sendes neste kommando først når den forrige er besvart. */
const posts = serial();

/** Motorens svar på en kommando som fikk panic (crates/setika-api/src/guard.rs). */

/** Kallet ble stoppet av en feil i motoren. Den har ryddet opp og tar imot nye kommandoer. */
export class EngineCrashed {
  toString() {
    return t("engine.crashed");
  }
}

/** Webappen: motoren lot seg ikke laste. Eleven har fått beskjed én gang (`onEngineUnavailable`). */
export class EngineUnavailable {
  toString() {
    return t("engine.unavailable");
  }
}

/** Webappen: en ny motor lot seg ikke laste etter et stopp; dokumentet står i minnet (`web/engine.ts`). */
export class EngineNotRestarted {
  toString() {
    return t("engine.notRestarted");
  }
}

/** Motoren avviste kallet. `String()` gir teksten på valgt språk. */
export class EngineFailure {
  readonly error: EngineError;

  constructor(error: EngineError) {
    this.error = error;
  }
  toString() {
    return errorText(this.error);
  }
}

const isEngineError = (error: unknown): error is EngineError =>
  typeof error === "object" && error !== null && "code" in error && "message" in error;

/**
 * Teksten eleven ser for en avvist handling, på valgt språk. Motorens feil kommer som
 * [`EngineFailure`] eller [`EngineCrashed`]; skallet og nettet kan gi `Error` eller tekst. Alt annet
 * får den generelle meldingen, så eleven aldri ser «[object Object]» (E26).
 */
export function reasonText(reason: unknown): string {
  if (
    reason instanceof EngineFailure ||
    reason instanceof EngineCrashed ||
    reason instanceof EngineUnavailable ||
    reason instanceof EngineNotRestarted
  )
    return reason.toString();
  if (isEngineError(reason)) return errorText(reason);
  if (reason instanceof Error) return reason.message;
  if (typeof reason === "string") return reason;
  return t("engine.crashed");
}

let crashed = () => {};
/** `handler` kalles hver gang motoren har måttet stoppe en kommando. */
export const onEngineCrash = (handler: () => void) => void (crashed = handler);

/** `handler` kalles én gang når webappens motor ikke lot seg laste. */
export const onEngineUnavailable = (handler: () => void) =>
  void web?.then((engine) => engine.onUnavailable(handler));

/** Skallets egne feil er tekst; motorens er koder. */
function engineError(error: unknown): unknown {
  if (!isEngineError(error)) return error;
  if (error.code === ENGINE_UNAVAILABLE) return new EngineUnavailable();
  if (error.code === ENGINE_NOT_RESTARTED) return new EngineNotRestarted();
  if (error.code !== ENGINE_PANIC) return new EngineFailure(error);
  crashed();
  return new EngineCrashed();
}

const reported = <T>(reply: Promise<T>) =>
  reply.catch((error: unknown) => Promise.reject(engineError(error)));

/** Svaret fra testserveren eller webappens motor, `{ ok }` eller `{ error }`, som tekst. */
function parsed<T>(text: string): T {
  const reply = JSON.parse(text) as { ok?: T; error?: EngineError };
  if (reply.error !== undefined) throw engineError(reply.error);
  return reply.ok as T;
}

async function fetchRpc(body: string): Promise<string> {
  const response = await fetch("/rpc", {
    method: "POST",
    headers: { "content-type": "application/json" },
    body,
  });
  if (!response.ok) throw new Error(`HTTP ${response.status}`);
  return response.text();
}

/** Velgeren `pickBeforeQueue` åpnet; kallet `command` som kommer etter, får den. */
let early:
  | { command: Command; picked: ReturnType<NonNullable<typeof loaded>["webPickNow"]> }
  | undefined;

/**
 * Webappen: åpne filvelgeren `command` trenger nå, før det som går foran kallet i køen (E36 (4)).
 * Brukeraktiveringen fra klikket varer bare noen sekunder. `raw` gir velgeren til det neste kallet
 * `command`; `forgetPick` fjerner den om kallet aldri kom.
 */
export function pickBeforeQueue(command: Command, args: object, suggestedName?: string) {
  early = loaded && {
    command,
    picked: loaded.webPickNow(command, JSON.stringify(args), suggestedName),
  };
}
export const forgetPick = () => void (early = undefined);

/** Kommandoen som tekst til motoren: til workeren i webappen, ellers over HTTP. */
function raw(command: Command, args: object): Promise<string> {
  // Argumentene leses nå, ikke når køen kommer til dem.
  if (!web) {
    const body = JSON.stringify({ command, args });
    return posts(() => fetchRpc(body));
  }
  const text = JSON.stringify(args);
  // Oppgave-id-ene i kallet hører til oppgavelisten grensesnittet har nå. Før motoren er lastet,
  // har ingen motor stoppet, så generasjonen er 0.
  const listed = loaded?.webTaskGeneration() ?? 0;
  // Velgeren åpnes før køen, mens klikket gjelder (E36 (4)).
  const armed = early?.command === command ? early.picked : undefined;
  if (early?.command === command) early = undefined;
  const picked = armed ?? loaded?.webPickNow(command, text);
  return posts(async () => (await web).webCall(command, text, listed, picked));
}

function post<T>(command: Command, args: object): Promise<T> {
  const done = track();
  const reply = raw(command, args).then(parsed<T>);
  void reply.then(done, done);
  return reply;
}

// Testene kaller motoren i webappen utenom grensesnittet, i samme kø (`ui/e2e/harness.mjs`), og
// avbryter som Avbryt-knappen gjør.
if (web) {
  void web.then((engine) => engine.onLost(() => crashed()));
  Object.assign(window, {
    __setikaCancel: cancelCalculation,
    __setikaRpc: (command: Command, args: object = {}) => {
      const done = track();
      const reply = raw(command, args).then((text) => JSON.parse(text) as unknown);
      void reply.then(done, done);
      return reply;
    },
  });
}

// Flaten et kall gjelder. Hver motorkommando får den med som `surface`, så motoren kjører den på den
// flaten uansett hvilken som er valgt der nå (`rpc::call`). Valget (`set_surface`) styrer bare hva
// `ui_snapshot` viser og hvor bevegelser ender; ingen kommando skal avhenge av det.
let surfaceSource: () => SurfaceKind = () => "plane";
/** `get` gir flaten som vises; kall uten annen beskjed gjelder den. Settes av `state/content.ts`. */
export const onSurfaceSource = (get: () => SurfaceKind) => void (surfaceSource = get);

let pinned: SurfaceKind | undefined;
/** Flaten et kall gjelder nå: den `onSurface` har satt, ellers den som vises. */
export const currentSurface = (): SurfaceKind => pinned ?? surfaceSource();

/**
 * Kjør `work` slik at motorkommandoene den sender først (før første `await`), gjelder `surface`.
 * Køene i `queue.ts` gjør dette selv med flaten som gjaldt da oppgaven ble lagt inn, så en sending
 * som venter, ikke havner på en flate brukeren har gått videre til.
 */
export function onSurface<T>(surface: SurfaceKind, work: () => T): T {
  const before = pinned;
  pinned = surface;
  try {
    return work();
  } finally {
    pinned = before;
  }
}

// Oppgaven et kall er sendt fra, på samme måte som flaten: hver kommando får den med som `task`, og
// motoren avviser kallet hvis en annen oppgave er valgt da det kommer fram (`rpc::check_task`). Et
// kall som ligger i kø eller er underveis når oppgaven byttes, treffer da ikke den nye.
let taskSource: () => number = () => 0;
/** `get` gir id-en til oppgaven som vises (0 før den er kjent). Settes av `state/content.ts`. */
export const onTaskSource = (get: () => number) => void (taskSource = get);

let pinnedTask: number | undefined;
const currentTask = (): number => pinnedTask ?? taskSource();

function onTask<T>(task: number, work: () => T): T {
  const before = pinnedTask;
  pinnedTask = task;
  try {
    return work();
  } finally {
    pinnedTask = before;
  }
}

// Flaten og oppgaven er et øyeblikksbilde fra da oppgaven ble lagt inn, og arbeidet i køene kjøres
// senere; ingen av dem skal spores av effekten som la oppgaven inn (S11).
carriedThroughQueues(() => {
  const { surface, task } = untrack(() => ({ surface: currentSurface(), task: currentTask() }));
  return (work) => untrack(() => onSurface(surface, () => onTask(task, work)));
});

/** Oppgaven kallet er sendt fra, når den er kjent. */
function withTask(args: object): object {
  const task = currentTask();
  if (Array.isArray(args) || task === 0 || "task" in args) return args;
  return { ...args, task };
}

/** `set_surface` har selv et argument som heter `surface`; filkommandoene gjelder hele dokumentet. */
function onItsSurface(command: Command, args: object): object {
  if (command === "set_surface" || Array.isArray(args) || "surface" in args) return withTask(args);
  return withTask({ ...args, surface: currentSurface() });
}

/** Det grensesnittet legger til for alle motorkommandoer; motoren tar det ut igjen (`rpc::call`). */
interface Envelope {
  surface?: SurfaceKind;
  task?: number;
}
type Args<C extends keyof Commands> = Commands[C]["args"] & Envelope;
/** Kommandoer uten påkrevde felt kan kalles uten argumenter. */
type CallArgs<C extends keyof Commands> =
  // oxlint-disable-next-line typescript/no-empty-object-type -- tester om alle feltene er valgfrie
  {} extends Args<C> ? [args?: Args<C>] : [args: Args<C>];

// `Command` (listene i kontrakten) og `Commands` (signaturene) skal ha de samme navnene; Rust-testen
// `every_command_has_one_signature` krever det, og her feiler `tsc` hvis filene ikke er fra samme kjøring.
type SameNames = [Command] extends [keyof Commands]
  ? [keyof Commands] extends [Command]
    ? true
    : never
  : never;
export const commandNamesAgree: SameNames = true;

/** Send en kommando. Argumentene og svaret er typene Rust oppgir for kommandoen (`generated/commands.ts`). */
export function call<C extends keyof Commands>(
  command: C,
  ...args: CallArgs<C>
): Promise<Commands[C]["reply"]>;
export function call(command: Command, args: object = {}): Promise<unknown> {
  // Skallets egne kommandoer (`SHELL_COMMANDS`) går ikke til motoren.
  if (inApp && (command === "close_window" || command === "check_before_closing"))
    return reported(invoke<unknown>(command, args as Record<string, unknown>));
  if (inApp && FILE_COMMANDS.includes(command))
    return reported(invoke<unknown>("file", { command, args: withTask(args) }));
  const sent = onItsSurface(command, args);
  if (!inApp) return post<unknown>(command, sent);
  // Motorkommandoer køes i skallet og kjøres på en egen tråd; svaret kommer på kanalen.
  return new Promise<unknown>((resolve, reject) => {
    const reply = new Channel<{ ok?: unknown; error?: EngineError }>();
    reply.onmessage = (m) => (m.error != null ? reject(engineError(m.error)) : resolve(m.ok));
    invoke("engine", { command, args: sent, reply }).catch(reject);
  });
}

let hostFailed = (reason: unknown) => console.error(reason);
/** `handler` kalles hvis grensesnittet ikke får abonnert på en hendelse fra skallet. */
export const onHostFailure = (handler: (reason: unknown) => void) => void (hostFailed = handler);

/** Hendelser fra skallet. I nettleseren kommer de som DOM-hendelsen `setika:<navn>`. */
export function onHost<T>(
  event: "close-requested" | "menu" | "open-file" | "backup-failed",
  handler: (payload: T) => void,
) {
  if (!inApp) {
    const forward = (e: Event) => handler((e as CustomEvent<T>).detail);
    window.addEventListener(`setika:${event}`, forward);
    return () => window.removeEventListener(`setika:${event}`, forward);
  }
  // Uten abonnementet kommer f.eks. aldri spørsmålet ved lukking; det må brukeren få vite.
  const stop = listen<T>(event, (e) => handler(e.payload)).catch((reason: unknown) => {
    hostFailed(reason);
    return undefined;
  });
  return () => void stop.then((unlisten) => unlisten?.());
}

/** Skriv en feil til skallets logg (stderr). I nettleseren finnes ingen. */
export function logError(reason: unknown) {
  if (!inApp) return;
  const text =
    reason instanceof Error ? `${reason.message}\n${reason.stack ?? ""}` : String(reason);
  void invoke("log_frontend_error", { text }).catch(() => undefined);
}

/** Skaler hele grensesnittet. */
export function setZoom(factor: number) {
  if (inApp) void invoke("set_zoom", { factor }).catch(() => undefined);
  else document.documentElement.style.zoom = factor === 1 ? "" : String(factor);
}

/** Åpne en lenke i nettleseren. Skallet åpner bare adressene i «Om Setika» og
 * tilbakemeldingsskjemaet, og ingen under eksamen. Utenfor appen er lenken en vanlig lenke, så dette kalles bare i appen. */
export const openLink = (url: string): Promise<void> => invoke<void>("open_link", { url });

/** Automatisk oppdatering i appen (KR16, `src-tauri/src/update.rs`). `configured` er usann i bygg
 * uten oppdatering; `locked` betyr at skolen har bestemt. Webappen har ingen. */
export type UpdateSettings = { configured: boolean; on: boolean; locked: boolean };
export const updateSettings = (): Promise<UpdateSettings | undefined> =>
  inApp ? invoke<UpdateSettings>("update_settings") : Promise.resolve(undefined);
export const setAutoUpdate = (on: boolean): Promise<void> =>
  invoke<void>("set_auto_update", { on });

/**
 * Webappen: gi neste `open` dokumentet eleven slapp på siden i stedet for filvelgeren (`null`
 * tar tilbudet tilbake). Svarer når motoren har det, så `open` etterpå får det.
 */
export async function offerDroppedFile(dropped: Dropped | null): Promise<void> {
  (await web)?.webOfferFile(dropped);
}

/**
 * Venter en fil systemet ba appen åpne (dobbeltklikk, «Åpne med»)? `alreadyOpen`: det var fila som
 * alt er åpen (`Waiting` i `src-tauri/src/launch.rs`). Webappen får aldri en.
 */
export const launchedFile = (): Promise<"none" | "open" | "alreadyOpen"> =>
  inApp ? invoke<"none" | "open" | "alreadyOpen">("launched_file") : Promise.resolve("none");

/** Åpne fila systemet ba om, med samme `open` i motoren som Fil > Åpne. Stien kjenner bare skallet. */
export const openLaunchedFile = (): Promise<{ done: boolean }> =>
  reported(invoke<{ done: boolean }>("open_launched"));

/**
 * Etter «Gjenopprett»: glem fila systemet ba appen åpne hvis det er den arbeidet kom fra (så det
 * gjenopprettede arbeidet står). En annen fil venter og åpnes som ellers.
 */
export const forgetLaunchedFile = (): Promise<void> =>
  inApp ? reported(invoke<void>("forget_launched")) : Promise.resolve();

/** Vis systemets utskriftsdialog. Safe Exam Browser har ingen; der vises ingen «Skriv ut» (`inSeb`). */
export const printPage = (): Promise<void> => {
  if (inApp) return invoke<void>("print_page");
  window.print();
  return Promise.resolve();
};
