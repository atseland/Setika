// Reglene i bokstavlista (D343, D346, D347), uten DOM, så de kan enhetstestes: hvilke bokstaver
// lista har, hvilken som er markert når den åpnes, og hva en tast gjør. Komponenten er
// `LetterList.tsx`; README står i docs/design/system/components/Bokstavliste/.

/** Bokstavene lista viser. Merker etter h skrives som rad i CAS (`k)`). */
export const LETTERS = ["a", "b", "c", "d", "e", "f", "g", "h"] as const;

/**
 * Bokstaven etter den høyeste som er i bruk, `a` når ingen er brukt (D347). `undefined` når den
 * ligger etter h, for da står den ikke i lista. `used` kan ha bokstaver etter h (`k)` i CAS).
 */
export function nextLetter(used: Iterable<string>): string | undefined {
  let highest: string | undefined;
  for (const letter of used) if (highest === undefined || letter > highest) highest = letter;
  const next = highest === undefined ? "a" : String.fromCharCode(highest.charCodeAt(0) + 1);
  return (LETTERS as readonly string[]).includes(next) ? next : undefined;
}

/** Et valg i lista, i rekkefølgen de står. */
export type Entry =
  | { kind: "letter"; letter: string; used: boolean; selected: boolean }
  | { kind: "none"; selected: boolean }
  | { kind: "remove" };

export interface ListSpec {
  used: readonly string[];
  selected?: string;
  /** Lista har «Ingen deloppgave». */
  none?: boolean;
  /** Lista har «Slett …» nederst. */
  remove?: boolean;
}

export function entries(spec: ListSpec): Entry[] {
  const used = new Set(spec.used);
  const list: Entry[] = LETTERS.map((letter) => ({
    kind: "letter",
    letter,
    // Den valgte bokstaven er fanens egen, ikke en annens.
    used: used.has(letter) && letter !== spec.selected,
    selected: letter === spec.selected,
  }));
  if (spec.none) list.push({ kind: "none", selected: spec.selected === undefined });
  if (spec.remove) list.push({ kind: "remove" });
  return list;
}

/** Bokstaven er i bruk et annet sted på flaten (grå, «i bruk»). */
export const isUsed = (entry: Entry) => entry.kind === "letter" && entry.used;

/** Valget er det som gjelder nå (✓). */
export const isSelected = (entry: Entry) => entry.kind !== "remove" && entry.selected;

/** Et valg som kan velges: en bokstav som ikke er i bruk, eller «Ingen» og «Slett». */
export const pickable = (entry: Entry) => !isUsed(entry);

/**
 * Valget som er markert når lista åpnes: `preferred` når den kan velges, ellers den valgte
 * bokstaven, ellers den første bokstaven som ikke er i bruk, ellers det første valget.
 */
export function startIndex(list: readonly Entry[], preferred?: string): number {
  const at = (test: (e: Entry) => boolean) => list.findIndex(test);
  const candidates = [
    at((e) => e.kind === "letter" && e.letter === preferred && !e.used),
    at((e) => e.kind === "letter" && e.selected),
    at((e) => e.kind === "letter" && !e.used),
  ];
  return candidates.find((i) => i >= 0) ?? 0;
}

export type KeyResult =
  | { action: "move"; to: number }
  | { action: "pick"; index: number }
  | { action: "close" }
  | undefined;

/**
 * Hva en tast gjør når valget `active` er markert. Piltastene, Home og End flytter (også over
 * bokstaver i bruk, så skjermleseren leser dem), Enter og mellomrom velger det markerte når det kan
 * velges, en bokstavtast velger bokstaven når den er ledig, Esc og Tab lukker.
 */
export function keyAction(list: readonly Entry[], active: number, key: string): KeyResult {
  const last = list.length - 1;
  switch (key) {
    case "ArrowDown":
      return { action: "move", to: active >= last ? 0 : active + 1 };
    case "ArrowUp":
      return { action: "move", to: active <= 0 ? last : active - 1 };
    case "Home":
      return { action: "move", to: 0 };
    case "End":
      return { action: "move", to: last };
    case "Enter":
    case " ":
      return list[active] && pickable(list[active]) ? { action: "pick", index: active } : undefined;
    case "Escape":
    case "Tab":
      return { action: "close" };
  }
  const letter = key.toLowerCase();
  const index = list.findIndex((e) => e.kind === "letter" && e.letter === letter);
  if (index < 0) return undefined;
  return pickable(list[index]) ? { action: "pick", index } : { action: "move", to: index };
}

/** Lista åpner nedover når den får plass under knappen, ellers dit det er mest plass. */
export function opensUp(below: number, above: number, height: number): boolean {
  return height > below && above > below;
}
