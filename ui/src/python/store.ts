// Alt Python-delappen lagrer eller henter utenfra: programmene i den valgte oppgaven (som hører til
// dokumentet i Rust; ett uten deloppgave og ett per deloppgave), utskriften fra siste kjøring, filvelgere og eksport (Rust åpner systemets dialoger), og
// bildekopiering. Panelet bruker bare denne modulen; visningsvalgene ligger i
// `AppSettings.python` (se components/pythonSettings.ts). Ingenting havner i `localStorage`: koden
// bor bare i dokumentet, så eksamensmodus og «Ny» virker som for resten av appen.
import { onNewDocument, onPendingEdits } from "../state/documentScope";
import { coalescing } from "../backend/queue";
import { refresh } from "../state";
import { call, logError } from "../backend/transport";
import type { PythonImageInput } from "../generated/dto";

/** Programmet uten deloppgave. Ellers deloppgavens bokstav (`"b"`). */
export type Letter = string;
const arg = (letter: Letter) => (letter === "" ? null : letter);

const api = {
  code: (letter: Letter) => call("python_code", { letter: arg(letter) }),
  setCode: (letter: Letter, text: string) => call("python_set_code", { letter: arg(letter), text }),
  setRun: (
    letter: Letter,
    program: number | null,
    code: string,
    output: string,
    images: PythonImageInput[],
  ) => call("python_set_run", { letter: arg(letter), program, code, output, images }),
  move: (from: Letter, to: Letter, confirmed: boolean) =>
    call("python_move", { from: arg(from), to: arg(to), confirmed }),
  remove: (letter: Letter) => call("python_delete", { letter: arg(letter) }),
  restore: () => call("python_restore", {}),
  open: () => call("python_open_file"),
  exportFile: (name: string, text: string) => call("python_export_file", { name, text }),
  saveBytes: (name: string, base64: string) => call("python_save_bytes", { name, base64 }),
};

// -- Programmet ---------------------------------------------------------------------------------

/** Hva Rust har lagret fra siste kjøring av programmet som vises: kjørt, og om koden er endret
 * siden (da hører utskriften i besvarelsen til en annen kode). Rust avgjør; panelet viser det. */
export interface RunState {
  ran: boolean;
  outdated: boolean;
}

/** Programmet Rust avviste sist (og avvisningen), til et nyere er lagret. Programmet i panelet er
 * da nyere enn dokumentet: det ligger her så det ikke går tapt om panelet bygges opp på nytt. */
let rejected: { letter: Letter; text: string; reason: unknown } | null = null;

/** Programmet til deloppgaven slik det er lagret (eller utkastet Rust avviste); `null` når
 * deloppgaven ikke har Python ennå. */
export async function loadPython(letter: Letter): Promise<{ text: string | null; run: RunState }> {
  if (rejected && rejected.letter === letter) return { text: rejected.text, run: noRun };
  const stored = await api.code(letter);
  return {
    text: stored.text === "" ? null : stored.text,
    run: { ran: stored.ran, outdated: stored.outdated },
  };
}

const noRun: RunState = { ran: false, outdated: false };

/** Er det et utkast Rust har avvist, som ikke er lagret i dokumentet? */
export const pythonRejected = () => rejected !== null;
/** Bokstaven til utkastet Rust har avvist. */
export const rejectedLetter = () => rejected?.letter ?? null;

// -- Lukking ----------------------------------------------------------------------------------
// Rust avgjør alene om vinduet kan lukkes uten spørsmål, og ser bare sitt eget dokument. Panelet
// sender endringene litt etter at eleven skrev dem, så når panelet har vært i bruk, skal skallet
// la grensesnittet sende det som venter og sjekke før vinduet lukkes (se CloseDialog).

let closeCheck: "off" | "asking" | "on" = "off";

/** Be skallet sjekke grensesnittet før lukking. Prøver igjen til skallet har fått det. */
export function checkBeforeClosing() {
  if (closeCheck !== "off") return;
  closeCheck = "asking";
  call("check_before_closing").then(
    () => void (closeCheck = "on"),
    (reason) => {
      logError(reason);
      closeCheck = "off";
      setTimeout(checkBeforeClosing, 1000);
    },
  );
}

