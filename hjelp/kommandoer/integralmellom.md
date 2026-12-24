---
kommando: IntegralMellom
---

## Svaret

Gir det bestemte integralet av differansen mellom to funksjoner: `IntegralMellom(f, g; a, b)` gir det samme som `Integral(f - g; a, b)`. Svaret har fortegn. Bytter du rekkefølgen på funksjonene, får du det motsatte tallet: `IntegralMellom(x + 2, x^2; -1, 2)` gir $\frac{9}{2}$, og `IntegralMellom(x^2, x + 2; -1, 2)` gir $-\frac{9}{2}$.

## Begrensninger

- Funksjonene kan være navn (`f`), kall (`f(x)`) eller uttrykk (`x^2`).
- Grensene står etter semikolon, og variabelen kan stå først: `IntegralMellom(f, g; x, 0, 3)`.
- Kommandoen gir bare bestemte integraler. Uten grenser gir den en feilmelding.
- Svaret er ikke alltid arealet mellom grafene. Krysser grafene hverandre mellom grensene, teller delene med hvert sitt fortegn.

## Se også

- [Integral](kommando:Integral): gir et ubestemt eller bestemt integral av én funksjon.
- [Skjæring](kommando:Skjæring): gir skjæringspunktene mellom to grafer.
