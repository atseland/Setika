// SPIKE (MathLive i CAS-komponisten). Midlertidig: slås på med `?mathlive` i adressen og er av
// ellers, så alle andre tester går mot dagens <input>. Korpuset: mathlive-corpus.json (bygges av
// e2e/mathlive-spike.test.mjs); sjekken i den ekte appen: e2e-app/mathlive-spike.test.mjs.
import type { MathfieldElement } from "mathlive";

/** Er spiken slått på? Leses én gang; ikke fra localStorage (smoke-testen krever tomt lager). */
export const MATHLIVE_SPIKE: boolean = new URLSearchParams(location.search).has("mathlive");

/**
 * Innstillingene spiken bruker: snarveier og «smarte» parenteser av. `smartSuperscript` står på: et
 * siffer i en tom eksponent hopper ut (`x^2+1`); uten det havner alt etter `^` i eksponenten til
 * mellomrom eller pil. Mellomrom er MathLives eget: det skrives ikke, men flytter markøren ut av
 * brøk og eksponent. (Prøvd: mellomrom som `\;` bevarer `a x`, men da havner alt etter `/` i
 * nevneren; se `latexSpaceKept` i korpuset.)
 */
export function harden(field: MathfieldElement) {
  field.inlineShortcuts = {};
  field.smartFence = false;
  field.smartSuperscript = true;
  field.smartMode = false;
  field.removeExtraneousParentheses = false;
  field.mathVirtualKeyboardPolicy = "manual";
  field.menuItems = [];
  field.environmentPopoverPolicy = "off";
}

let loaded: Promise<typeof import("mathlive")> | undefined;

/** Laster MathLive (egen chunk) og slår av fonter og lyder MathLive selv ville hentet. */
export function loadMathlive() {
  loaded ??= Promise.all([import("mathlive"), import("mathlive/fonts.css")]).then(([mathlive]) => {
    // Fontene kommer fra `mathlive/fonts.css` over, som Vite bunter. `null`: MathLive henter
    // ingen fonter selv (tom streng ville vært CDN-en).
    mathlive.MathfieldElement.fontsDirectory = null;
    mathlive.MathfieldElement.soundsDirectory = null;
    mathlive.MathfieldElement.keypressSound = null;
    mathlive.MathfieldElement.plonkSound = null;
    mathlive.MathfieldElement.computeEngine = null;
    // Knappene for MathLives meny og tastatur inne i feltet (`menuItems = []` skjuler dem ikke).
    const style = document.createElement("style");
    style.textContent =
      "math-field::part(menu-toggle),math-field::part(virtual-keyboard-toggle){display:none}";
    document.head.append(style);
    return mathlive;
  });
  return loaded;
}

/**
 * Midlertidig bro til motoren: MathLives egen ascii-math-eksport. Kastes når Rust leser LaTeX.
 * Korpuset bygger ikke på denne.
 */
export const bridgeText = (field: MathfieldElement) => field.getValue("ascii-math");

/**
 * Skjermtastaturets tekst (dagens syntaks) til noe feltet forstår. Spiken dekker bare noen taster;
 * `KeyDef.text` må få en LaTeX- eller kommandoform før dette bygges.
 */
const KEYS: Record<string, string> = {
  "sqrt()": "\\sqrt{#0}",
  "^2": "^2",
  "^": "^{#0}",
  "||": "\\left|#0\\right|",
  "/": "\\frac{#@}{#0}",
  "*": "\\cdot",
  π: "\\pi",
};

// Korpustesten (e2e/mathlive-spike.test.mjs) lager egne felt med og uten innstillingene over.
// Testen i den ekte appen leser også hva CSP-en har stoppet (et stoppet forsøk teller som nett).
if (MATHLIVE_SPIKE) {
  const blocked: string[] = [];
  document.addEventListener("securitypolicyviolation", (e) => blocked.push(e.blockedURI));
  Object.assign(window, { __mathliveSpike: { harden, load: loadMathlive, blocked } });
}

export function insertKey(field: MathfieldElement, text: string) {
  field.insert(KEYS[text] ?? text, { format: "latex", selectionMode: "placeholder" });
}
