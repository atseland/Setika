---
kommando: Bunnpunkt
---

## Svaret

For en funksjon du har definert, gir Bunnpunkt de lokale bunnpunktene, ett per linje med navn, og lager dem i **Grafikk**. For et uttrykk gir den mengden av dem som koordinatpar, for eksempel $\{(1, -2)\}$. Har funksjonen ingen, er svaret $\{\}$.

## Begrensninger

- Er svaret funnet ved et numerisk søk, står det en merknad om at det kan finnes flere punkter. Da kan også $\{\}$ bety at søket ikke fant noen.
- Bare punkter i det indre av definisjonsmengden er med. Bruk Min for å ta med et lukket endepunkt.
- Med et navn foran, `B = Bunnpunkt(f)`, er `B` det første punktet fra venstre når funksjonen er definert (`f(x) := …`) og har endelig mange slike punkter. De andre punktene får egne navn. Med et nummer velger du ett: `B = Bunnpunkt(f, 2)` er det andre fra venstre.

## Se også

- [Toppunkt](kommando:Toppunkt): de lokale toppunktene.
- [Ekstremalpunkt](kommando:Ekstremalpunkt): både topp- og bunnpunkter, og punktene i Grafikk.
- [Min](kommando:Min): minste verdi, også i et endepunkt.
