// Sideinndelingen i PDF-en (D341): en oppgave holdes samlet på én side når den får plass. Får den
// ikke plass der den står, begynner den på en ny side; er den høyere enn en hel side, deles den
// mellom deloppgavene, og en deloppgave holdes samlet på samme måte. Først en deloppgave som alene
// er høyere enn en side, deles inne i seg (rader, avsnitt, kodelinjer). Regelen er her; målingen
// og flyttingen av elementene står i components/answers/DeliveryPages.tsx.

/** Hvor en samlet blokk (en oppgave eller deloppgave) skal stå. */
export type Placement =
  /** Der den står: den får plass. */
  | "here"
  /** Øverst på neste side: den får plass på en hel side. */
  | "next"
  /** Del den i delene sine: den er høyere enn en hel side. */
  | "split";

/**
 * `fits`: blokken får plass under det som alt står på siden. `height`: blokkens høyde, `page`:
 * høyden på en hel side. `empty`: siden har ennå ikke noe innhold (bare overskrifter som følger
 * blokken), så en ny side gir ikke mer plass.
 */
export function keepTogether(
  fits: boolean,
  height: number,
  page: number,
  empty: boolean,
): Placement {
  if (fits) return "here";
  if (height <= page && !empty) return "next";
  return "split";
}
