---
id: graf-definisjonsmengde
type: veiledning
title: Tegn en graf med definisjonsmengde
summary: Gi en funksjon en definisjonsmengde, så tegnes grafen bare der, og nullpunkter og ekstremalpunkter gjelder bare der.
commands: Nullpunkt, Ekstremalpunkt
errors: cas.undefinedAt
---

Du tegner $f(x) = x^2 - 4x$ bare for $0 \le x \le 5$.

1. Skriv definisjonsmengden etter et komma i funksjonsraden:

   ```cas
   f(x) := x^2 - 4x, 0 <= x <= 5
   → f(x) = x^2 - 4*x, 0 <= x <= 5
   ```

   Skriv intervallet med `<`, `<=`, `>` og `>=`. Skrivemåten `x ∈ [0, 5]` gir en feilmelding som viser ulikheten: «Skriv 0 <= x <= 5.». Du kan også høyreklikke en funksjonsrad og velge **Definisjonsmengde …**; på tastaturet åpner `Shift+F10` den samme menyen. Da står malen sist i raden, og du fyller inn grensene.

2. Grafen tegnes bare mellom grensene. Utenfor er funksjonen ikke definert:

   ```cas
   f(6)
   Feil: Ikke definert for x = 6.
   ```

3. Nullpunktene og ekstremalpunktene gjelder bare i definisjonsmengden:

   ```cas
   Nullpunkt(f)
   → x = 0 ∨ x = 4
   → A = (0, 0)
   → B = (4, 0)
   Ekstremalpunkt(f)
   → {Bunnpunkt = (2, -4)}
   → C = (2, -4)
   Merknad: Funnet numerisk. Det kan finnes flere punkter; sjekk med grafen.
   ```

Med en definisjonsmengde leter `Ekstremalpunkt` numerisk. Sjekk svaret mot grafen, slik merknaden sier. Endepunktene i definisjonsmengden regnes ikke som ekstremalpunkter her.

Hva definisjonsmengden endrer, også i Maks og Min, står i [Definisjonsmengde](definisjonsmengde.md).
