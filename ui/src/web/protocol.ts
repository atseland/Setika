// Meldingene mellom siden og motorens worker i webappen (W1, docs/webapp.md).

/** Feilkoden når motoren aldri ble lastet (nettverket, filene mangler). Bare webappen har den. */
export const ENGINE_UNAVAILABLE = "engineUnavailable";
/** Feilkoden når en ny motor etter et stopp ikke lot seg laste, mens kopien av dokumentet finnes. */
export const ENGINE_NOT_RESTARTED = "engineNotRestarted";

/** En fil brukeren valgte, eller en motoren lagret og siden laster ned. */
export type WebFile = { name: string; bytes: Uint8Array };

/**
 * Kopien motoren bygges opp igjen fra etter en panic (`snapshot` i `crates/setika-web`): `active`
 * er plassen til oppgaven som var valgt.
 */
export type Snapshot = {
  document: Uint8Array;
  settings: string;
  /** Appens verktøybibliotek (`Host::app_data_copy`) som JSON. */
  extras: string;
  /** Dokumentets tittel, til listen over kopier. Tom når det ikke har noen. */
  title: string;
  dirty: boolean;
  active: number;
  /** Fra en eksamensprofil (KR11): profilen og kandidatnummeret i besvarelsen da kopien ble tatt. */
  exam?: { profile: string; candidate: string };
};

export type ToWorker =
  | {
      type: "start";
      /** Mappen med `setika_web.js` og `setika_web_bg.wasm` (fra `pnpm build:web`). */
      engineUrl: string;
      /** Plass 0: jobben siden har avbrutt. Bare når siden er cross-origin-isolert. */
      cancel: SharedArrayBuffer | null;
      /** Id-en den nye motorens første oppgave tidligst får (`continue_task_ids`), med eller uten kopi. */
      nextTask: number;
      /** Eksamensprofilen fra adressen (`web/profile.ts`); settes før kopien bygges opp. */
      profile: string | null;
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
      /** Navnet på filen brukeren valgte å lagre til; siden skriver selv til den (File System Access). */
      saveName?: string;
    };

export type FromWorker =
  | { type: "ready"; state: string }
  /** `dirty`: er noe ulagret etter kallet? `nextTask`: id-en neste oppgave får (`task_mark`). */
  | {
      type: "reply";
      id: number;
      reply: string;
      files: WebFile[];
      dirty: boolean;
      nextTask: number;
      /** Er dokumentet slik det var da eleven sist lastet ned en kopi (`web_download`)? */
      downloaded: boolean;
      /** Motorens tilstand etter kallet (`state()`); i en prøve følges den til prøven har hentet den. */
      state: string;
      /** Eksport av PDF: kopien av dokumentet lot seg ikke ta, så PDF-en kan ikke leveres i en prøve. */
      copyFailed?: true;
    }
  /** `state`: motorens tilstand da kopien ble tatt. */
  | { type: "snapshot"; snapshot: Snapshot; state: string }
  /** Kopien kunne ikke tas (f.eks. dokumentet over filgrensen); `error` er motorens feil som JSON. */
  | { type: "copyFailed"; error: string }
  /** Den nye motoren kunne ikke bygge dokumentet fra kopien; `error` er motorens feil som JSON. */
  | { type: "restoreFailed"; error: string }
  /** Motoren avviste eksamensprofilen; `error` er motorens feil som JSON. */
  | { type: "profileFailed"; error: string }
  /** Motoren stoppet (panic i WebAssembly, eller den lot seg ikke laste). */
  | { type: "crashed"; reason: string };
