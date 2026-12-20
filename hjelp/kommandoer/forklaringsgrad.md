---
kommando: Forklaringsgrad
---

## Svaret

Gir forklaringsgraden $R^2$ som et tall. 1 betyr at modellen går gjennom alle punktene. Tallet regnes som $1 - \frac{SS_{res}}{SS_{tot}}$ med y-verdiene slik de er, og kan bli negativt når en funksjon passer dårligere enn gjennomsnittet.

## Begrensninger

- Argumentet må være en regresjon, som `RegLin(…)` eller en funksjon laget av en regresjon, eller datapunktene og en funksjon etter semikolon.
- Funksjonen etter semikolon må være en funksjon av én variabel som er definert.

## Se også

- [RegLin](kommando:RegLin): lager regresjonen.
- [RegModell](kommando:RegModell): din egen modell.
