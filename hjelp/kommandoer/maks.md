---
kommando: Maks
---

## Svaret

Gir det største tallet i listen. For en funksjon gir Maks den største verdien funksjonen har på definisjonsmengden, som et tall. `Maks(f)` og `Maks(f(x))` gir det samme. Endepunktene er med, så svaret kan være større enn y-verdien i toppunktet.

## Begrensninger

- Listen må ha minst ett tall og bare tall. En tom liste gir en melding.
- En funksjon uten avgrensning kan mangle største verdi. `Maks(x^2)` gir en melding om å avgrense definisjonsmengden, som `f(x) := x^2, -1 <= x <= 3`.
- Definisjonsmengden står på funksjonen. Et intervall i kallet, som `Maks(f(x), 0, 3)`, gir en melding.
- Med flere ledd og en variabel, som `Maks(f(x), x)`, er Maks det samme som [max](kommando:max) og gir funksjonen `max(f(x), x)`, ikke et tall. Har en funksjon i leddene en avgrenset definisjonsmengde, gir Maks en feilmelding, fordi `max` sammenligner leddene uten mengden.

## Se også

- [max](kommando:max): det største av tallene, også med bokstaver.
- [Min](kommando:Min): den minste verdien.
