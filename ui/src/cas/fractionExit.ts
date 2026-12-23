// Når et tegn i nevneren går ut av brøken (#75, eierens valg Q7; ARCHITECTURE «LaTeX-inngangen»).
// Eleven blir ellers i brøken (B15). Bare to tegn går ut: et komma på nevnerens øverste nivå, og en
// `)` uten partner i nevneren. Et komma eller en `)` inni en parentes i nevneren (`1/f(2,3)`) blir
// stående. Eksponenten har sin egen regel (D92, `exponentExit.ts`). Ren modul uten DOM, testet i `ui/unit/fraction-exit.test.ts`.

// Parenteser, hakeparenteser (vektorer) og krøllparenteser (lister, skjermtastaturets `{}`) som atomer.
const OPEN = new Set(["(", "[", "\\lbrack", "\\lbrace", "\\{"]);
const CLOSE = new Set([")", "]", "\\rbrack", "\\rbrace", "\\}"]);

/** Det vi trenger fra MathLive om én posisjon (`getElementInfo`): dybden og atomets LaTeX. */
export type Spot = { depth: number; latex: string };

/**
 * Skal `key` (`,` eller `)`) skrevet ved `caret` gå ut av brøken? `at(o)` gir posisjon `o`, og
 * `last` er siste posisjon. I MathLive starter hver gren med en tom posisjon på grenens dybde, og
 * atomet grenene hører til, står etter dem på lavere dybde.
 */
export function leavesFraction(
  key: string,
  caret: number,
  last: number,
  at: (offset: number) => Spot,
): boolean {
  if (key !== "," && key !== ")") return false;
  const depth = at(caret).depth;
  if (depth === 0) return false;
  // Forelderen: første posisjon etter markøren på lavere dybde.
  let parent = caret + 1;
  while (parent <= last && at(parent).depth >= depth) parent++;
  if (parent > last || at(parent).depth !== depth - 1 || !at(parent).latex.startsWith("\\frac"))
    return false;
  // Grenen markøren står i, og om det er nevneren (en gren til før den i samme brøk).
  let start = caret;
  while (start > 0 && !(at(start).depth === depth && at(start).latex === "")) start--;
  let before = start - 1;
  while (before > 0 && at(before).depth > depth) before--;
  const denominator = before > 0 && at(before).depth === depth;
  if (!denominator) return false;
  // Parentesene på nevnerens øverste nivå fram til markøren: står en åpen, blir tegnet i den
  // (også i en liste eller vektor: `1/{2,3}`).
  let open = 0;
  for (let o = start + 1; o <= caret; o++) {
    const spot = at(o);
    if (spot.depth !== depth) continue;
    if (OPEN.has(spot.latex)) open++;
    else if (CLOSE.has(spot.latex)) open--;
  }
  return open <= 0;
}

/** Det `leaveFractions` bruker av MathLives felt. */
type Field = {
  position: number;
  lastOffset: number;
  getElementInfo(offset: number): { depth?: number; latex?: string } | undefined;
  executeCommand(command: "moveAfterParent"): boolean;
};

/**
 * Flytt markøren ut av brøkene `key` skal gå ut av, før tegnet skrives (tastene og skjermtastaturet).
 * I en nøstet brøk (`1/2/3`) står markøren etter den indre i nevneren til den ytre, og regelen
 * gjelder igjen der.
 */
export function leaveFractions(field: Field, key: string) {
  const at = (offset: number): Spot => {
    const info = field.getElementInfo(offset);
    return { depth: info?.depth ?? 0, latex: info?.latex ?? "" };
  };
  for (let guard = 0; guard < 100; guard++) {
    const before = field.position;
    if (!leavesFraction(key, before, field.lastOffset, at)) return;
    field.executeCommand("moveAfterParent");
    if (field.position === before) return;
  }
}
