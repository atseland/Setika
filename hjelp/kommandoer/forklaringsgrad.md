---
kommando: Forklaringsgrad
---

## Svaret

Gir forklaringsgraden $R^2$ som et tall. 1 betyr at modellen går gjennom alle punktene. Tallet regnes som $1 - \frac{SS_{res}}{SS_{tot}}$ med y-verdiene slik de er, og kan bli negativt når en funksjon passer dårligere enn gjennomsnittet.

## Begrensninger

- Argumentet må være en regresjon, som `RegLin(…)` eller en funksjon laget av en regresjon, eller datapunktene og en funksjon etter semikolon.
- Etter semikolon står en funksjon av én variabel, et navn på et uttrykk, som `g = RegLin(L)`, eller uttrykket selv.

## Se også

- [RegLin](kommando:RegLin): lager regresjonen.
- [RegModell](kommando:RegModell): din egen modell.
