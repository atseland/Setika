// MathLive (`<math-field>`) i CAS: lasting, fonter og innstillingene som gjør feltet til vårt.
// Feltet selv er `components/MathField.tsx`; veien mellom feltets LaTeX og motorens tekst er
// `latexBridge.ts`. Korpuset `crates/setika-expr/tests/data/mathlive-corpus.json` viser hva
// tastingen gir (spiken M0, B15).
import lete from "../design/fonts/LeteSansMath.otf?url";
import type { MathfieldElement } from "mathlive";
import { track } from "../backend/transport";
import { startSpeech } from "./speech";
import textRegular from "@fontsource/stix-two-text/files/stix-two-text-latin-400-normal.woff2?url";
import textItalic from "@fontsource/stix-two-text/files/stix-two-text-latin-400-italic.woff2?url";
import textBold from "@fontsource/stix-two-text/files/stix-two-text-latin-700-normal.woff2?url";
import greekRegular from "@fontsource/stix-two-text/files/stix-two-text-greek-400-normal.woff2?url";
import greekItalic from "@fontsource/stix-two-text/files/stix-two-text-greek-400-italic.woff2?url";

/**
 * MathLives bindinger som tar taster vi bruker selv (F1, F2). Escape og `\\` (også `'` på norsk
 * tastatur, som MathLive leser som Backslash-tasten) åpner LaTeX-modus; Cmd/Ctrl/Alt+Enter og
 * Alt+Tab lager tabellrader; Ctrl+D sletter fram (macOS); Alt+D/P/V/O setter inn ∂, π, √, ∅.
 * `MathField` tar i tillegg tastene i capture-fasen, så de aldri når MathLive.
 */
const TAKEN_COMMANDS = new Set([
  "switchMode",
  "addRowAfter",
  "addRowBefore",
  "addColumnAfter",
  "addColumnBefore",
]);
const TAKEN_KEYS = /^(?:ctrl\+d|(?:shift\+)?alt\+[dpvo]|alt\+shift\+v|alt\+\[backslash\])$/i;

function ours(binding: { key: string; command: unknown }) {
  const command = Array.isArray(binding.command) ? binding.command[0] : binding.command;
  return TAKEN_COMMANDS.has(String(command)) || TAKEN_KEYS.test(binding.key.replace(/\s/g, ""));
}

/**
 * Innstillingene CAS bruker (brukerens valg e og F3/F4):
 * - ingen snarveier (`inlineShortcuts`) og ingen «smarte» parenteser: de ødela kommandonavn.
 *   Parentesen eleven åpner, lukkes i `parens.ts`.
 *   Unntaket er `*`, som skrives som gangeprikken `\cdot` (T10); motoren leser den som gange;
 * - `smartSuperscript`: et siffer i en tom eksponent hopper ut (`x^2+1`). Tastene i eksponenten
 *   gjør `cas/exponentExit.ts` selv (#60: `3^14`, `5^(11)+2`). Brøk og eksponent avsluttes ellers
 *   ikke av seg selv; høyrepil og mellomrom går ut (MathLives egen oppførsel);
 * - ingen meny, intet MathLive-tastatur (vi har `MathKeyboard`), ingen miljøknapp.
 */
export function harden(field: MathfieldElement) {
  field.inlineShortcuts = { "*": "\\cdot" };
  field.smartFence = false;
  field.smartSuperscript = true;
  field.smartMode = false;
  field.removeExtraneousParentheses = false;
  field.mathVirtualKeyboardPolicy = "manual";
  field.menuItems = [];
  field.environmentPopoverPolicy = "off";
  field.keybindings = field.keybindings.filter((binding) => !ours(binding));
}

/**
 * Valgt matematikkfont i feltet. MathLive setter matte i KaTeX-familiene; bokstaver, sifre og
 * gresk i `KaTeX_Main` og `KaTeX_Math` hentes fra Lete Sans Math eller STIX Two Text.
 * Reglene står etter MathLives egne, så de vinner for tegnene i `unicode-range`; alt annet
 * (store parenteser, rottegn, AMS-tegn) blir KaTeX.
 */
