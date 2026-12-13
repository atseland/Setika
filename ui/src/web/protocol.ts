// Meldingene mellom siden og motorens worker i webappen (W1, docs/webapp.md).

/** En fil brukeren valgte, eller en motoren lagret og siden laster ned. */
export type WebFile = { name: string; bytes: Uint8Array };

/** Kopien motoren bygges opp igjen fra etter en panic (`snapshot` i `crates/skolecas-web`). */
export type Snapshot = { document: Uint8Array; settings: string; dirty: boolean };

export type ToWorker =
  | {
      type: "start";
      /** Mappen med `skolecas_web.js` og `skolecas_web_bg.wasm` (fra `pnpm build:web`). */
      engineUrl: string;
      /** Plass 0: jobben siden har avbrutt. Bare når siden er cross-origin-isolert. */
      cancel: SharedArrayBuffer | null;
      restore: Snapshot | null;
    }
  | {
      type: "call";
      id: number;
      command: string;
      args: string;
      /** En filkommando (`FILE_COMMANDS`): kjøres med `call_file`. */
      fileCommand: boolean;
      /** Filen brukeren valgte, til en kommando i `FILE_READS`. */
      file?: WebFile;
    };

export type FromWorker =
  | { type: "ready" }
  | { type: "reply"; id: number; reply: string; files: WebFile[] }
  | { type: "snapshot"; snapshot: Snapshot }
  /** Motoren stoppet (panic i WebAssembly, eller den lot seg ikke laste). */
  | { type: "crashed"; reason: string };
