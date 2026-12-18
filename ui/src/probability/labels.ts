// Verditekstene over stolpene i sannsynlighetsgrafen, med samme regel for alle fordelinger (S2).

/** Teksten over en stolpe. Et tall skrevet med tierpotens (`1.8·10^-5`) er så lite at stolpen
 * ikke synes, og får ingen tekst; ellers ville den lange teksten skjule verdiene til alle de
 * andre stolpene. */
export function barLabel(text: string): string | undefined {
  return text.includes("10^") ? undefined : text;
}

/** Vises verdiene over stolpene? Bare når den bredeste teksten som vises, får plass i én
 * stolpeplass uten å treffe naboen. */
export function showsLabels(
  slot: number,
  texts: string[],
  width: (text: string) => number,
): boolean {
  const widths = texts.flatMap((t) => {
    const label = barLabel(t);
    return label === undefined ? [] : [width(label)];
  });
  return widths.length > 0 && slot >= Math.max(...widths) + 6;
}
