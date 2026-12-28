// MathML-en MathLive gir Speech Rule Engine, rettet så opplesningen beskriver uttrykket CAS regner ut
// (B13). MathLive lager MathML for visning, og SRE leser den slik den står; der de to ikke er enige
// med motoren, ville skjermleseren lest et annet uttrykk enn det eleven får svar på. Ren modul uten
// DOM, så den testes i node mot ekte SRE (`ui/unit/speech-mathml.test.ts`).

/**
 * SREs oppsett. ClearSpeak-preferansene gir rot, absoluttverdi og brøk et hørbart slutt («slutt
 * rot»), så `sqrt(x+1)` og `sqrt(x)+1` ikke leses likt.
 */
export const SRE_OPTIONS = {
  domain: "clearspeak",
  modality: "speech",
  markup: "none",
  style: "Roots_RootEnd:AbsoluteValue_AbsEnd:Fraction_EndFrac",
};

interface Context {
  /** Kommandonavnene i hjelpekatalogen («Løs»), på alle språkene. */
  commands: ReadonlySet<string>;
  /** Funksjonene i dokumentet (`h(x) := x^2`). */
  functions: ReadonlySet<string>;
  /**
   * Sammensatte eksponenter og øvre grenser i parentes. Trengs på nb og nn, der potensen ikke har et
   * slutt; på engelsk sier SRE «squared» og «end exponent». Sammensatte indekser får parentes på alle
   * språk.
   */
  groupExponents: boolean;
  /** Ordet for en tom plass (`\\placeholder{}`, «tom plass»). */
  placeholder: string;
}

/** MathML-en fra MathLive, rettet til opplesning. */
export function forSpeech(mathml: string, context: Context): string {
  const filled = placeholders(mathml, context.placeholder);
  return groupScripts(callNames(products(filled), context), context.groupExponents);
}

/** Dokumentet SRE leser: MathML-en rettet, med rot, så bar tekst (`~`) også er gyldig. */
export const speechDocument = (mathml: string, context: Context) =>
  `<math xmlns="http://www.w3.org/1998/Math/MathML">${forSpeech(mathml, context)}</math>`;

// MathLive (0.111.4) skriver en tom plass som `?` uten merke, ikke som MathML. Alene er det ikke XML,
// og SRE leste da nettleserens feilside for XML opp (#117); i en brøk ville den sagt «spørsmålstegn».
// Et `?` eleven skriver, står alltid i et merke (`<mo>?</mo>`), så bare tekst utenfor merkene byttes.
// Et mellomrom (`~`) skriver den også uten merke, og SRE feiler på det; det har ingen lyd og går ut.
const TOKENS = new Set(["mi", "mn", "mo", "ms", "mtext", "annotation"]);

function placeholders(mathml: string, word: string): string {
  if (!/\?|&nbsp;/.test(mathml)) return mathml;
  const said = `<mtext>${word.replace(/&/g, "&amp;").replace(/</g, "&lt;")}</mtext>`;
  const fill = (nodes: Node[], token: boolean): Node[] =>
    nodes.map((node) =>
      typeof node === "string"
        ? token
          ? node
          : node.trim() === "?"
            ? said
            : node.replaceAll("&nbsp;", " ")
        : { ...node, children: fill(node.children, TOKENS.has(node.name)) },
    );
  return serialize(fill(parse(mathml), false));
}

