// KaTeX deler en bokstav med aksent i `\text{}` (å, é, ü …) i bokstaven og en aksent over den,
// `<mover accent="true"><mtext>a</mtext><mo>˚</mo></mover>`. WebKit tegner aksenten løst over
// bokstaven («nar» med en ring ved siden av). Her blir de ett tegn igjen, i teksten rundt.

/** Aksenttegnene KaTeX skriver, og det kombinerende tegnet hver svarer til. */
const COMBINING: Record<string, string> = {
  "˚": "\u030A",
  ˊ: "\u0301",
  ˋ: "\u0300",
  "¨": "\u0308",
  "˜": "\u0303",
  "~": "\u0303",
  ˆ: "\u0302",
  "^": "\u0302",
  ˇ: "\u030C",
  "¯": "\u0304",
  "˘": "\u0306",
  "˙": "\u0307",
  "˝": "\u030B",
};

const ACCENTED = /<mover accent="true"><mtext>([^<])<\/mtext><mo>([^<])<\/mo><\/mover>/g;
/** Tekst som står etter hverandre; en rekke med et sammenslått tegn blir én `<mtext>`. */
const RUN = /(?:<mtext(?: data-joined)?>[^<]*<\/mtext>){2,}/g;

/** Gjør bokstaver med aksent i tekst i KaTeX-MathML om til ett tegn (NFC), slått sammen med
    teksten på hver side. En aksent uten eget tegn blir stående. */
export function joinAccents(mathml: string): string {
  if (!mathml.includes("<mover")) return mathml;
  return mathml
    .replace(ACCENTED, (whole, letter: string, accent: string) => {
      const mark = COMBINING[accent];
      const joined = mark && (letter + mark).normalize("NFC");
      return joined && joined.length === 1 ? `<mtext data-joined>${joined}</mtext>` : whole;
    })
    .replace(RUN, (run) =>
      run.includes("data-joined")
        ? `<mtext>${[...run.matchAll(/>([^<]*)</g)].map((m) => m[1]).join("")}</mtext>`
        : run,
    )
    .replaceAll("<mtext data-joined>", "<mtext>");
}
