---
kommando: Løs
---

## Svaret

Gir løsningene som likninger med ∨ («eller») mellom, for eksempel $x = 2 \lor x = 3$. Et system gir én verdi per ukjent, og en ulikhet gir intervallene med ∨ mellom, for eksempel $x \le -2 \lor x \ge 2$. Avhenger løsningen av et vilkår på bokstavene, for eksempel at en koeffisient ikke er null, deles svaret i tilfeller med vilkåret etter «når». Ellers står svaret uten tilfeller. Uten reelle løsninger er svaret den tomme mengden $\{\}$. Har likningen komplekse løsninger, viser merknaden dem; er de for lange til å stå der, viser merknaden til KLøs. Løsninger funnet numerisk står med ≈.

## Begrensninger

- Løs gir bare reelle løsninger. Bruk [KLøs](kommando:KLøs) for de komplekse.
- Et numerisk søk som ikke finner noe, beviser ikke at likningen mangler løsninger. Når svaret står med ≈, kan det finnes flere løsninger enn dem som vises; sjekk med grafen.
- Har likningen flere bokstaver, skrives de ukjente etter semikolon: `Løs(a x + 2 = 8; x)`.
- Funksjoner gitt ved navn løses i én felles variabel, også når de er skrevet med ulike bokstaver: med `f(x) := x^2` og `g(t) := 2t + 3` gir `Løs(f = g)` $x = -1 \lor x = 3$.
- En antakelse om en annen bokstav enn den ukjente må si noe om fortegnet, som `v > 0` eller `a != 0`. Andre antakelser kan ikke brukes.
- Et vilkår på den ukjente, som `0 <= x <= 2π`, avgrenser svaret. I et likningssystem kan vilkåret gjelde alle bokstavene: `Løs({x + y = 5, x*y = 6}, x > y)` gir $x = 3, y = 2$. En funksjon med definisjonsmengde løses bare i mengden. Med et intervall må alle løsningene i intervallet kunne telles opp; med over 1000 løsninger gir Løs en melding i stedet for en avkortet liste.
- En matrise leses som totalmatrisen til et lineært system. Matriser med bokstaver eller irrasjonale tall kan ikke løses. Totalmatrisen kan ha høyst 20 rader og 20 kolonner, altså høyst 19 ukjente.
- Svaret på en Løs er alternativer også når det hentes med navn eller `$1`: med `u := Løs(x^2 = 4)` gir `Løs(u og x > 0; x)` $x = 2$. En liste du skriver selv, som `{x > 1, x < 5}`, er et likningssett der alt skal gjelde samtidig. Løsninger med «$k \in \mathbb{Z}$» kan ikke løses videre.
- Løs virker i **CAS** og **Kalkulator**, ikke i **Regneark**.

## Se også

- [KLøs](kommando:KLøs): gir også de komplekse løsningene.
- [Nullpunkt](kommando:Nullpunkt): finner x-verdiene der en funksjon er null.
- [LøsODE](kommando:LøsODE): løser differensiallikninger.
