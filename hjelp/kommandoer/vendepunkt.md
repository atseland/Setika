---
kommando: Vendepunkt
---

## Svaret

Gir mengden av vendepunkter som koordinatpar, også terrassepunktene. Har funksjonen ingen, er svaret $\{\}$, som for $x^4$: den andrederiverte er null i 0, men skifter ikke fortegn.

## Begrensninger

- Er svaret funnet ved et numerisk søk, står det en merknad om at det kan finnes flere punkter. Da kan også $\{\}$ bety at søket ikke fant noen.
- Har funksjonen uendelig mange vendepunkter, som $\sin(x)$, gir Vendepunkt en feilmelding. Gi funksjonen en definisjonsmengde, for eksempel `f(x) := sin(x), 0 <= x <= 7`.

## Se også

- [Terrassepunkt](kommando:Terrassepunkt): bare vendepunktene der den deriverte er null.
- [Ekstremalpunkt](kommando:Ekstremalpunkt): topp- og bunnpunktene.