const send = coalescing(async (letter: Letter, text: string) => {
  let state: RunState;
  try {
    state = await api.setCode(letter, text);
  } catch (reason) {
    // Utkastet beholdes; feilen leveres til den som ba om lagringen og til alle som venter på den.
    rejected = { letter, text, reason };
    return;
  }
  rejected = null;
  latest = state;
  // Dokumentet er blitt ulagret; vis det i topplinjen.
  await refresh();
});

/** Det Rust svarte på siste lagring av koden. */
let latest: RunState | null = null;

/** Lagre programmet til deloppgaven. Samles, så bare det nyeste sendes når flere kommer tett; en
 * som venter på en annen deloppgave, må være lagret før eleven bytter (`pythonSaved`). Feiler med
 * Rusts melding når programmet avvises (for stort). */
export async function savePython(letter: Letter, text: string): Promise<RunState | null> {
  await send(letter, text);
  if (rejected) throw rejected.reason;
  return latest;
}

/** Løses når alt som er bedt lagret, er lagret. Feiler så lenge det nyeste utkastet er avvist. */
export async function pythonSaved(): Promise<void> {
  await Promise.all([send.idle(), ...runSaves]);
  if (rejected) throw rejected.reason;
}

/**
 * Programmet i økten under `letter`, når det som er bedt lagret, er lagret; `null` uten program.
 * En kjøring tar det med, så utskriften lagres der programmet står når kjøringen er ferdig, også
 * når deloppgaven har fått nytt navn mens programmet ventet på `input()` (E60).
 */
export async function programAt(letter: Letter): Promise<number | null> {
  await send.idle();
  return (await api.code(letter)).id;
}

/** Et bilde fra en kjøring: figuren eller sluttbildet av turtle-tegningen, med beskrivelsen en
 * skjermleser leser opp. */
export interface RunImage {
  png: Blob;
  alt: string;
}

/** Lagringer av kjøringer som pågår, fra kjøringen er ferdig til Rust har svart. `pythonSaved`
 * venter på dem, så et bytte av oppgave eller dokument ikke slipper gjennom før lagringen: Rust
 * skriver kjøringen til oppgaven som er valgt da den kommer. */
const runSaves = new Set<Promise<void>>();

/** Siste lagring i køen: kjøringene lagres i den rekkefølgen de ble ferdige, så en eldre kjøring
 * (med turtle-bilder som tar tid) aldri lagres etter en nyere og viser seg som fersk. */
let lastRunSave: Promise<void> = Promise.resolve();

/** Kjør hele lagringen av en kjøring (også å lage bildene) som ventende for `pythonSaved`, etter
 * lagringene som er bedt om før. Det `work` kaster, kastes videre til den som venter på lagringen. */
export function trackRunSave<T>(work: () => Promise<T>): Promise<T> {
  const saving = lastRunSave.then(work);
  const settled = saving.then(
    () => undefined,
    () => undefined,
  );
  lastRunSave = settled;
  runSaves.add(settled);
  void settled.then(() => runSaves.delete(settled));
  return saving;
}

/** Lagre utskriften og bildene fra en kjøring av `code`, alt sammen eller ingenting. Koden i
 * dokumentet røres ikke: Rust sammenligner den med `code` og avgjør om utskriften er utdatert. Det
 * som er bedt lagret, er lagret først, så utskriften ikke kommer før koden den hører til. Feiler
 * med Rusts melding når kjøringen avvises (for mange eller for store bilder); forrige kjøring er da
 * merket som utdatert, og `loadPython` gir den nye tilstanden. */
