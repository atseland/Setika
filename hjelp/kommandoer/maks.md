---
kommando: Maks
---

## Svaret

Gir det største tallet i listen. For en funksjon gir Maks den største verdien funksjonen har på definisjonsmengden, som et tall. `Maks(f)` og `Maks(f(x))` gir det samme. Endepunktene er med, så svaret kan være større enn y-verdien i toppunktet.

## Begrensninger

- Listen må ha minst ett tall og bare tall. En tom liste gir en melding.
- En funksjon uten avgrensning kan mangle største verdi. `Maks(x^2)` gir en melding om å avgrense definisjonsmengden, som `f(x) := x^2, -1 <= x <= 3`.
- Definisjonsmengden står på funksjonen. Et intervall eller en variabel i kallet, som `Maks(f(x), x)`, gir en melding.

## Se også

- [max](kommando:max): det største av tallene, også med bokstaver.
- [Min](kommando:Min): den minste verdien.
