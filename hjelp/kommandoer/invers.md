---
kommando: Invers
---

## Svaret

Med en matrise gir Invers den inverse matrisen med eksakte brøker. Matrisen ganger den inverse er identitetsmatrisen.

Med en funksjon, som `Invers(f)` eller `Invers(2x + 3)`, gir Invers den omvendte funksjonen. Den er definert på verdimengden til funksjonen, og verdimengden kommer fra definisjonsmengden du har gitt funksjonen: `f(x) := x^2, 0 <= x <= 1` gir `sqrt(x), 0 <= x <= 1`. Med en åpen ende, som `f(x) := x^2, 0 < x <= 1`, er verdien i den enden heller ikke med: svaret er `sqrt(x), 0 < x <= 1`. `g(x) := Invers(f)` lager den omvendte funksjonen som en ny funksjon.

## Begrensninger

- Matrisen må være kvadratisk og ha tall, heltall eller brøker, som elementer. Bokstaver gir en melding.
- En singulær matrise, med determinant 0, har ingen invers og gir en melding.
- Matrisen kan ha høyst 20 rader og 20 kolonner.
- Funksjonen må ha én variabel. Er den ikke én-til-én, som `x^2` på hele tallinja, gir raden en melding.
- Kan ikke Setika avgjøre sikkert om funksjonen har en omvendt funksjon, gir raden en melding i stedet for et svar.

## Se også

- [Determinant](kommando:Determinant): sjekker om matrisen er singulær.
- [Løs](kommando:Løs): løser et lineært system direkte, eller `f(x) = y` for x.
