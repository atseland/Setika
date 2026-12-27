---
kommando: Vendepunkt
---

## Svaret

Gir mengden av vendepunkter som koordinatpar, også terrassepunktene. For en funksjon du har definert, lager Vendepunkt også punktene i **Grafikk**. Har funksjonen ingen, er svaret $\{\}$, som for $x^4$: den andrederiverte er null i 0, men skifter ikke fortegn.

## Begrensninger

- Er svaret funnet ved et numerisk søk, står det en merknad om at det kan finnes flere punkter. Da kan også $\{\}$ bety at søket ikke fant noen.
- Har funksjonen uendelig mange vendepunkter, som $\sin(x)$, gir Vendepunkt en feilmelding. Gi funksjonen en definisjonsmengde, for eksempel `f(x) := sin(x), 0 <= x <= 7`.
- Med et navn foran, `V = Vendepunkt(f)`, er `V` det første punktet fra venstre, og står på egen linje under mengden. De andre punktene får egne navn.

## Se også

- [Terrassepunkt](kommando:Terrassepunkt): bare vendepunktene der den deriverte er null.
- [Ekstremalpunkt](kommando:Ekstremalpunkt): topp- og bunnpunktene.