function fieldFaces(stix: boolean) {
  const LATIN = "U+0000-00FF, U+0131, U+0152-0153, U+02C6, U+02DA, U+02DC, U+2000-206F, U+2212";
  const GREEK = "U+0370-03FF";
  const face = (family: string, style: string, weight: number, url: string, range: string) =>
    `@font-face{font-family:${family};font-style:${style};font-weight:${weight};font-display:swap;src:url(${stix || style === "italic" || weight === 700 ? url : lete});unicode-range:${range}}`;
  return [
    face("KaTeX_Main", "normal", 400, textRegular, LATIN),
    face("KaTeX_Main", "italic", 400, textItalic, LATIN),
    face("KaTeX_Main", "normal", 700, textBold, LATIN),
    face("KaTeX_Main", "normal", 400, greekRegular, GREEK),
    face("KaTeX_Main", "italic", 400, greekItalic, GREEK),
    face("KaTeX_Math", "italic", 400, textItalic, LATIN),
    face("KaTeX_Math", "italic", 400, greekItalic, GREEK),
    face("KaTeX_Math", "normal", 400, greekRegular, GREEK),
  ].join("");
}

let loaded: Promise<typeof import("mathlive")> | undefined;
let ready: typeof import("mathlive") | undefined;

/**
 * MathLive når den er lastet. Et felt laget i samme løp som tasten som åpnet raden, kan få fokus før
 * neste tast kommer; etter et løfte går tasten til feltet eleven forlot (#166).
 */
export const mathliveNow = () => ready;

/**
 * Laster MathLive (egen chunk, 223 kB gzip) og slår av det MathLive selv ville hentet (fonter,
 * lyder, compute engine). Teller som arbeid for `__setikaIdle`, så testene venter på lastingen. Feiler
 * den, avvises løftet, og neste kall prøver på nytt.
 */
export function loadMathlive() {
  if (loaded) return loaded;
  const done = track();
  loaded = Promise.all([import("mathlive"), import("mathlive/fonts.css")])
    .then(([mathlive]) => {
      // Fontene kommer fra `mathlive/fonts.css` over, som Vite bunter. `null`: MathLive henter
      // ingen fonter selv (tom streng ville vært CDN-en).
      mathlive.MathfieldElement.fontsDirectory = null;
      mathlive.MathfieldElement.soundsDirectory = null;
      mathlive.MathfieldElement.keypressSound = null;
      mathlive.MathfieldElement.plonkSound = null;
      mathlive.MathfieldElement.computeEngine = null;
      // MathLive gjør e-notasjon (`1e2`) om til `1\times10^{2}` når neste tegn skrives, og `\times`
      // er vektorproduktet for motoren (#167). Uten mal: feltet viser det eleven skrev, og motoren
      // leser e-notasjonen som en tierpotens (B18).
      mathlive.MathfieldElement.scientificNotationTemplate = null;
      // Formlene leses på appens språk av Speech Rule Engine, som lastes i bakgrunnen (B13,
      // `speech.ts`). Den setter også markup (B2: ingen SSML-merker i feltets navn).
      startSpeech(mathlive.MathfieldElement);
      const style = document.createElement("style");
      style.dataset.mathlive = "";
      const updateFont = () => {
        style.textContent = fieldFaces(document.documentElement.dataset.mathFont === "stix");
      };
      updateFont();
      new MutationObserver(updateFont).observe(document.documentElement, {
        attributeFilter: ["data-math-font"],
      });
      document.head.append(style);
      ready = mathlive;
      return mathlive;
    })
    .catch((reason: unknown) => {
      loaded = undefined;
      throw reason;
    })
    .finally(done);
  return loaded;
}
