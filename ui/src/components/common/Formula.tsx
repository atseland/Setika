import katex from "katex";
import { createEffect, createMemo } from "solid-js";
import { useSpeech } from "../../shared/a11y";
import { t, type Key } from "../../i18n";
import { breakGroups, breakLatex, endsWithComma, fitGroups } from "../../cas/mathBreak";
import { markParts } from "../../cas/answerMarks";
import { numberSets } from "../../cas/numberSets";
import { joinAccents } from "../../cas/textAccents";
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
  /** `latex` har flater laget med `hole` (klikk på svar, D342). */
  parts?: boolean;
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
    const or = appSettings()?.dyslexia ? `\\text{ ${t("cas.or")} }` : undefined;
    // Flaten som er åpen ved slutten av forrige del av et linjebrudd.
    let open: string | undefined;
    const render = (source: string) => {
      const mathml = numberSets(
        joinAccents(
          katex.renderToString(or ? source.replaceAll("\\lor", or) : source, {
            throwOnError: false,
            output: "mathml",
            macros: { ...MACROS },
          }),
        ),
      );
      if (!props.parts) return prefixSigns(mathml);
      const [marked, after] = markParts(mathml, open);
      open = after;
      return prefixSigns(marked);
    };
    const parts = props.wrap ? breakLatex(props.latex) : [props.latex];
    if (parts.length === 1) return render(props.latex);
    const groups = breakGroups(parts);
    let before: string | undefined;
    const piece = (part: string) => {
      const mathml = render(part);
      // En del som begynner med et regnetegn er fortsatt et mellomrom-regnetegn, ikke et fortegn.
      // Etter et komma, i et tillegg (`\quad (k ∈ ℤ)`) og etter «eller» skrevet med ord begynner et
      // nytt uttrykk, og der er minus et fortegn.
      const fresh =
        before === undefined ||
        endsWithComma(before) ||
        /^\s*\\quad/.test(part) ||
        (or && /^\s*\\lor/.test(part));
      before = part;
      return `<span class="math-part">${fresh ? mathml : mathml.replace(/<mo(?![a-z])/, '<mo form="infix"')}</span>`;
    };
    const lines = groups.map((group) => group.map(piece).join("<wbr>"));
    if (lines.length === 1) return lines[0];
    return lines.map((line) => `<span class="math-group">${line}</span>`).join("<wbr>");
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
  // En gruppe som alene er bredere enn linja, brytes inni seg; målt på nytt når bredden endres.
  createEffect(html, () => {
    if (!box.querySelector(".math-group")) return;
    let block = box.parentElement;
    while (block && getComputedStyle(block).display === "inline") block = block.parentElement;
    if (!block) return;
    const host = block;
    let width = -1;
    const watch = new ResizeObserver(() => {
      if (host.clientWidth === width) return;
      width = host.clientWidth;
      fitGroups(box);
    });
    watch.observe(host);
    return () => watch.disconnect();
  });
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
