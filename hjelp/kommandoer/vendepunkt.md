---
kommando: Vendepunkt
---

## Svaret

For en funksjon du har definert, gir Vendepunkt vendepunktene, også terrassepunktene, ett per linje med navn, og lager dem i **Grafikk**. For et uttrykk gir den mengden av dem som koordinatpar. Har funksjonen ingen, er svaret $\{\}$, som for $x^4$: den andrederiverte er null i 0, men skifter ikke fortegn.

## Begrensninger

- Er svaret funnet ved et numerisk søk, står det en merknad om at det kan finnes flere punkter. Da kan også $\{\}$ bety at søket ikke fant noen.
- Har funksjonen uendelig mange vendepunkter, som $\sin(x)$, gir Vendepunkt en feilmelding. Gi funksjonen en definisjonsmengde, for eksempel `f(x) := sin(x), 0 <= x <= 7`.
- Med et navn foran, `V = Vendepunkt(f)`, er `V` det første punktet fra venstre når funksjonen er definert (`f(x) := …`) og har endelig mange slike punkter. De andre punktene får egne navn. Med et nummer velger du ett: `V = Vendepunkt(f, 2)` er det andre fra venstre.

## Se også

- [Terrassepunkt](kommando:Terrassepunkt): bare vendepunktene der den deriverte er null.
- [Ekstremalpunkt](kommando:Ekstremalpunkt): topp- og bunnpunktene.
