---
kommando: UtvalgStandardavvik
---

## Svaret

Gir standardavviket til tallene som et utvalg: kvadratroten av variansen, der summen av kvadratavvikene deles på $n - 1$. Med hele tall og brøker er svaret eksakt. Med desimaltall står det med ≈.

## Begrensninger

- Tallene kan stå i en liste, `UtvalgStandardavvik({3, 5, 10})`, eller etter hverandre med komma, `UtvalgStandardavvik(3, 5, 10)`. I **Regneark** tar den et område, og der gir `STDAV`, `STDEV`, `STDAV.S` og `STDEV.S` det samme, som i Excel.
- Med to lister, verdiene og frekvensene, regnes hver verdi med så mange ganger frekvensen sier: `UtvalgStandardavvik({1, 2, 3}, {2, 3, 1})`.
- Med bare ett tall gir den en feilmelding.

## Se også

- [Standardavvik](kommando:Standardavvik): standardavviket til en hel populasjon, der det deles på $n$.
- [VariansUtvalg](kommando:VariansUtvalg): variansen til et utvalg.
