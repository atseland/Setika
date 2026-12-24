---
kommando: Standardavvik
---

## Svaret

Gir standardavviket til tallene som en hel populasjon: kvadratroten av variansen, der summen av kvadratavvikene deles på $n$. Med hele tall og brøker er svaret eksakt, for eksempel $\sqrt{5}$. Med desimaltall står det med ≈.

## Begrensninger

- Tallene kan stå i en liste, `Standardavvik({3, 5, 10})`, eller etter hverandre med komma, `Standardavvik(3, 5, 10)`. I **Regneark** tar den et område. Der deler Excel-navnene `STDAV` og `STDEV` på $n - 1$, som i Excel; `STDAV.P` og `STDEV.P` deler på $n$.
- `Stdav` i CAS og `STDAV` i **Regneark** gir derfor ulike tall for de samme dataene.
- Med to lister, verdiene og frekvensene, regnes hver verdi med så mange ganger frekvensen sier: `Standardavvik({1, 2, 3}, {2, 3, 1})`.

## Se også

- [UtvalgStandardavvik](kommando:UtvalgStandardavvik): standardavviket til et utvalg, der det deles på $n - 1$.
- [Varians](kommando:Varians): variansen, kvadratet av standardavviket.
