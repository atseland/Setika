// Opplesning av formler i CAS-feltet på appens språk (B13, WCAG 3.1.2). MathLive har bare engelske
// taleregler; med `textToSpeechRules = "sre"` spør den Speech Rule Engine (`window.SRE`, npm
// `speech-rule-engine` 4.1.6, Apache-2.0) synkront om teksten til feltets verdi (`fieldValue.ts`) og `aria-live`.
//
// - SRE lastes i bakgrunnen etter MathLive (eget skript, 91 kB gzip) med reglene for `base`, `en` og
//   appens språk fra eget bygg (`?raw`-chunker). SRE henter dem ellers fra cdn.jsdelivr.net (KR3);
//   `SREfeature.custom` stopper det.
// - Til SRE har lastet språket, svarer fasaden på `window.SRE` med tom tekst, så feltet heter bare
//   Setikas navn («Rad 1»): aldri engelsk og aldri tomt. Det gjelder også mens et nytt språk lastes.
// - `textToSpeechMarkup = ""` (ikke `"ssml_step"`, B2): SRE gir ren tekst med `markup: "none"`, og
//   en markup fra MathLive ville gitt tom tekst. Feiler SRE, går feltet tilbake til MathLives egne
//   regler med `"ssml_step"`, som før.
// - Teksten følger appens språk, og det er også `lang` på `<html>` (`App.tsx`), som feltet arver.
import type { MathfieldElement } from "mathlive";
import { createEffect, createRoot } from "solid-js";
import sreUrl from "speech-rule-engine/lib/sre.js?url";
import { track } from "../backend/transport";
import { language, LANGUAGES, t, type Language } from "../i18n";
import { helpApi } from "../backend/helpApi";
import { objects } from "../state";
import { fillLive, localizeLive } from "./liveSpeech";
import { speechDocument, SRE_OPTIONS } from "./speechMathml";
import { liveText, readLatex, refreshFieldValue } from "./fieldValue";
import { isMathField, livePlace, type CasMathField } from "./field";

interface Sre {
  setupEngine(options: Record<string, unknown>): Promise<unknown>;
  engineReady(): Promise<unknown>;
  toSpeech(mathml: string): string;
}

const MAPS: Partial<Record<string, () => Promise<{ default: string }>>> = {
  base: () => import("speech-rule-engine/lib/mathmaps/base.json?raw"),
  en: () => import("speech-rule-engine/lib/mathmaps/en.json?raw"),
  nb: () => import("speech-rule-engine/lib/mathmaps/nb.json?raw"),
  nn: () => import("speech-rule-engine/lib/mathmaps/nn.json?raw"),
};
const OPTIONS = SRE_OPTIONS;

async function rules(locale: string) {
  const load = MAPS[locale.replace(/\.json$/, "")];
  if (!load) throw new Error(`SRE: no rules for ${locale}`);
  return (await load()).default;
}

/** `window.SREfeature`: SREs oppsett, lest når skriptet starter og ved hvert `setupEngine`. */
const feature = { ...OPTIONS, locale: "nb" as string, custom: rules };
let real: Sre | undefined;
/** Kommandonavnene på alle språkene (hjelpekatalogen), så «Løs(…)» leses som ett ord. */
let names: ReadonlySet<string> = new Set();
/** Språket SRE er klar til å lese på; ellers gir fasaden tom tekst. */
let ready: Language | undefined;

const facade = {
  // MathLive kaller denne med sine opsjoner; språket styres her (`use`).
  setupEngine() {},
  toSpeech(mathml: string) {
    if (!real || ready !== language()) return "";
    try {
      const functions = new Set(
        objects().flatMap((o) => (o.kind === "function" && o.name ? [o.name] : [])),
      );
      const groupExponents = ready !== "en";
      const placeholder = t("a11y.field.empty");
      const source = speechDocument(mathml, {
        commands: names,
        functions,
        groupExponents,
        placeholder,
      });
      // SRE leser ugyldig MathML som nettleserens feilside for XML (#117). All tale fra feltet går
      // gjennom her, og det er samme dokument som sjekkes og leses, så feilsiden aldri når ut (#156).
      if (!wellFormed(source)) {
        console.warn("SRE.toSpeech: ikke MathML", mathml);
        return "";
      }
      return real.toSpeech(source);
    } catch (error) {
      console.warn("SRE.toSpeech", error);
      return "";
    }
  },
};

/** MathML som SRE kan lese: XML-parseren gir et feildokument i stedet for å kaste. */
function wellFormed(xml: string): boolean {
  const parsed = new DOMParser().parseFromString(xml, "application/xml");
  return parsed.getElementsByTagName("parsererror").length === 0;
}

