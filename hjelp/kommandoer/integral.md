---
kommando: Integral
---

## Svaret

Uten grenser gir Integral én antiderivert, uten konstant, for eksempel $x^3$ for $3x^2$. Med grenser gir den det bestemte integralet. Finnes ingen antiderivert med metodene Setika har, regnes et bestemt integral numerisk og står med ≈.

## Begrensninger

- Det bestemte integralet er ikke det samme som arealet. Deler av grafen under x-aksen teller negativt: `Integral(x^2 - 4; x, 0, 3)` gir $-3$. Arealet mellom grafen og x-aksen er `Integral(abs(x^2 - 4); x, 0, 3)`.
- Grensene kan være `inf` eller `-inf`. Har funksjonen en vertikal asymptote i intervallet eller i et endepunkt, er integralet uegentlig. Konvergerer det, regner Integral det ut: `Integral(1/sqrt(x); x, 0, 1)` gir $2$. Divergerer det, eller kan Setika ikke avgjøre det, gir Integral en feilmelding.
- Har funksjonen en avgrenset definisjonsmengde, må intervallet mellom grensene ligge i den. Med `f(x) := 2x, 0 <= x <= 1` gir `Integral(f; 0, 1)` $1$, og `Integral(f; 0, 2)` gir en feilmelding. Er en grense en bokstav, får svaret definisjonsmengden som grenser for bokstaven: `A(t) := Integral(f; 0, t)` gir $A(t) = t^2$ med $0 \le t \le 1$, og `A(2)` gir en feilmelding. Kan Setika ikke avgjøre om intervallet ligger i definisjonsmengden, gir Integral en feilmelding som sier det.
- Er en grense en bokstav, og funksjonen har en vertikal asymptote der integralet divergerer, gjelder svaret bare på den siden av asymptoten der integralet starter: `Integral(1/x^2; x, 1, a)` gir $\frac{a - 1}{a}$ når $a > 0$. Er begge grensene bokstaver, og funksjonen har flere slike asymptoter, gir Integral en feilmelding.
- Funksjoner gitt ved navn integreres i samme variabel, også når de er definert med ulike bokstaver: med `f(x) := x` og `g(t) := t` gir `Integral(f - g; 0, 1)` $0$.
- Uten grenser og uten antiderivert gir Integral en feilmelding.
- Grensene står etter semikolon: `Integral(x^2; 0, 3)` eller `Integral(x^2; x, 0, 3)`.
- Utregninger med integralet holder seg der funksjonen er definert. `Integral(sqrt(x)^2)` gir $\frac{x^2}{2}$, men `Løs(Integral(sqrt(x)^2) = 1/2)` gir bare $x = 1$.

## Se også

- [Deriver](kommando:Deriver): gir den deriverte.
- [IntegralMellom](kommando:IntegralMellom): gir integralet av differansen mellom to funksjoner.
- [Trapesmetoden](kommando:Trapesmetoden): tilnærmer integralet med trapeser.
- [NedreTrappesum](kommando:NedreTrappesum): summen av rektangler under grafen.
