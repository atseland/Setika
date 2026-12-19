// TAO-inngangen (KR15, docs/tao.md «Setika i en QTI-oppgave»). Med `?tao=1` i en ramme er Setika en
// oppgave i en prøve: PCI-en (qti/setika-pci/) eier tilstanden, ikke nettleseren. Setika ber om
// tilstanden ved oppstart, sender den etter hver endring, og sender PDF-en eleven eksporterer som
// besvarelse. Uten parameteren (eller uten forelder) gjør ingenting her noe, og webappen er uendret.
//
// Meldingene (samme liste står i qti/setika-pci/setika/runtime/setika.js):
//   Setika -> PCI  {setika:"klar"}                         uten innhold, til alle: forelderens opprinnelse er ukjent ennå
//   PCI -> Setika  {setika:"start", tilstand}              låser opprinnelsen; tilstanden er `null` første gang
//   Setika -> PCI  {setika:"tilstand", tilstand}           etter hver endring
//   Setika -> PCI  {setika:"svar", svar:{data,mime,name}}  PDF-en (base64)
//   Setika -> PCI  {setika:"utdatert"}                     dokumentet er endret etter PDF-en, så den gjelder ikke lenger
// Bare meldinger fra `window.parent` leses, og alt med innhold sendes bare til opprinnelsen fra `start`.
import { t } from "../i18n";
import { inform, warnUser } from "../state/toast";
import type { Snapshot, WebFile } from "./protocol";

/** Setika er en oppgave i TAO (eller en annen EPS med PCI-en). */
export const inTao =
  new URLSearchParams(location.search).get("tao") === "1" && window.parent !== window;

/** Så lenge Setika venter på tilstanden før den starter tom og sier fra. */
const START_WAIT_MS = 10_000;

let parentOrigin: string | null = null;
/** Dokumentet da PDF-en ble sendt; en kopi med et annet dokument gjør PDF-en utdatert. */
let delivered: Uint8Array | null = null;
let latestDocument: Uint8Array | null = null;

type State = {
  versjon: 1;
  document: string;
  settings: string;
  extras: string;
  title: string;
  active: number;
};

function toBase64(bytes: Uint8Array): string {
  let binary = "";
  for (let i = 0; i < bytes.length; i += 0x8000)
    binary += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  return btoa(binary);
}

const fromBase64 = (text: string) => Uint8Array.from(atob(text), (c) => c.charCodeAt(0));

function decode(text: string): Snapshot | null {
  try {
    const state = JSON.parse(text) as Omit<State, "versjon"> & { versjon: unknown };
    if (state.versjon !== 1) return null;
    const document = fromBase64(state.document);
    latestDocument = document;
    return { ...state, document, dirty: false };
  } catch (reason) {
    console.warn("tilstanden fra prøven kunne ikke leses:", reason);
    return null;
  }
}

function send(message: object) {
  if (parentOrigin) window.parent.postMessage(message, parentOrigin);
}

/**
 * Tilstanden PCI-en hadde lagret (`null` første gang). Svarer ikke PCI-en, starter Setika tomt, og
 * eleven får vite at arbeidet ikke lagres i prøven.
 */
export function taoStart(): Promise<Snapshot | null> {
  return new Promise((resolve) => {
    const timer = setTimeout(() => {
      warnUser(() => t("tao.noContact"));
      resolve(null);
    }, START_WAIT_MS);
    const listen = (event: MessageEvent) => {
      const message = event.data as { setika?: unknown; tilstand?: unknown } | null;
      if (event.source !== window.parent || message?.setika !== "start" || parentOrigin) return;
      parentOrigin = event.origin;
      window.removeEventListener("message", listen);
      clearTimeout(timer);
      resolve(typeof message.tilstand === "string" ? decode(message.tilstand) : null);
    };
    window.addEventListener("message", listen);
    window.parent.postMessage({ setika: "klar" }, "*");
  });
}

const sameBytes = (a: Uint8Array, b: Uint8Array) =>
  a.length === b.length && a.every((byte, i) => byte === b[i]);

/** Motorens kopi etter en endring: til PCI-en, og PDF-en er utdatert om dokumentet er endret. */
export function taoSnapshot(copy: Snapshot) {
  latestDocument = copy.document;
  const state: State = {
    versjon: 1,
    document: toBase64(copy.document),
    settings: copy.settings,
    extras: copy.extras,
    title: copy.title,
    active: copy.active,
  };
  send({ setika: "tilstand", tilstand: JSON.stringify(state) });
  if (delivered && !sameBytes(delivered, copy.document)) {
    delivered = null;
    send({ setika: "utdatert" });
    warnUser(() => t("tao.outdated"));
  }
}

/** PDF-en fra eksporten er besvarelsen: den går til PCI-en i stedet for å lastes ned. */
export function taoAnswer(file: WebFile): boolean {
  if (!parentOrigin) return false;
  send({
    setika: "svar",
    svar: { data: toBase64(file.bytes), mime: "application/pdf", name: file.name },
  });
  delivered = latestDocument;
  inform(() => t("tao.delivered"));
  return true;
}
