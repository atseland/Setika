// TAO-inngangen (KR15, docs/tao.md «Setika i en QTI-oppgave»). Med `?tao=1` i en ramme er Setika en
// oppgave i en prøve: PCI-en (qti/setika-pci/) eier tilstanden, ikke nettleseren. Setika ber om
// tilstanden ved oppstart, sender den etter hver endring, og sender PDF-en eleven eksporterer som
// besvarelse. Uten parameteren (eller uten forelder) gjør ingenting her noe, og webappen er uendret.
//
// Bare sider verten har godkjent, får snakke med Setika: `tao.json` ved siden av appen lister
// opprinnelsene til prøveplattformene (`{"opprinnelser": ["https://…"]}`, docs/drift.md). Uten fila,
// eller med tom liste, starter Setika ikke i en prøve.
//
// Meldingene (samme liste står i qti/setika-pci/setika/runtime/setika.js):
//   Setika -> PCI  {setika:"klar"}                         uten innhold, til alle: forelderens opprinnelse er ukjent ennå
//   PCI -> Setika  {setika:"start", tilstand}              fra en godkjent opprinnelse; `null` første gang
//   Setika -> PCI  {setika:"tilstand", tilstand, nr}       etter hver endring
//   PCI -> Setika  {setika:"lagret", nr}                   plattformen har hentet tilstand `nr` (`getState`);
//                                                          nummereringen begynner på 1 etter hvert «klar»
//   Setika -> PCI  {setika:"svar", svar:{data,mime,name}}  PDF-en (base64)
//   Setika -> PCI  {setika:"utdatert"}                     dokumentet er endret etter PDF-en, så den gjelder ikke lenger
// Bare meldinger fra `window.parent` leses, og alt med innhold sendes bare til opprinnelsen fra `start`.
import { createSignal } from "solid-js";
import { t } from "../i18n";
import { inform, warnUser } from "../state/toast";
import type { Snapshot, WebFile } from "./protocol";

/** Setika er en oppgave i TAO (eller en annen EPS med PCI-en). */
export const inTao =
  new URLSearchParams(location.search).get("tao") === "1" && window.parent !== window;

/** Så lenge Setika venter på tilstanden før den starter tom og sier fra. */
const START_WAIT_MS = 10_000;

/** Prøven får ikke vise Setika (ingen godkjent opprinnelse); teksten er grunnen. Ingenting sendes. */
export const [taoRefused, setTaoRefused] = createSignal<string>();

let parentOrigin: string | null = null;
/** SHA-256 av dokumentet PDF-en ble laget fra; et annet dokument gjør PDF-en utdatert. Ligger i tilstanden. */
let delivered: string | null = null;
/** Siste kopi fra motoren og tilstanden den ble tatt i. */
let latest: { copy: Snapshot; state: string } | null = null;
/** Motorens tilstand (`state()`) etter siste kall, og den i siste tilstand sendt til PCI-en (eller ved start). */
let engineState: string | undefined;
let postedState: string | undefined;
/** Nummeret på siste melding med tilstand som er sendt, og det siste PCI-en har kvittert for («lagret»). */
let sent = 0;
let acked = 0;
/** Meldingene til PCI-en går i rekkefølge, også når en hash må regnes ut først. */
let queue: Promise<void> = Promise.resolve();

type State = {
  versjon: 1;
  document: string;
  settings: string;
  extras: string;
  title: string;
  active: number;
  levert: string | null;
};

function toBase64(bytes: Uint8Array): string {
  let binary = "";
  for (let i = 0; i < bytes.length; i += 0x8000)
    binary += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  return btoa(binary);
}

const fromBase64 = (text: string) => Uint8Array.from(atob(text), (c) => c.charCodeAt(0));

async function digest(bytes: Uint8Array): Promise<string> {
  const hash = new Uint8Array(await crypto.subtle.digest("SHA-256", new Uint8Array(bytes)));
  return Array.from(hash, (b) => b.toString(16).padStart(2, "0")).join("");
}

function decode(text: string): Snapshot | null {
  try {
    const state = JSON.parse(text) as Omit<State, "versjon"> & { versjon: unknown };
    if (state.versjon !== 1) return null;
    const document = fromBase64(state.document);
    delivered = typeof state.levert === "string" ? state.levert : null;
    return { ...state, document, dirty: false };
  } catch (reason) {
    console.warn("tilstanden fra prøven kunne ikke leses:", reason);
    return null;
  }
}

function send(message: object) {
  if (parentOrigin) window.parent.postMessage(message, parentOrigin);
}

/** Opprinnelsene verten har godkjent (`tao.json`), eller `null` når fila mangler eller er feil. */
async function allowedOrigins(): Promise<string[] | null> {
  try {
    const response = await fetch(new URL("tao.json", location.href), { cache: "no-store" });
    if (!response.ok) return null;
    const config = (await response.json()) as { opprinnelser?: unknown };
    const list = config.opprinnelser;
    if (!Array.isArray(list)) return null;
    return list.filter((o): o is string => typeof o === "string" && o !== "");
  } catch (reason) {
    console.warn("tao.json kunne ikke leses:", reason);
    return null;
  }
}

