// Filer i webappen: filvelgeren og nedlastinger. Motoren leser og skriver bare det den får med
// kallet (`crates/skolecas-doc/src/web_files.rs`).
import { MAX_FILE_BYTES, type Command } from "../generated/contract";
import type { WebFile } from "./protocol";

/**
 * Filtypene velgeren viser for hver kommando i `FILE_READS`, som i appens dialoger
 * (`src-tauri/src/policy.rs`). `unit/web-files.test.mjs` sjekker at alle er med.
 */
export const ACCEPT: Partial<Record<Command, string>> = {
  open: ".skcas",
  customtool_import: ".skverktøy",
  sheet_import_csv: ".csv,.tsv,.txt,.xlsx",
  python_open_file: ".py,.csv,.txt,.tsv,.json,.dat",
};

/**
 * La brukeren velge en fil. `null` når velgeren lukkes uten valg. `expired` når nettleseren ikke
 * vil vise velgeren: den gjør det bare like etter et klikk (brukeraktivering, ca. 5 s i Chromium),
 * og sender ellers verken `change` eller `cancel`, så kallet ville ventet for alltid og holdt
 * motorkøen (R2-WEB L1-C-02). Av en stor fil leses høyst [`MAX_FILE_BYTES`] + 1 byte, så motoren
 * avviser den med sin egen melding uten at hele filen er lest inn (L5-G-4).
 */
export function pickFile(accept: string): Promise<WebFile | null | "expired"> {
  // Nettlesere uten `userActivation` sier ingenting; da prøves velgeren som før.
  if ((navigator as Partial<Navigator>).userActivation?.isActive === false) {
    return Promise.resolve("expired");
  }
  return new Promise((resolve, reject) => {
    const input = document.createElement("input");
    input.type = "file";
    input.accept = accept;
    input.hidden = true;
    const done = () => input.remove();
    input.addEventListener("cancel", () => {
      done();
      resolve(null);
    });
    input.addEventListener("change", () => {
      done();
      const file = input.files?.[0];
      if (!file) return resolve(null);
      file
        .slice(0, MAX_FILE_BYTES + 1)
        .arrayBuffer()
        .then((buffer) => resolve({ name: file.name, bytes: new Uint8Array(buffer) }), reject);
    });
    document.body.append(input);
    input.click();
  });
}

const TYPES: Record<string, string> = {
  svg: "image/svg+xml",
  png: "image/png",
  pdf: "application/pdf",
  gif: "image/gif",
  csv: "text/csv",
  xlsx: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
  md: "text/markdown",
  py: "text/x-python",
  txt: "text/plain",
  json: "application/json",
};

/** Last ned en fil motoren har lagret. */
export function download({ name, bytes }: WebFile) {
  const type = TYPES[name.split(".").pop()?.toLowerCase() ?? ""] ?? "application/octet-stream";
  const url = URL.createObjectURL(new Blob([bytes as Uint8Array<ArrayBuffer>], { type }));
  const link = document.createElement("a");
  link.href = url;
  link.download = name;
  link.hidden = true;
  document.body.append(link);
  link.click();
  link.remove();
  // Nettleseren har startet nedlastingen når klikket er behandlet.
  setTimeout(() => URL.revokeObjectURL(url), 60_000);
}

// File System Access (Chromium, B19): lagringsdialogen gir et håndtak til filen eleven velger, og
// siden skriver selv til den. Navnet eleven velger, blir dokumentets navn, og neste Lagre skriver
// til samme fil uten dialog. Andre nettlesere har ikke API-et og laster ned som før.

/** Det av File System Access som brukes; TypeScripts DOM-typer mangler velgerne og tillatelsene. */
type Permission = "granted" | "denied" | "prompt";
type Picker = {
  id?: string;
  startIn?: FileSystemHandle;
  types?: { description?: string; accept: Record<string, string[]> }[];
};
export type FileHandle = FileSystemFileHandle & {
  queryPermission?(options: { mode: "readwrite" }): Promise<Permission>;
  requestPermission?(options: { mode: "readwrite" }): Promise<Permission>;
};
type AccessWindow = {
  showSaveFilePicker?(options: Picker & { suggestedName?: string }): Promise<FileHandle>;
  showOpenFilePicker?(options: Picker): Promise<FileHandle[]>;
};
const access = () => window as unknown as AccessWindow;