// `2\frac{1}{3}` får usynlig pluss (U+2064), og SRE leser det som blandet tall («2 og en tredje»).
// Motoren regner 2·(1/3) (`latex_input/read.rs`). Med usynlig gangetegn ville SRE sagt «2 en tredje»,
// som høres likt ut, så det blir et synlig gangetegn: «2 ganger en tredje».
function products(mathml: string): string {
  return entities(mathml).replace(/<mo>(?:&#x2064;|&#8292;|\u2064)<\/mo>/g, "<mo>&#x22C5;</mo>");
}

// MathLive skriver noen tegn med navn fra HTML (`&nbsp;`, `&ne;`), som XML ikke kjenner: SRE ville lest
// feilsiden for XML, eller feltet ville tiet om hele formelen. De fem navnene XML har, står.
const NAMED: Record<string, string> = {
  nbsp: "&#xA0;",
  InvisibleTimes: "&#8290;",
  ne: "≠",
  times: "×",
  divide: "÷",
  infin: "∞",
  alpha: "α",
  beta: "β",
  gamma: "γ",
  delta: "δ",
  zeta: "ζ",
  eta: "η",
  theta: "θ",
  iota: "ι",
  kappa: "κ",
  mu: "μ",
  nu: "ν",
  xi: "ξ",
  omicron: "ο",
  pi: "π",
  rho: "ρ",
  sigma: "σ",
  tau: "τ",
  upsilon: "υ",
  chi: "χ",
  psi: "ψ",
  omega: "ω",
  lambda: "λ",
};
function entities(mathml: string): string {
  return mathml.replace(/&([A-Za-z]+);/g, (all, name: string) => NAMED[name] ?? all);
}

// MathLive setter usynlig gangetegn mellom bokstaver og foran en parentes, så SRE ville lest `h(2)`
// som «h ganger 2» og «Løs(…)» som «L ø s ganger …». Er bokstavene foran parentesen en funksjon i
// dokumentet eller en kommando, blir de ett navn med funksjonsanvendelse (U+2061): «h av 2», «Løs av
// …». Hele bokstavrekka prøves først (kommandoer og egne funksjoner med flere bokstaver), så den
// siste bokstaven alene (`2h(2)`). Andre navn foran `(` er ingen funksjon, og raden gir en feil i
// motoren (G4, brukerens valg 2026-12-20); de står som MathLive gir dem. Med `\left(…\right)`
// utelater MathLive gangetegnet, og SRE gjetter selv «t av 3»; gangetegnet settes inn, så regelen
// over gjelder også her. Etter f, g og h setter MathLive funksjonsanvendelse selv, også inne i et navn
// («Integ av ral», #36); foran en bokstav er det et gangetegn, som ellers.
const LETTERS = /((?:<mi>[^<]<\/mi><mo>(?:&#8290;|&#x2061;)<\/mo>)+)(?=(?:<mrow>)?<mo>\(<\/mo>)/g;
const APPLIED_TO_LETTER = /(<mi>[^<]<\/mi><mo>)&#x2061;(?=<\/mo><mi>[^<]<\/mi>)/g;
const BEFORE_PAREN = /(<mi>[^<]<\/mi>)(?=(?:<mrow>)?<mo>\(<\/mo>)/g;

/**
 * Navnene opplesningen kjenner: alle skrivemåtene (`Deriver`, `Derivert`, `Derivative`), også med små
 * bokstaver, som motoren godtar. Navn på én bokstav (`e`, `x`) er andre navn med stor bokstav.
 */
export function commandNames(items: readonly { name: string; aliases: string[] }[]): Set<string> {
  const written = items.flatMap((item) => [item.name, ...item.aliases]);
  return new Set(written.flatMap((n) => (n.length > 1 ? [n, n.toLowerCase()] : [n])));
}

function callNames(source: string, { commands, functions }: Context): string {
  const mathml = source
    .replace(BEFORE_PAREN, "$1<mo>&#8290;</mo>")
    .replace(APPLIED_TO_LETTER, "$1&#8290;");
  const called = (name: string) =>
    commands.has(name) ||
    functions.has(name) ||
    (name.length > 1 && commands.has(name.toLowerCase()));
  return mathml.replace(LETTERS, (run: string) => {
    const letters = [...run.matchAll(/<mi>([^<])<\/mi>/g)].map((m) => m[1]);
    const call = (name: string) => `<mi>${name}</mi><mo>&#x2061;</mo>`;
    const whole = letters.join("");
    if (letters.length > 1 && called(whole)) return call(whole);
    const last = letters.at(-1) ?? "";
    if (!called(last)) return run;
    return (
      letters
        .slice(0, -1)
        .map((l) => `<mi>${l}</mi><mo>&#8290;</mo>`)
        .join("") + call(last)
    );
  });
}

// SRE leser `e^{2x+1}` og `e^{2x}+1` likt på nb og nn («e hevet til 2 x pluss 1»), og `x_{n+1}` og
// `x_{n}+1` likt på alle språk («x indeks n pluss 1», «x sub n plus 1»). En sammensatt eksponent eller
// indeks (en `mrow` med flere deler) får parentes: «e hevet til venstre parentes 2 x pluss 1 høyre
// parentes». Et negativt tall eller en bokstav (`x^{-1}`, `x_{-1}`) står som før. Grensene i sum og
// integral (`\sum_{k=1}^{n}`) har allerede et hørbart slutt («fra k er lik 1 til n over»), så den
// nedre grensen under et operatortegn står som SRE leser den; den øvre er en eksponent i MathML-en.
type Node = string | { open: string; name: string; children: Node[]; close: string };

function groupScripts(mathml: string, exponents: boolean): string {
  return serialize(parse(mathml).map((node) => group(node, exponents)));
}

function group(node: Node, exponents: boolean): Node {
  if (typeof node === "string") return node;
  const children = node.children.map((c) => group(c, exponents));
  const parts = children.filter((c) => typeof c !== "string");
  const base = parts.at(0);
  const operator = typeof base !== "string" && base?.name === "mo";
  const grouped: (Node | undefined)[] = [];
  if (exponents && node.name === "msup") grouped.push(parts.at(1));
  if (exponents && node.name === "msubsup") grouped.push(parts.at(2));
  if (!operator && (node.name === "msub" || node.name === "msubsup")) grouped.push(parts.at(1));
  for (const script of grouped) {
    if (!script || !compound(script)) continue;
    children[children.indexOf(script)] = {
      open: "<mrow>",
      name: "mrow",
      children: ["<mo>(</mo>", script, "<mo>)</mo>"],
      close: "</mrow>",
    };
  }
  return { ...node, children };
}

function compound(node: Node): boolean {
  if (typeof node === "string" || node.name !== "mrow") return false;
  const parts = node.children.filter((c) => typeof c !== "string");
  if (parts.length < 2) return false;
  const [sign, value] = parts;
  const negative =
    parts.length === 2 &&
    typeof sign !== "string" &&
    sign.name === "mo" &&
    /^(-|−|&#x2212;|&#8722;)$/.test(text(sign)) &&
    typeof value !== "string" &&
    ["mn", "mi"].includes(value.name);
  return !negative;
}

function text(node: Node): string {
  return typeof node === "string" ? node : node.children.map(text).join("");
}

function parse(mathml: string): Node[] {
  const root: Node[] = [];
  const stack: { name: string; open: string; children: Node[] }[] = [];
  const top = () => stack.at(-1)?.children ?? root;
  for (const [token, end, name, selfClosing] of mathml.matchAll(
    /<(\/?)([\w-]+)[^>]*?(\/?)>|[^<]+/g,
  )) {
    if (!token.startsWith("<") || selfClosing) top().push(token);
    else if (end) {
      const open = stack.pop();
      if (!open) return [mathml];
      top().push({ open: open.open, name: open.name, children: open.children, close: token });
    } else stack.push({ name, open: token, children: [] });
  }
  return stack.length ? [mathml] : root;
}

function serialize(nodes: Node[]): string {
  return nodes
    .map((n) => (typeof n === "string" ? n : n.open + serialize(n.children) + n.close))
    .join("");
}
