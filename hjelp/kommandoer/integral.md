---
kommando: Integral
---

## Svaret

Uten grenser gir Integral én antiderivert, uten konstant, for eksempel $x^3$ for $3x^2$. Med grenser gir den det bestemte integralet. Finnes ingen antiderivert med metodene Setika har, regnes et bestemt integral numerisk og står med ≈.

## Begrensninger

- Det bestemte integralet er ikke det samme som arealet. Deler av grafen under x-aksen teller negativt: `Integral(x^2 - 4; x, 0, 3)` gir $-3$. Arealet mellom grafen og x-aksen er `Integral(abs(x^2 - 4); x, 0, 3)`.
- Grensene kan være `inf` eller `-inf`. Har funksjonen en vertikal asymptote i intervallet eller i et endepunkt, er integralet uegentlig. Konvergerer det, regner Integral det ut: `Integral(1/sqrt(x); x, 0, 1)` gir $2$. Divergerer det, eller kan Setika ikke avgjøre det, gir Integral en feilmelding.
- Uten grenser og uten antiderivert gir Integral en feilmelding.
- Grensene står etter semikolon: `Integral(x^2; 0, 3)` eller `Integral(x^2; x, 0, 3)`.

## Se også

- [Deriver](kommando:Deriver): gir den deriverte.
- [IntegralMellom](kommando:IntegralMellom): gir integralet av differansen mellom to funksjoner.
- [Trapesmetoden](kommando:Trapesmetoden): tilnærmer integralet med trapeser.
- [NedreTrappesum](kommando:NedreTrappesum): summen av rektangler under grafen.
