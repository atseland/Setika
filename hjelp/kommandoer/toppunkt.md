---
kommando: Toppunkt
---

## Svaret

For en funksjon du har definert, gir Toppunkt de lokale toppunktene, ett per linje med navn, og lager dem i **Grafikk**. For et uttrykk gir den mengden av dem som koordinatpar, for eksempel $\{(-1, 2)\}$. Har funksjonen ingen, er svaret $\{\}$.

## Begrensninger

- Er svaret funnet ved et numerisk søk, står det en merknad om at det kan finnes flere punkter. Da kan også $\{\}$ bety at søket ikke fant noen.
- Bare punkter i det indre av definisjonsmengden er med. Bruk Maks for å ta med et lukket endepunkt.
- Med et navn foran, `T = Toppunkt(f)`, er `T` det første punktet fra venstre når funksjonen er definert (`f(x) := …`) og har endelig mange slike punkter. De andre punktene får egne navn. Med et nummer velger du ett: `T = Toppunkt(f, 2)` er det andre fra venstre.

## Se også

- [Bunnpunkt](kommando:Bunnpunkt): de lokale bunnpunktene.
- [Ekstremalpunkt](kommando:Ekstremalpunkt): både topp- og bunnpunkter, og punktene i Grafikk.
- [Maks](kommando:Maks): største verdi, også i et endepunkt.
