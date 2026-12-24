---
kommando: Varians
---

## Svaret

Gir variansen til tallene som en hel populasjon: summen av kvadratavvikene fra gjennomsnittet delt på $n$.

## Begrensninger

- Tallene kan stå i en liste, `Varians({3, 5, 10})`, eller etter hverandre med komma, `Varians(3, 5, 10)`. I **Regneark** tar den et område. Der deler Excel-navnene `VARIANS` og `VAR` på $n - 1$, som i Excel; `VARIANS.P` og `VAR.P` deler på $n$.
- `Varians` i CAS og `VARIANS` i **Regneark** gir derfor ulike tall for de samme dataene.
- Med to lister, verdiene og frekvensene, regnes hver verdi med så mange ganger frekvensen sier: `Varians({1, 2, 3}, {2, 3, 1})`.

## Se også

- [VariansUtvalg](kommando:VariansUtvalg): variansen til et utvalg, der det deles på $n - 1$.
- [Standardavvik](kommando:Standardavvik): kvadratroten av variansen.
