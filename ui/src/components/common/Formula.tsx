import katex from "katex";
import { createEffect, createMemo } from "solid-js";
import { useSpeech } from "../../shared/a11y";
import { t, type Key } from "../../i18n";
import { breakLatex } from "../../cas/mathBreak";
import { appSettings } from "../../state/prefs";

/** `\vec` bruker et kombinerende tegn som nettleserne setter feil over en bokstav. */
const MACROS = { "\\vec": "\\overrightarrow{#1}" };

/** Tegnene et fortegn kan stå rett etter: sammenligninger, piler, «eller/og», åpne parenteser og
    skilletegn. Etter alt annet (`)`, `!`, `⌋` …) er minus et regnetegn. */
const BEFORE_SIGN = new Set([
  "=",
  "≈",
  "≠",
  "<",
  ">",
  "≤",
  "≥",
  "→",
  "⇒",
  "⇔",
  "∨",
  "∧",
  "(",
  "[",
  "{",
  ",",
  ";",
  ":",
]);

/** KaTeX legger fortegnet i `x ≈ -1.4` flatt etter `≈`, og nettleseren setter det da som
    regnetegn med luft på begge sider. Står minus eller pluss rett etter et av tegnene over, er
    det et fortegn og merkes som prefiks. */
const prefixSigns = (mathml: string) =>
  mathml.replace(/(<mo(?: [^>]*)?>([^<]*)<\/mo>)<mo>([−+])<\/mo>/g, (all, prev, op, sign) =>
    BEFORE_SIGN.has(op) ? `${prev}<mo form="prefix">${sign}</mo>` : all,
  );

/** Plassholderen for flate nummer `i` i LaTeX-en (klikk på svar, D342). */
export const hole = (i: number) => `\\text{@@part${i}@@}`;
const HOLE = /<mtext>@@part(\d+)@@<\/mtext>/g;
const HOLE_LATEX = /\\text\{@@part(\d+)@@\}/g;

const escapeHtml = (text: string) =>
  text.replace(
    /[&<>"]/g,
    (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c] ?? c,
  );

/** MathML-en inne i `<semantics>` for `latex`, uten `<math>` rundt. */
function innerMathml(latex: string) {
  const html = katex.renderToString(latex, {
    throwOnError: false,
    output: "mathml",
    macros: { ...MACROS },
  });
  const start = html.indexOf("<semantics>");
  const end = html.indexOf("<annotation");
  const inner = start < 0 || end < 0 ? html : html.slice(start + "<semantics>".length, end);
  // Uten en ekstra `<mrow>` rundt, og et fortegn først er et prefiks: ellers løfter WebKit minus.
  const bare = /^<mrow>([\s\S]*)<\/mrow>$/.exec(inner)?.[1] ?? inner;
  return bare.replace(/^<mo>([−+])<\/mo>/, '<mo form="prefix">$1</mo>');
}

/**
 * Sett flatene inn der plassholderne står: hver blir et eget `<mrow>` med `data-part`, som
 * klikk og tastatur finner (D342). Annotasjonen får tilbake den ekte LaTeX-en.
 */
function fillHoles(mathml: string, holes: readonly string[]) {
  return mathml
    .replace(
      HOLE,
      (_, i: string) =>
        `<mrow class="svar-flate" data-part="${i}">${prefixSigns(innerMathml(holes[Number(i)] ?? ""))}</mrow>`,
    )
    .replace(
      /(<annotation[^>]*>)([^<]*)(<\/annotation>)/,
      (_, open, body: string, close) =>
        `${open}${body.replace(HOLE_LATEX, (_m, i: string) => escapeHtml(holes[Number(i)] ?? ""))}${close}`,
    );
}

export default function Formula(props: {
  latex: string;
  /** Uttrykket som tekst; da får formelen en opplest etikett laget i Rust. */
  text?: string;
  /** Ordet foran formelen, f.eks. «er lik». */
  lead?: Key;
  /** Formelen vises som avrundet svar (≈): opplesningen sier «omtrent» selv, uten `lead`. */
  approximate?: boolean;
  /** Lange formler får linjebrudd ved relasjoner og regnetegn (CAS-radene). */
  wrap?: boolean;
  /** LaTeX-en til flatene `hole(i)` i `latex` står for (klikk på svar, D342). */
  holes?: readonly string[];
}) {
  const said = useSpeech(
    () => props.text,
    () => props.approximate ?? false,
  );
  const label = () => {
    const speech = said();
    return speech && (props.lead && !props.approximate ? `${t(props.lead)} ${speech}` : speech);
  };
  // KaTeX escaper innholdet og tillater ikke rå HTML (trust er av). Utdata er ren MathML som
  // nettleseren setter. Finnes en opplest etikett, bærer det ytre elementet den, og MathML-en
  // skjules for hjelpemidler så formelen ikke leses to ganger. Uten etikett leses MathML-en direkte.
  const html = createMemo(() => {
    // Lettlest-modus skriver «eller» der motoren skriver ∨ (løsninger med flere svar).
    const latex = appSettings()?.dyslexia
      ? props.latex.replaceAll("\\lor", `\\text{ ${t("cas.or")} }`)
      : props.latex;
    const render = (source: string) => {
      const mathml = prefixSigns(
        katex.renderToString(source, {
          throwOnError: false,
          output: "mathml",
          macros: { ...MACROS },
        }),
      );
      return props.holes ? fillHoles(mathml, props.holes) : mathml;
    };
    const parts = props.wrap ? breakLatex(latex) : [latex];
    if (parts.length === 1) return render(latex);
    // En del som begynner med et regnetegn er fortsatt et mellomrom-regnetegn, ikke et fortegn.
    return parts
      .map(
        (part, i) =>
          // Etter et komma begynner et nytt uttrykk, og der er minus et fortegn.
          `<span class="math-part">${i === 0 || parts[i - 1].endsWith(",\\;") ? render(part) : render(part).replace(/<mo(?![a-z])/, '<mo form="infix"')}</span>`,
      )
      .join("<wbr>");
  });
  // Etiketten kommer etter første tegning (fra minnet eller motoren). Den skjuler MathML-en uten
  // at formelen settes på nytt: det kostet KaTeX og en ny layout av hele CAS-lista per bytte.
  let box!: HTMLSpanElement;
  createEffect(
    () => ({ markup: html(), hidden: !!label() }),
    ({ hidden }) => {
      // KaTeX pakker <math> i <span class="katex">; en feilmelding fra KaTeX har ingen <math>.
      for (const math of box.querySelectorAll("math")) {
        if (hidden) math.setAttribute("aria-hidden", "true");
        else math.removeAttribute("aria-hidden");
      }
    },
  );
  return (
    <span
      ref={box}
      class="math"
      role={label() ? "math" : undefined}
      aria-label={label()}
      // oxlint-disable-next-line solid/no-innerhtml -- KaTeX lager markupen og escaper teksten i formelen.
      innerHTML={html()}
    />
  );
}
