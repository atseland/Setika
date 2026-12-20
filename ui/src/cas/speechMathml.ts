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

// Bokstavene motoren leser som tall foran en parentes (`t(3)` er 3t), ellers er en bokstav foran `(`
// et funksjonskall (`h(2)`). Samme liste som `FACTOR_LETTERS` i
// `crates/setika-expr/src/builtins.rs`; testen sjekker at de er like. `e` og `i` er konstanter.
export const FACTOR_LETTERS = "abcdkmntxyz";
const VALUE_LETTERS = `${FACTOR_LETTERS}ei`;

interface Context {
  /** Kommandonavnene i hjelpekatalogen («Løs»), på alle språkene. */
  commands: ReadonlySet<string>;
  /** Funksjonene i dokumentet (`h(x) := x^2`). */
  functions: ReadonlySet<string>;
  /** Sammensatte eksponenter i parentes. Trengs på nb og nn, der potensen ikke har et slutt. */
  groupExponents: boolean;
}

/** MathML-en fra MathLive, rettet til opplesning. */
export function forSpeech(mathml: string, context: Context): string {
  let out = callNames(products(mathml), context);
  if (context.groupExponents) out = groupExponents(out);
  return out;
}

// `2\frac{1}{3}` får usynlig pluss (U+2064), og SRE leser det som blandet tall («2 og en tredje»).
// Motoren regner 2·(1/3) (`latex_input/read.rs`). Med usynlig gangetegn ville SRE sagt «2 en tredje»,
// som høres likt ut, så det blir et synlig gangetegn: «2 ganger en tredje».
function products(mathml: string): string {
  return mathml.replace(/<mo>(?:&#x2064;|&#8292;|\u2064)<\/mo>/g, "<mo>&#x22C5;</mo>");
}

// MathLive setter usynlig gangetegn mellom bokstaver og foran en parentes, så SRE ville lest `h(2)`
// som «h ganger 2» og «Løs(…)» som «L ø s ganger …». Er bokstavene foran parentesen et navn motoren
// kaller, blir de ett navn med funksjonsanvendelse (U+2061): «h av 2», «Løs av …». Hele bokstavrekka
// prøves først (kommandoer og egne funksjoner med flere bokstaver), så den siste bokstaven alene
// (`2h(2)`). Andre står: motoren leser `a(b+c)` og `xy(3)` som produkt.
//
// Er motoren ikke sikker på et kall, står produktet («t ganger 3»):
// - Med `\left(…\right)` utelater MathLive gangetegnet, og SRE gjetter selv «t av 3»; motoren
//   regner 3t. Gangetegnet settes inn, så regelen over gjelder også her.
// - Inni en kommando kan bokstaven være variabelen det løses for, og da ganger motoren
//   (`Løs(q(1-q)=0;q)`, `parser/mod.rs` `solved_are_values`). Står det en kommando i uttrykket, er
//   bare funksjonene i dokumentet kall.
const LETTERS = /((?:<mi>[^<]<\/mi><mo>&#8290;<\/mo>)+)(?=(?:<mrow>)?<mo>\(<\/mo>)/g;
const BEFORE_PAREN = /(<mi>[^<]<\/mi>)(?=(?:<mrow>)?<mo>\(<\/mo>)/g;

function callNames(source: string, { commands, functions }: Context): string {
  const mathml = source.replace(BEFORE_PAREN, "$1<mo>&#8290;</mo>");
  const command = [...mathml.matchAll(LETTERS)].some(([run]) =>
    commands.has(run.replace(/<mo>&#8290;<\/mo>|<\/?mi>/g, "")),
  );
  const called = (name: string) =>
    commands.has(name) ||
    functions.has(name) ||
    (!command &&
      name.length === 1 &&
      /\p{Script=Latin}/u.test(name) &&
      !VALUE_LETTERS.includes(name));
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

// SRE leser `e^{2x+1}` og `e^{2x}+1` likt på nb og nn («e hevet til 2 x pluss 1»). En sammensatt
// eksponent (en `mrow` med flere deler) får parentes: «e hevet til venstre parentes 2 x pluss 1
// høyre parentes». Et negativt tall eller en bokstav (`x^{-1}`) står som før.
type Node = string | { open: string; name: string; children: Node[]; close: string };

function groupExponents(mathml: string): string {
  return serialize(parse(mathml).map(group));
}

function group(node: Node): Node {
  if (typeof node === "string") return node;
  const children = node.children.map(group);
  const at = node.name === "msup" ? 1 : node.name === "msubsup" ? 2 : undefined;
  const exponent =
    at === undefined ? undefined : children.filter((c) => typeof c !== "string").at(at);
  if (exponent && compound(exponent)) {
    const index = children.indexOf(exponent);
    children[index] = {
      open: "<mrow>",
      name: "mrow",
      children: ["<mo>(</mo>", exponent, "<mo>)</mo>"],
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
