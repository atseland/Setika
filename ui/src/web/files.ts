// Filer i webappen: filvelgeren og nedlastinger. Motoren leser og skriver bare det den får med
// kallet (`crates/skolecas-doc/src/web_files.rs`).
import type { Command } from "../generated/contract";
import type { WebFile } from "./protocol";

/**
 * Filtypene velgeren viser for hver kommando i `FILE_READS`, som i appens dialoger
 * (`src-tauri/src/policy.rs`). `unit/web-files.test.mjs` sjekker at alle er med.
 */
export const ACCEPT: Partial<Record<Command, string>> = {
  open: ".skcas",
  customtool_import: ".skverktøy",
  sheet_import_csv: ".csv,.tsv,.txt",
  python_open_file: ".py,.csv,.txt,.tsv,.json,.dat",
};

/** La brukeren velge en fil. `null` når velgeren lukkes uten valg. */
export function pickFile(accept: string): Promise<WebFile | null> {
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