/**
 * Har nettleseren File System Access? Leses ved hvert kall, så testene kan ta det bort eller
 * erstatte det (`ui/e2e/harness.mjs`). Krever en sikker side (https eller localhost).
 */
export const fileAccess = () =>
  typeof access().showSaveFilePicker === "function" &&
  typeof access().showOpenFilePicker === "function";

/** Velgerne husker mappen under samme id, så Åpne og Lagre starter der eleven var sist. */
const PICKER: Picker = {
  id: "skolecas",
  types: [{ accept: { "application/x-skolecas": [".skcas"] } }],
};

/**
 * Vis en av velgerne. `null` når eleven avbryter. `expired` når nettleseren ikke vil vise den:
 * bare like etter et klikk eller en tast (som [`pickFile`]), ellers `SecurityError`. En annen
 * avvisning gir også `expired`, så eleven får beskjed om å prøve igjen.
 */
async function showPicker<T>(show: () => Promise<T>): Promise<T | null | "expired"> {
  if ((navigator as Partial<Navigator>).userActivation?.isActive === false) return "expired";
  try {
    return await show();
  } catch (reason) {
    if (reason instanceof DOMException && reason.name === "AbortError") return null;
    console.warn("filvelgeren ble ikke vist:", reason);
    return "expired";
  }
}

/**
 * Lagringsdialogen med `suggestedName` foreslått. `startIn`: filen dokumentet hører til, så
 * dialogen starter i mappen den ligger i (som i appen). `id` utelates da: den husker mappen
 * eleven sist brukte og kan gå foran `startIn`, så mappen ville blitt en annen enn dokumentets.
 */
export const pickSaveFile = (suggestedName: string, startIn?: FileSystemHandle) =>
  showPicker(async () => {
    // Kalles på `window`: uten den gir Chromium «Illegal invocation».
    const options = startIn ? { types: PICKER.types, startIn } : PICKER;
    const handle = await access().showSaveFilePicker?.({ ...options, suggestedName });
    if (!handle) throw new Error("showSaveFilePicker mangler");
    return handle;
  });

/** Når filen sist ble endret, og hvor stor den er: endres den utenfra, endres dette. */
export type Stamp = { lastModified: number; size: number };
const stampOf = (file: File): Stamp => ({ lastModified: file.lastModified, size: file.size });

/**
 * Åpne-dialogen: filen som [`WebFile`], håndtaket og filens [`Stamp`]. Som i [`pickFile`] leses
 * høyst [`MAX_FILE_BYTES`] + 1 byte.
 */
export const pickOpenFile = () =>
  showPicker(async () => {
    const handles = await access().showOpenFilePicker?.(PICKER);
    if (!handles) throw new Error("showOpenFilePicker mangler");
    const [handle] = handles;
    const file = await handle.getFile();
    const buffer = await file.slice(0, MAX_FILE_BYTES + 1).arrayBuffer();
    const opened: WebFile = { name: file.name, bytes: new Uint8Array(buffer) };
    return { file: opened, handle, stamp: stampOf(file) };
  });

/**
 * Åpne-dialogen uten å lese filen: filen og håndtaket som [`Dropped`], så åpningen kan skje senere
 * (etter spørsmålet om lagring) som for et slipp. Velgeren vises først, mens klikket på Åpne har
 * brukeraktivering; lagringsdialogen i spørsmålet etterpå bruker opp en annen (E39).
 */
export const pickOpenDocument = () =>
  showPicker(async (): Promise<Dropped> => {
    const handles = await access().showOpenFilePicker?.(PICKER);
    if (!handles) throw new Error("showOpenFilePicker mangler");
    const [handle] = handles;
    return { file: await handle.getFile(), handle };
  });

/**
 * Et dokument eleven slapp på siden: filen slik den var da, og håndtaket når nettleseren gir det.
 * Innholdet leses først når dokumentet åpnes ([`readDropped`]), etter spørsmålet om lagring.
 */
export type Dropped = { file: File; handle?: FileHandle };

/** Et slipp med filer: ikke en tekst eller en fane som dras innenfor siden. */
export const carriesFiles = (transfer: DataTransfer | null) =>
  transfer?.types.includes("Files") === true;

/**
 * Det første `.skcas`-dokumentet i et slipp (som `first_document` i `src-tauri/src/launch.rs`: flere
 * filer gir den første), eller `null` når det ikke er noe. Må kalles mens slipphendelsen pågår:
 * nettleseren gir filene og håndtakene bare da. Med File System Access følger håndtaket med, så
 * Ctrl+S skriver tilbake til filen, som etter Åpne.
 */
