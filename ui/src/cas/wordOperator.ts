// `og` og `eller` skrevet for hånd i mattefeltet (#286). MathLive skriver ikke mellomrom, så
// `x>0 og y>1` ble `x>0ogy>1`, og motoren leste navnet `ogy`. Mellomrommet etter ordet gjør det til
// tegnet motoren viser i svaret (`∧`, `∨`). Ordet må stå alene: foran det er enten ingen bokstav
// (`0og `, men ikke navnet `a1og`) eller et mellomrom eleven skrev (`x>a og `), så navn som slutter på «og» røres ikke.
// Delt av tastene (`MathField.tsx`) og skjermtastaturet (`keyboard.ts`), testet i
// `ui/unit/word-operator.test.ts`.
import type { Spot } from "./exponentExit";

/** Ordene motoren leser som «og» og «eller» (`Keyword` i `setika-expr`). */
const WORDS: Record<string, string> = { og: "\\land", and: "\\land", eller: "\\lor", or: "\\lor" };

const LETTER = /^\p{L}$/u;
const DIGIT = /^\d$/;

/**
 * Ordet som står rett foran `caret`, når det er et av `WORDS` og står alene. `gap` er der eleven
 * sist skrev mellomrom.
 */
export function wordBefore(
  caret: number,
  gap: number | undefined,
  at: (offset: number) => Spot,
): { from: number; latex: string } | undefined {
  const { depth } = at(caret);
  let from = caret;
  let word = "";
  while (from > 0 && from !== gap && at(from).depth === depth && LETTER.test(at(from).latex)) {
    word = at(from).latex + word;
    from--;
  }
  // Tallet foran ordet kan være en del av et navn: `a1og` er et navn, `0og` er det ikke.
  let name = from;
  while (name > 0 && name !== gap && at(name).depth === depth && DIGIT.test(at(name).latex)) name--;
  const inName = name < from && name !== gap && LETTER.test(at(name).latex);
  // Helt først i feltet eller grenen er det ingenting å binde sammen.
  const first = from === 0 || at(from).depth < depth || at(from).latex === "";
  return !first && !inName && Object.hasOwn(WORDS, word) ? { from, latex: WORDS[word] } : undefined;
}

/** Der eleven sist skrev mellomrom i hvert felt, så lenge hen bare har skrevet bokstaver etterpå. */
const gaps = new WeakMap<object, number>();

/** Det `typeWord` bruker av MathLives felt. */
type Field = {
  position: number;
  selection: { ranges: [number, number][] };
  selectionIsCollapsed: boolean;
  getElementInfo(offset: number): { depth?: number; latex?: string } | undefined;
  insert(
    text: string,
    options: { format: "latex"; insertionMode: "replaceSelection"; selectionMode: "after" },
  ): boolean;
};

/**
 * Følg med på tasten `key`. Et mellomrom rett etter `og` eller `eller` bytter ordet med tegnet, og
 * gir `true` når tasten er tatt. Andre mellomrom går til MathLive som før (ut av brøk og eksponent).
 */
export function typeWord(field: Field, key: string): boolean {
  if (key !== " ") {
    if (!LETTER.test(key)) gaps.delete(field);
    return false;
  }
  if (!field.selectionIsCollapsed) return false;
  const word = wordBefore(field.position, gaps.get(field), (offset) => {
    const info = field.getElementInfo(offset);
    return { depth: info?.depth ?? 0, latex: info?.latex ?? "" };
  });
  gaps.set(field, field.position);
  if (!word) return false;
  gaps.delete(field);
  field.selection = { ranges: [[word.from, field.position]] };
  field.insert(word.latex, {
    format: "latex",
    insertionMode: "replaceSelection",
    selectionMode: "after",
  });
  return true;
}

/** Glem mellomrommet: markøren er flyttet med et klikk, eller feltet har fått ny tekst. */
export const forgetGap = (field: object) => void gaps.delete(field);