async function use(lang: Language) {
  if (!real) return;
  ready = undefined;
  // SRE legger `SREfeature` over opsjonene ved hvert oppsett, så språket må byttes der også.
  feature.locale = lang;
  await real.setupEngine({ ...OPTIONS, locale: lang });
  await real.engineReady();
  if (language() !== lang) return;
  ready = lang;
  // Feltet med fokus fikk tom tekst mens språket lastet; nå kan verdien leses (R2).
  refreshFieldValue();
}

let started = false;

/** Slår på SRE i `MathfieldElement` og laster den i bakgrunnen (én gang). */
export function startSpeech(mfe: typeof MathfieldElement) {
  if (started) return;
  started = true;
  Object.defineProperty(window, "SRE", {
    configurable: true,
    get: () => facade,
    // SRE-skriptet setter `window.SRE`; vi beholder fasaden og tar vare på motoren.
    set: (value: Sre) => {
      real = value;
    },
  });
  feature.locale = language();
  Object.assign(window, { SREfeature: feature });
  mfe.textToSpeechRules = "sre";
  mfe.textToSpeechMarkup = "";
  document.addEventListener("announce", localizeAnnouncement);

  // `done` tåler å bli kalt igjen (et språkbytte som feiler etter start).
  const done = track();
  const fail = (error: unknown) => {
    console.warn("SRE kunne ikke lastes; MathLives engelske opplesning brukes", error);
    mfe.textToSpeechRules = "mathlive";
    mfe.textToSpeechMarkup = "ssml_step";
    document.removeEventListener("announce", localizeAnnouncement);
    done();
  };
  const script = document.createElement("script");
  script.src = sreUrl;
  script.async = true;
  script.dataset.sre = "";
  script.onerror = fail;
  script.onload = () => {
    // Skriptet kjørte uten å sette `window.SRE`.
    if (!real) return fail(script.src);
    // Navnene først, så et kommandonavn aldri leses bokstav for bokstav når SRE er klar. Uten dem
    // virker resten.
    Promise.all(LANGUAGES.map(({ id }) => helpApi.list("", null, id)))
      .then((lists) => {
        names = new Set(lists.flat().map((item) => item.name));
      })
      .catch((error: unknown) => console.warn("Kommandonavnene til opplesningen mangler", error))
      .then(() => use(language()))
      .then(done, fail);
    createRoot(() =>
      createEffect(
        language,
        (lang) => {
          use(lang).catch(fail);
        },
        { defer: true },
      ),
    );
  };
  // Et sekund etter oppstarten og når nettleseren er ledig, så første skjerm og første rad
  // ikke venter (KR13): `e2e:ytelse` viste at kommandonavnene ellers ble hentet før første
  // skjerm. Safari (WKWebView) har ikke `requestIdleCallback`.
  const append = () => document.head.append(script);
  setTimeout(() => {
    if ("requestIdleCallback" in window) requestIdleCallback(append, { timeout: 3000 });
    else append();
  }, 1000);
}

/**
 * MathLive skriver `aria-live`-teksten rett etter `announce`-hendelsen, i samme kall. Mikrooppgaven
 * kjører etter det, og bytter ordene rundt formelen, også på engelsk, der MathLive sier «parent» (#36).
 * Skrev MathLive ingenting (talen er tom), gjelder teksten som står, ikke lenger (#156): da leses leddet av
 * oss, eller teksten tømmes.
 */
function localizeAnnouncement(event: Event) {
  const host = event.target;
  if (!isMathField(host)) return;
  const live = liveText(host);
  if (!live) return;
  const { detail } = event as CustomEvent<Announced | null>;
  const before = live.textContent;
  queueMicrotask(() => {
    // Lyden («plonk») og linja (`fieldValue.ts`) skriver aldri noe her.
    if (detail?.command === "plonk" || detail?.command === "line") return;
    const written = live.textContent === before ? "" : live.textContent;
    const text = fillLive(written, announcedLatex(host, detail), readLatex);
    // Som MathLive: mellomrommet til slutt veksler, så samme tekst to ganger leses to ganger.
    const end = text === written ? "" : before.includes("\u00a0") ? " \u202f " : " \u00a0 ";
    live.textContent =
      text && localizeLive(text, t, livePlace(host, detail?.previousPosition)) + end;
  });
}

/** Det MathLive sender med `announce`. */
interface Announced {
  command?: string;
  previousPosition?: number;
  atoms?: readonly { command?: string; verbatimLatex?: string }[];
}

/** LaTeX-en kunngjøringen gjelder: det slettede, utvalget eller leddet foran markøren. */
function announcedLatex(host: CasMathField, detail: Announced | null): string {
  if (detail?.command === "delete")
    return (detail.atoms ?? []).map((atom) => atom.verbatimLatex ?? atom.command ?? "").join("");
  if (!host.selectionIsCollapsed) return host.getValue(host.selection, "latex");
  return host.getElementInfo(host.position)?.latex ?? "";
}
