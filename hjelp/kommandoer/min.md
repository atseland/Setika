---
kommando: Min
---

## Svaret

Gir det minste tallet i listen. For en funksjon gir Min den minste verdien funksjonen har på definisjonsmengden, som et tall. `Min(f)` og `Min(f(x))` gir det samme. Endepunktene er med, så svaret kan være mindre enn y-verdien i bunnpunktet.

## Begrensninger

- Listen må ha minst ett tall og bare tall. En tom liste gir en melding.
- En funksjon uten avgrensning, som `x^3 - 3x` på hele tallinjen, kan mangle minste verdi. Da gir Min en melding om å avgrense definisjonsmengden, som `f(x) := x^3 - 3x, -1 <= x <= 3`.
- Definisjonsmengden står på funksjonen. Et intervall eller en variabel i kallet, som `Min(f(x), x)`, gir en melding.

## Se også

- [min](kommando:min): det minste av tallene, også med bokstaver.
- [Maks](kommando:Maks): den største verdien.