export function droppedDocument(transfer: DataTransfer): Promise<Dropped> | null {
  const items = [...transfer.items].filter((item) => item.kind === "file");
  const item = items.find((i) => i.getAsFile()?.name.toLowerCase().endsWith(".skcas"));
  const file = item?.getAsFile();
  if (!item || !file) return null;
  const asked = fileAccess()
    ? (item as DataTransferItem & { getAsFileSystemHandle?(): Promise<unknown> })
        .getAsFileSystemHandle?.()
        .catch(() => null)
    : undefined;
  return (async () => {
    const given = await asked;
    const handle =
      given && (given as FileSystemHandle).kind === "file" ? (given as FileHandle) : undefined;
    return { file, handle };
  })();
}

/**
 * Les det slippede dokumentet nå, når det skal åpnes: fra håndtaket når det finnes, så en fil som er
 * lagret på nytt siden slippet (f.eks. av «Lagre» i spørsmålet før byttet), åpnes slik den er nå.
 * Som [`pickOpenFile`] leses høyst [`MAX_FILE_BYTES`] + 1 byte.
 */
export async function readDropped({ file, handle }: Dropped) {
  const current = handle ? await handle.getFile() : file;
  const buffer = await current.slice(0, MAX_FILE_BYTES + 1).arrayBuffer();
  const opened: WebFile = { name: file.name, bytes: new Uint8Array(buffer) };
  return { file: opened, handle, stamp: handle ? stampOf(current) : undefined };
}

/** Filens [`Stamp`] nå; `null` når den ikke kan leses (grunnen står i konsollen). */
export async function readStamp(handle: FileHandle): Promise<Stamp | null> {
  try {
    return stampOf(await handle.getFile());
  } catch (reason) {
    console.warn("fant ikke når filen sist ble endret:", reason);
    return null;
  }
}

/**
 * Er filen endret utenfra siden `stamp` (i en annen fane, et annet program)? En fil som er borte,
 * er ikke endret: lagringen lager den igjen. Kan den ikke leses av en annen grunn, regnes den som
 * endret, så eleven blir spurt før den skrives over.
 */
export async function changedSince(handle: FileHandle, stamp: Stamp): Promise<boolean> {
  try {
    const now = stampOf(await handle.getFile());
    return now.lastModified !== stamp.lastModified || now.size !== stamp.size;
  } catch (reason) {
    if (reason instanceof DOMException && reason.name === "NotFoundError") return false;
    console.warn("kunne ikke sjekke om filen er endret:", reason);
    return true;
  }
}

/** Er det en avvist tillatelse? Da har nettleseren ingen annen grunn å gi. */
const denied = (reason: unknown) =>
  reason instanceof DOMException &&
  (reason.name === "NotAllowedError" || reason.name === "SecurityError");

/**
 * Har siden lov til å skrive til `handle`? En fil fra Åpne-dialogen kan bare leses til eleven har
 * sagt ja; nettleseren spør da (det krever et klikk eller en tast like før, som Ctrl+S).
 */
export async function mayWrite(handle: FileHandle): Promise<boolean> {
  if (!handle.queryPermission) return true;
  try {
    if ((await handle.queryPermission({ mode: "readwrite" })) === "granted") return true;
    return (await handle.requestPermission?.({ mode: "readwrite" })) === "granted";
  } catch (reason) {
    if (denied(reason)) return false;
    throw reason;
  }
}

/**
 * Skriv `bytes` til `handle`. Svaret er `undefined` når filen er skrevet (først når strømmen er
 * lukket, er den byttet ut på disk), `null` når tillatelsen mangler, og ellers nettleserens grunn.
 * Feiler skrivingen, står filen som før.
 */
export async function writeFile(
  handle: FileHandle,
  bytes: Uint8Array,
): Promise<string | null | undefined> {
  const failure = (reason: unknown) =>
    denied(reason) ? null : reason instanceof Error ? reason.message : String(reason);
  let stream: FileSystemWritableFileStream;
  try {
    stream = await handle.createWritable();
  } catch (reason) {
    return failure(reason);
  }
  try {
    await stream.write(bytes as Uint8Array<ArrayBuffer>);
    await stream.close();
    return undefined;
  } catch (reason) {
    await stream.abort().catch(() => undefined);
    return failure(reason);
  }
}
