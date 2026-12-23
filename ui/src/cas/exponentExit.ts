// Når et tegn går inn i eller ut av eksponenten (#60, eierens valg 2026-12-23, D101 og D92). Et siffer
// i en tom eksponent hopper ut (`x^2+1`). Et siffer eller punktum rett etter det hoppet går inn igjen
// (`3^14`, `2^1.5`) og hopper ut på nytt, så `3^14+1` er 3^14 + 1. En `)` som lukker parentesen
// eksponenten startet med, går ut (`5^(11)+2`). Regelen følger tastene eleven trykket, ikke
// nabosifrene: et siffer etter at eleven har flyttet markøren, står der det skrives.
// Ren modul uten DOM, testet i `ui/unit/exponent-exit.test.ts`.

/** Det vi trenger fra MathLive om én posisjon (`getElementInfo`): dybden og atomets LaTeX. */
export type Spot = { depth: number; latex: string };

/**
 * Eksponenten markøren står i: posisjonen grenen starter på og atomet den hører til. I MathLive er
 * eksponent og indeks et eget atom (`^{…}`, `_{…}^{…}`) etter grunntallet; grenene står før atomet,
 * hver med en tom posisjon først, og eksponenten er den siste.
 */
export function exponentAt(
  caret: number,
  last: number,
  at: (offset: number) => Spot,
): { start: number; parent: number } | undefined {
  const depth = at(caret).depth;
  if (depth === 0) return undefined;
  let parent = caret + 1;
  while (parent <= last && at(parent).depth >= depth) parent++;
  if (parent > last || at(parent).depth !== depth - 1) return undefined;
  // Ingen gren til etter denne i samme atom.
  for (let o = caret + 1; o < parent; o++) {
    const spot = at(o);
    if (spot.depth === depth && spot.latex === "") return undefined;
  }
  let start = caret;
  while (start > 0 && !(at(start).depth === depth && at(start).latex === "")) start--;
  const latex = at(parent).latex;
  if (latex.startsWith("^")) return { start, parent };
  if (!latex.startsWith("_")) return undefined;
  // Indeks og eksponent: grenen er eksponenten når indeksen står før den i samme atom.
  let before = start - 1;
  while (before > 0 && at(before).depth > depth) before--;
  return before > 0 && at(before).depth === depth ? { start, parent } : undefined;
}

/** Står markøren i en tom eksponent? */
export function inEmptyExponent(caret: number, last: number, at: (offset: number) => Spot) {
  const exponent = exponentAt(caret, last, at);
  return exponent !== undefined && exponent.start === caret && exponent.parent === caret + 1;
}

/**
 * Lukker `)` skrevet ved `caret` parentesen eksponenten startet med? Bare når markøren står sist i
 * eksponenten, og eksponentens første tegn er en `(` som denne `)` går opp med.
 */
export function closesExponent(caret: number, last: number, at: (offset: number) => Spot) {
  const exponent = exponentAt(caret, last, at);
  if (!exponent || exponent.parent !== caret + 1) return false;
  const depth = at(caret).depth;
  if (at(exponent.start + 1).latex !== "(") return false;
  let open = 0;
  for (let o = exponent.start + 1; o <= caret; o++) {
    const spot = at(o);
    if (spot.depth !== depth) continue;
    if (spot.latex === "(") open++;
    else if (spot.latex === ")") {
      open--;
      // Parentesen fra starten er alt lukket: `)` her hører til noe annet.
      if (open === 0) return false;
    }
  }
  return open === 1;
}

/** Det `typeInExponent` bruker av MathLives felt. */
type Field = {
  position: number;
  lastOffset: number;
  getElementInfo(offset: number): { depth?: number; latex?: string } | undefined;
  executeCommand(command: "moveAfterParent"): boolean;
  insert(text: string, options: { format: "latex"; selectionMode: "after" }): boolean;
};

/**
 * Feltene der det siste eleven gjorde, var å skrive et tegn: ikke pil, sletting, klikk, snarvei eller
 * ny tekst fra programmet. Står markøren da rett etter en eksponent av bare sifre, kom den dit med
 * hoppet ut av eksponenten. Det gjelder også en død `^`-tast (norsk tastatur), der MathLive får
 * `^1` som tekst og hopper selv.
 */
const typing = new WeakSet<object>();

/** Glem hoppet: markøren er flyttet, noe er slettet, eller feltet har fått ny tekst. */
export function forgetHop(field: object) {
  typing.delete(field);
}

/**
 * Står markøren rett etter en eksponent som bare har sifre og punktum (`3^{14}|`)? Da gir `caret - 1`
 * plassen sist i eksponenten.
 */
export function afterNumberExponent(caret: number, last: number, at: (offset: number) => Spot) {
  if (caret < 2) return false;
  const exponent = exponentAt(caret - 1, last, at);
  if (exponent?.parent !== caret || exponent.start === caret - 1) return false;
  const depth = at(caret - 1).depth;
  for (let o = exponent.start + 1; o < caret; o++) {
    const spot = at(o);
    if (spot.depth !== depth || !/^[0-9.]$/.test(spot.latex)) return false;
  }
  return true;
}

/**
 * Skriv `key` selv når eksponenten skal ta det eller gå ut av det, og gi `true` når tegnet er
 * skrevet; da skal tasten ikke videre til MathLive. Kalles for hver tast i feltet (ikke skift og
 * lignende alene). `smart` er tastaturets vei: et siffer i en tom eksponent hopper ut (D101), og et
 * siffer eller punktum rett etter hoppet går inn igjen. Skjermtastaturet setter inn uten hopp, så
 * der gjelder bare `)`.
 */
export function typeInExponent(field: Field, key: string, smart: boolean): boolean {
  const at = (offset: number): Spot => {
    const info = field.getElementInfo(offset);
    return { depth: info?.depth ?? 0, latex: info?.latex ?? "" };
  };
  const caret = field.position;
  const write = () => {
    field.insert(key, { format: "latex", selectionMode: "after" });
    field.executeCommand("moveAfterParent");
    return true;
  };
  if (key === ")") return closesExponent(caret, field.lastOffset, at) && write();
  if (!smart) return false;
  const typed = typing.has(field);
  // Et tegn (også en død tast) er skriving; Pil, Backspace, Enter, Tab og lignende er det ikke.
  if (key.length === 1 || key === "Dead") typing.add(field);
  else typing.delete(field);
  if (/^[0-9.]$/.test(key) && typed && afterNumberExponent(caret, field.lastOffset, at)) {
    field.position = caret - 1;
    return write();
  }
  return /^[0-9]$/.test(key) && inEmptyExponent(caret, field.lastOffset, at) && write();
}
