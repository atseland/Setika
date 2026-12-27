---
id: nullpunkter-ekstremalpunkter
type: veiledning
title: Finn nullpunkter og ekstremalpunkter med verktøyene i Graf
summary: Finn nullpunktene, toppunktene og bunnpunktene til en funksjon med verktøyene i Graf, og få dem tegnet i Grafikk.
commands: Nullpunkt, Ekstremalpunkt, Vendepunkt
---

Du finner nullpunktene og ekstremalpunktene til $f(x) = x^3 - 3x$ og får dem tegnet som punkter i **Grafikk**.

1. Definer funksjonen i CAS. Grafen tegnes.

   ```cas
   f(x) := x^3 - 3x
   → f(x) = x^3 - 3*x
   ```

2. Velg **Nullpunkter** i **Graf**, og klikk grafen hvis det står «Velg en funksjon». Raden `Nullpunkt(f)` kommer i CAS. Den viser ett punkt per nullpunkt. Her finner Setika nullpunktene eksakt; knappen til høyre i raden bytter punktene til desimaltall. Finnes nullpunktene bare ved et numerisk søk, står de med en merknad om at det kan finnes flere, og med ≈ når de er avrundet.

   ```cas
   Nullpunkt(f)
   → A = (-sqrt(3), 0)
   → B = (0, 0)
   → C = (sqrt(3), 0)
   ```

3. Velg **Ekstremalpunkt** i **Graf**. Svaret sier hvilket punkt som er toppunkt og hvilket som er bunnpunkt, og punktene tegnes. De heter D og E, fordi A, B og C er i bruk.

   ```cas
   Ekstremalpunkt(f)
   → {Toppunkt = (-1, 2), Bunnpunkt = (1, -2)}
   → D = (-1, 2)
   → E = (1, -2)
   ```

**Vendepunkt** i **Graf** finner vendepunktene, også terrassepunkter.

Hvordan du finner de samme punktene med kommandoer i CAS, også bare toppunktene eller bunnpunktene, står i [Finn topp-, bunn- og vendepunkter med CAS](ekstremalpunkter.md). Har funksjonen en definisjonsmengde, gjelder svaret bare der. Se [Tegn en graf med definisjonsmengde](graf-definisjonsmengde.md).
