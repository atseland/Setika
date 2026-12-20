---
kommando: Løs
---

## Svaret

Gir løsningene som likninger med ∨ («eller») mellom, for eksempel $x = 2 \lor x = 3$. Et system gir én verdi per ukjent, og en ulikhet gir en mengde med intervaller. Avhenger løsningen av et vilkår på bokstavene, deles svaret i tilfeller med vilkåret etter «når»: `Løs(a x = 1; x)` gir $x = \frac{1}{a}$ når $a \neq 0$. Uten et slikt vilkår kommer svaret uten tilfeller, som $x = 3 - a$ for `Løs(x + a = 3; x)`. Uten reelle løsninger er svaret den tomme mengden $\{\}$. Har likningen komplekse løsninger, viser merknaden dem, eller ber deg bruke KLøs når de er for lange til å stå i merknaden. Løsninger funnet numerisk står med ≈.

## Begrensninger

- Løs gir bare reelle løsninger. Bruk [KLøs](kommando:KLøs) for de komplekse.
- Et numerisk søk som ikke finner noe, beviser ikke at likningen mangler løsninger. Når svaret står med ≈, kan det finnes flere løsninger enn dem som vises; sjekk med grafen.
- Har likningen flere bokstaver, skrives de ukjente etter semikolon: `Løs(a x + 2 = 8; x)`.
- En antakelse må si noe om fortegnet til en bokstav, som `v > 0` eller `a != 0`. Andre antakelser kan ikke brukes.
- Et intervall som `0 <= x <= 2π` avgrenser svaret. Da må alle løsningene i intervallet kunne telles opp; med over 1000 løsninger gir Løs en melding i stedet for en avkortet liste.
- En matrise leses som totalmatrisen til et lineært system. Matriser med bokstaver eller irrasjonale tall kan ikke løses. Totalmatrisen kan ha høyst 20 rader og 20 kolonner, altså høyst 19 ukjente.
- Løs virker i **CAS** og **Kalkulator**, ikke i **Regneark**.

## Se også

- [KLøs](kommando:KLøs): gir også de komplekse løsningene.
- [Nullpunkt](kommando:Nullpunkt): finner x-verdiene der en funksjon er null.
- [LøsODE](kommando:LøsODE): løser differensiallikninger.
