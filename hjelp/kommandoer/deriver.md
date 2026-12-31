---
kommando: Deriver
---

## Svaret

Gir den deriverte som et uttrykk, med =. Uten variabel deriveres det med hensyn på $x$, eller på den eneste variabelen i uttrykket. Med en variabel etter semikolon deriveres det med hensyn på den, og et tall etter variabelen gir den deriverte av den ordenen: `Deriver(sin(t)^2; t, 2)` er den andrederiverte.

## Begrensninger

- For en funksjon du har definert, gir også `f'(x)` den deriverte og `f'(2)` verdien av den i $x = 2$.
- Et navn alene som ikke er definert, gir «Ukjent navn»: `Deriver(a)` vet ikke hva $a$ er. Skriv `Deriver(a; a)` for å derivere med hensyn på $a$.
- Funksjoner gitt ved navn deriveres i samme variabel, også når de er definert med ulike bokstaver: med `f(x) := x` og `g(t) := t` gir `Deriver(f - g)` $0$.
- Svaret sier ikke hvor den deriverte ikke finnes. `Deriver(abs(x))` gir $\frac{x}{|x|}$, som ikke er definert for $x = 0$.
- Utregninger med den deriverte holder seg der funksjonen er definert. Med `f(x) := ln(x)` gir `f'(x)` $\frac{1}{x}$, men `f'(-1)` gir «Ikke definert for x = -1». Det gjelder også når raden bare er `Deriver(ln(x))` og hentes med `$1`.

## Se også

- [Integral](kommando:Integral): finner en antiderivert.
- [Ekstremalpunkt](kommando:Ekstremalpunkt): finner topp- og bunnpunktene, der den deriverte er null.
- [Tangent](kommando:Tangent): gir tangenten i en x-verdi.