export async function savePythonRun(
  letter: Letter,
  program: number | null,
  code: string,
  output: string,
  images: RunImage[],
): Promise<{ state: RunState; letter: Letter }> {
  await send.idle();
  const encoded = await Promise.all(
    images.map(async ({ png, alt }) => ({ base64: toBase64(await bytesOf(png)), alt })),
  );
  let saved: Awaited<ReturnType<typeof api.setRun>>;
  try {
    saved = await api.setRun(letter, program, code, output, encoded);
  } catch (reason) {
    // Rust har merket forrige kjøring som utdatert; besvarelsen skal vise det.
    await refresh().catch(logError);
    throw reason;
  }
  const state = { ran: saved.ran, outdated: saved.outdated };
  latest = state;
  await refresh();
  return { state, letter: saved.letter ?? "" };
}

// Lagring, åpning og lukking venter på det som er sendt; et nytt dokument kaster det som står i kø.
onPendingEdits(pythonSaved);
onNewDocument(() => {
  send.drop();
  rejected = null;
  latest = null;
});

// -- Deloppgavene (D343) ------------------------------------------------------------------------

/** Er det et program uten deloppgave i dokumentet? Fanene viser det bare sammen med andre når det
 * finnes (et program fra før, T28). */
export async function hasUnlettered(): Promise<boolean> {
  return (await api.code("")).text !== "";
}

/**
 * Flytt programmet fra `from` til `to` («Gjør til deloppgave», ny bokstav, «Ingen deloppgave»),
 * med utskriften. Det som er bedt lagret, er lagret først. `others` er deloppgavene som alt har
 * kode når Rust vil ha svar på advarselen før koden uten deloppgave flyttes (T28); da er ingenting
 * flyttet, og eleven kan prøve igjen med `confirmed`.
 */
export async function movePython(
  from: Letter,
  to: Letter,
  confirmed: boolean,
): Promise<{ moved: boolean; others: string[] }> {
  await pythonSaved();
  const moved = await api.move(from, to, confirmed);
  await refresh();
  return moved;
}

/** «Slett programmet». `false` når det ikke fantes noe program å slette (en tom, ny fane). */
export async function deletePython(letter: Letter): Promise<boolean> {
  await pythonSaved();
  const { deleted } = await api.remove(letter);
  await refresh();
  return deleted;
}

/** «Angre» etter slettingen: bokstaven programmet står under igjen. Feiler med Rusts melding når
 * bokstaven har fått et nytt program siden. */
export async function restorePython(): Promise<Letter> {
  await pythonSaved();
  const { letter } = await api.restore();
  await refresh();
  return letter ?? "";
}

// -- Filvelger og eksport ----------------------------------------------------------------------

export interface OpenedFile {
  name: string;
  text: string;
}

/** Be eleven velge et program i systemets dialog. `null` når valget avbrytes. Feiler med en
 * melding når fila ikke kan brukes (størrelse, ikke tekst). */
export async function openFile(): Promise<OpenedFile | null> {
  const opened = await api.open();
  return opened.cancelled ? null : { name: opened.name, text: opened.text };
}

/** Lagre programmet som tekstfil der eleven velger. */
export async function exportFile(name: string, text: string): Promise<boolean> {
  return (await api.exportFile(name, text)).done;
}

/** Lagre en binærfil, for eksempel et bilde programmet har laget. */
export async function saveBytes(name: string, bytes: Uint8Array | Blob): Promise<boolean> {
  return (await api.saveBytes(name, toBase64(await bytesOf(bytes)))).done;
}

const bytesOf = async (bytes: Uint8Array | Blob) =>
  bytes instanceof Blob ? new Uint8Array(await bytes.arrayBuffer()) : bytes;

function toBase64(data: Uint8Array): string {
  let binary = "";
  for (let i = 0; i < data.length; i += 0x8000)
    binary += String.fromCharCode(...data.subarray(i, i + 0x8000));
  return btoa(binary);
}

/** Legg et PNG-bilde på utklippstavla. Gir false når nettleseren eller webviewen ikke tillater det. */
export async function copyImage(png: Blob | Promise<Blob>): Promise<boolean> {
  try {
    // Løftet sendes rett inn, så Safari/WebKit regner kopieringen som en del av klikket.
    await navigator.clipboard.write([new ClipboardItem({ "image/png": png })]);
    return true;
  } catch {
    return false;
  }
}
