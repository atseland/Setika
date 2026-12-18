// Flatene i et svar (klikk på svar, D342): merker i LaTeX-en som blir egne `<mrow>` i MathML-en.

/** Flate nummer `i` i LaTeX-en: den ekte LaTeX-en mellom to merker (klikk på svar, D342). Merkene
    blir `<mtext>` i MathML-en, og `markParts` gjør dem om til et `<mrow>` med `data-part`. Siden
    LaTeX-en står der, kan lange flater brytes som før; en flate som brytes, blir flere `<mrow>`
    med samme nummer. */
export const hole = (i: number, latex: string) => `\\text{@@s${i}@@}${latex}\\text{@@e${i}@@}`;
const MARK = /<mtext>@@([se])(\d+)@@<\/mtext>/g;
export const MARK_LATEX = /\\text\{@@[se]\d+@@\}/g;
const flate = (i: string) => `<mrow class="svar-flate" data-part="${i}">`;

/** Gjør merkene i én formels MathML om til flater. Merkene står som søsken, så et par blir ett
    `<mrow>`. `before` er flaten som er åpen fra forrige del av et linjebrudd: den åpnes på nytt
    først i denne delen. Gir MathML-en og flaten som fortsatt er åpen ved slutten. */
export function markParts(mathml: string, before?: string): [string, string | undefined] {
  let open = before;
  // KaTeX slår sammen tekst som står inntil hverandre (`\text{@@e1@@}\text{ eller }` i
  // lettlest-modus): merket skilles ut som eget `<mtext>` først.
  const split = mathml.replace(/<mtext>([^<]*@@[se]\d+@@[^<]*)<\/mtext>/g, (_, text: string) =>
    text
      .split(/(@@[se]\d+@@)/)
      .filter((piece) => piece !== "")
      .map((piece) => `<mtext>${piece}</mtext>`)
      .join(""),
  );
  let out = split.replace(MARK, (_, kind: string, i: string) => {
    open = kind === "s" ? i : undefined;
    return kind === "s" ? flate(i) : "</mrow>";
  });
  if (before !== undefined)
    out = out.replace("<semantics><mrow>", `<semantics><mrow>${flate(before)}`);
  if (open !== undefined) out = out.replace("</mrow><annotation", "</mrow></mrow><annotation");
  return [
    out.replace(
      /(<annotation[^>]*>)([^<]*)(<\/annotation>)/,
      (_, start: string, body: string, end: string) =>
        `${start}${body.replace(MARK_LATEX, "")}${end}`,
    ),
    open,
  ];
}