/**
 * Tilstanden PCI-en hadde lagret (`null` første gang). Svarer ikke PCI-en, starter Setika tomt og
 * sender aldri noe, og eleven får vite at arbeidet ikke lagres i prøven. Har verten ikke godkjent
 * noen prøveplattform, eller mangler Web Crypto, nekter Setika (`taoRefused`).
 */
export async function taoStart(): Promise<Snapshot | null> {
  const origins = await allowedOrigins();
  if (!origins?.length) {
    setTaoRefused(t("tao.notAllowed"));
    return null;
  }
  // Web Crypto (til `levert`) finnes bare i en sikker kontekst.
  if (!window.isSecureContext) {
    setTaoRefused(t("tao.insecure"));
    return null;
  }
  return new Promise((resolve) => {
    const listen = (event: MessageEvent) => {
      const message = event.data as { setika?: unknown; tilstand?: unknown } | null;
      if (event.source !== window.parent || message?.setika !== "start") return;
      if (!origins.includes(event.origin)) return;
      parentOrigin = event.origin;
      window.removeEventListener("message", listen);
      window.addEventListener("message", saved);
      clearTimeout(timer);
      resolve(typeof message.tilstand === "string" ? decode(message.tilstand) : null);
    };
    // Kommer svaret for sent, er motoren alt startet tom: da låses ingenting, og ingenting sendes,
    // så den tomme motoren aldri skriver over tilstanden prøven har.
    const timer = setTimeout(() => {
      window.removeEventListener("message", listen);
      warnUser(() => t("tao.noContact"));
      resolve(null);
    }, START_WAIT_MS);
    window.addEventListener("message", listen);
    window.parent.postMessage({ setika: "klar" }, "*");
  });
}

/** «lagret» fra PCI-en: plattformen har hentet tilstand `nr` (og alle før). */
function saved(event: MessageEvent) {
  const message = event.data as { setika?: unknown; nr?: unknown } | null;
  if (event.source !== window.parent || event.origin !== parentOrigin) return;
  if (message?.setika !== "lagret" || typeof message.nr !== "number") return;
  if (message.nr <= sent) acked = Math.max(acked, message.nr);
}

/** Motorens tilstand da den startet: det prøven alt har (eller ingenting), så ingenting er ulagret. */
export function taoBaseline(state: string) {
  engineState = postedState = state;
}

/** Motorens tilstand etter et kall (`state()`); endret, er den ikke hos prøven før den er sendt og kvittert. */
export function taoEngineState(state: string) {
  engineState = state;
}

/**
 * Noe eleven har gjort, er ikke hentet av prøven ennå: endret siden siste tilstand som ble sendt
 * (også når kontakten mangler), eller sendt uten «lagret» ennå, også besvarelsen. Leses ved
 * lukking (`document/files.ts`).
 */
export const taoUnsaved = () => engineState !== postedState || acked < sent;

/** Tilstanden til PCI-en, med PDF-ens dokument (`levert`). Kalles bare i køen. */
function post(copy: Snapshot, state: string) {
  const tilstand: State = {
    versjon: 1,
    document: toBase64(copy.document),
    settings: copy.settings,
    extras: copy.extras,
    title: copy.title,
    active: copy.active,
    levert: delivered,
  };
  sent++;
  postedState = state;
  send({ setika: "tilstand", tilstand: JSON.stringify(tilstand), nr: sent });
}

/**
 * Motorens kopi etter en endring (`state` er motorens tilstand den ble tatt i): til PCI-en, og
 * PDF-en er utdatert om dokumentet er endret.
 */
export function taoSnapshot(copy: Snapshot, state: string) {
  latest = { copy, state };
  queue = queue.then(async () => {
    if (!parentOrigin) return;
    if (delivered && delivered !== (await digest(copy.document))) {
      delivered = null;
      send({ setika: "utdatert" });
      warnUser(() => t("tao.outdated"));
    }
    post(copy, state);
  });
}

/**
 * PDF-en fra eksporten er besvarelsen: den går til PCI-en i stedet for å lastes ned. Motoren sender
 * kopien av dokumentet før svaret på eksporten (`engine.worker.ts`), så `latest` er det PDF-en ble
 * laget fra. Tilstanden sendes på nytt med `levert`, så koblingen overlever en omlasting.
 * Lot kopien seg ikke ta (`copied` usann), leveres ingenting: en eldre kopi hører ikke til PDF-en.
 * `false` når Setika ikke har kontakt med prøven; da lastes PDF-en ned som ellers.
 */
export function taoAnswer(file: WebFile, copied: boolean): boolean {
  if (!parentOrigin) return false;
  // Uten kopi vet ikke Setika hvilket dokument PDF-en hører til, og kan ikke merke den utdatert.
  const from = latest;
  if (!copied || !from) {
    warnUser(() => t("tao.notDelivered"));
    return true;
  }
  queue = queue.then(async () => {
    delivered = await digest(from.copy.document);
    send({
      setika: "svar",
      svar: { data: toBase64(file.bytes), mime: "application/pdf", name: file.name },
    });
    post(from.copy, from.state);
    inform(() => t("tao.delivered"));
  });
  return true;
}
