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
 * eksponenten (eller rett foran `)` som feltet lukket med, #47), og eksponentens første tegn er en `(`
 * som denne `)` går opp med.
 */
export function closesExponent(caret: number, last: number, at: (offset: number) => Spot) {
  const exponent = exponentAt(caret, last, at);
  if (!exponent) return false;
  const depth = at(caret).depth;
  const end = closedAhead(caret, depth, at) ? caret + 1 : caret;
  if (exponent.parent !== end + 1) return false;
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

/** Står det alt en `)` rett til høyre for markøren, på samme nivå? */
const closedAhead = (caret: number, depth: number, at: (offset: number) => Spot) => {
  const right = at(caret + 1);
  return right.depth === depth && right.latex === ")";
};

/** Det `typeInExponent` bruker av MathLives felt. */
type Field = {
  value: string;
  position: number;
  lastOffset: number;
  getElementInfo(offset: number): { depth?: number; latex?: string } | undefined;
  executeCommand(command: "moveAfterParent" | "deleteBackward"): boolean;
  executeCommand(command: ["typedText", string]): boolean;
  insert(text: string, options: { format: "latex"; selectionMode: "after" }): boolean;
  dispatchEvent(event: Event): boolean;
};

/**
 * Feltene der markøren nettopp hoppet ut av en eksponent av sifre, med feltets verdi og posisjon rett
 * etter hoppet. Bare neste tast kan gå inn igjen, og bare når feltet er som etter hoppet: en tast,
 * et klikk, fokus bort eller tekst fra programmet (et svar, en kommando) glemmer hoppet.
 */
const hops = new WeakMap<object, { value: string; position: number }>();

/** Teller for hver tast, hvert klikk og hver ny tekst i feltet, så en ventende `afterText` ser det. */
const ticks = new WeakMap<object, number>();

/** Glem hoppet: markøren er flyttet, noe er slettet, eller feltet har fått ny tekst. */
export function forgetHop(field: object) {
  hops.delete(field);
  ticks.set(field, (ticks.get(field) ?? 0) + 1);
}

const spotsOf =
  (field: Field) =>
  (offset: number): Spot => {
    const info = field.getElementInfo(offset);
    return { depth: info?.depth ?? 0, latex: info?.latex ?? "" };
  };

function remember(field: Field) {
  hops.set(field, { value: field.value, position: field.position });
}

/**
 * Eleven skrev tekst uten en tast vi så: en død `^`-tast (norsk tastatur) gir `^1`, og MathLive
 * skriver det og hopper ut selv. Kalles når MathLive er ferdig med teksten.
 */
export function textTyped(field: Field) {
  if (afterNumberExponent(field.position, field.lastOffset, spotsOf(field))) remember(field);
  else forgetHop(field);
}

/**
 * `textTyped` når MathLive er ferdig med teksten, men bare om ingenting annet har skjedd i feltet
 * imens: en tast som kom før, er alt behandlet uten hoppet, og et klikk har flyttet markøren.
 */
export function afterText(field: Field) {
  const tick = ticks.get(field);
  setTimeout(() => {
    if (ticks.get(field) === tick) textTyped(field);
  });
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
 * lignende alene) og hver tast på skjermtastaturet (#130): et siffer i en tom eksponent hopper ut
 * (D101), et siffer eller punktum rett etter hoppet går inn igjen, og `)` går ut (D92).
 */
export function typeInExponent(field: Field, key: string): boolean {
  const at = spotsOf(field);
  const caret = field.position;
  const hop = hops.get(field);
  forgetHop(field);
  const write = () => {
    field.insert(key, { format: "latex", selectionMode: "after" });
    field.executeCommand("moveAfterParent");
    return true;
  };
  if (key === ")") {
    if (!closesExponent(caret, field.lastOffset, at)) return false;
    if (!closedAhead(caret, at(caret).depth, at)) return write();
    // Parentesen er alt lukket: gå forbi den og ut, uten å skrive en ny.
    field.executeCommand("moveAfterParent");
    field.dispatchEvent(new Event("input", { bubbles: true }));
    return true;
  }
  const again = hop?.value === field.value && hop.position === caret;
  if (/^[0-9.]$/.test(key) && again && afterNumberExponent(caret, field.lastOffset, at)) {
    field.position = caret - 1;
    write();
    remember(field);
    return true;
  }
  if (!/^[0-9]$/.test(key) || !inEmptyExponent(caret, field.lastOffset, at)) return false;
  write();
  remember(field);
  return true;
}

/** Står markøren `caret` rett etter en eksponent, så `caret - 1` er plassen sist i den? */
const endsExponent = (caret: number, last: number, at: (offset: number) => Spot) =>
  caret > 0 && exponentAt(caret - 1, last, at)?.parent === caret;

/**
 * Backspace rett etter en eksponent (#129, PLs valg 2026-12-25): slett det siste tegnet i eksponenten,
 * som Backspace gjør ellers, i stedet for MathLives vei inn i eksponenten uten å slette. Blir
 * eksponenten tom, forsvinner den. Markøren står etter det som er igjen, så det eleven skriver
 * etterpå, havner ikke i eksponenten; et siffer går inn igjen etter D101 (`3^14`, ⌫, `5` er `3^15`).
 * Gir `true` når tasten er tatt. Bare for Backspace med sammenslått utvalg.
 */
export function deleteFromExponent(field: Field): boolean {
  const at = spotsOf(field);
  const caret = field.position;
  if (!endsExponent(caret, field.lastOffset, at)) return false;
  forgetHop(field);
  const depth = at(caret).depth;
  // En eksponent sist i en eksponent (`2^{3^4}`): det siste tegnet står i den innerste.
  let inside = caret - 1;
  while (endsExponent(inside, field.lastOffset, at)) inside--;
  field.position = inside;
  const before = field.value;
  if (!inEmptyExponent(inside, field.lastOffset, at)) {
    field.executeCommand("deleteBackward");
    // Slutter eksponenten på en brøk, rot eller indeks, går MathLive inn i den uten å slette. Da
    // står markøren der, så neste Backspace sletter der (ellers ville tasten aldri kommet videre).
    if (field.value === before) return true;
  }
  // En tom eksponent fjernes; da kan markøren havne i indeksen (`x_1^2`) eller en ytre eksponent.
  for (let guard = 0; guard < 8; guard++) {
    if (!inEmptyExponent(field.position, field.lastOffset, at)) break;
    field.executeCommand("deleteBackward");
  }
  for (let guard = 0; guard < 8 && at(field.position).depth > depth; guard++) {
    if (!field.executeCommand("moveAfterParent")) break;
  }
  textTyped(field);
  return true;
}

/**
 * Potens rett etter en eksponent (`2^{3}|`): den nye eksponenten lages sist inne i den som står
 * (`2^{3^{}}`), slik motoren leser `2^3^4`. MathLive ville markert eksponenten som står, og neste
 * tegn hadde overskrevet den (`2^4`). Gir `true` når eksponenten er laget. Brukes av
 * skjermtastaturet (#130) og den fysiske `^`-tasten (#171).
 */
export function powerInExponent(field: Field): boolean {
  const at = spotsOf(field);
  let inside = field.position;
  if (!endsExponent(inside, field.lastOffset, at)) return false;
  forgetHop(field);
  while (endsExponent(inside, field.lastOffset, at)) inside--;
  field.position = inside;
  field.executeCommand(["typedText", "^"]);
  return true;
}
