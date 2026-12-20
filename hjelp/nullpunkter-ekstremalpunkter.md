---
id: nullpunkter-ekstremalpunkter
type: veiledning
title: Finn nullpunkter og ekstremalpunkter
summary: Finn nullpunktene, toppunktene og bunnpunktene til en funksjon, med verktøyene i Graf eller med kommandoer i CAS.
commands: Nullpunkt, Ekstremalpunkt, Toppunkt, Bunnpunkt, Vendepunkt
---

Du finner nullpunktene og ekstremalpunktene til $f(x) = x^3 - 3x$ og får dem tegnet som punkter i **Grafikk**.

1. Definer funksjonen i CAS. Grafen tegnes.

   ```cas
   f(x) := x^3 - 3x
   → f(x) = x^3 - 3*x
   ```

2. Velg **Nullpunkter** i **Graf**, og klikk grafen hvis det står «Velg en funksjon». Raden `Nullpunkt(f)` kommer i CAS. Først står x-verdiene, så punktene. Et punkt med irrasjonal koordinat står både eksakt og som desimaltall.

   ```cas
   f(x) := x^3 - 3x
   → f(x) = x^3 - 3*x
   Nullpunkt(f)
   → x = -sqrt(3) ∨ x = 0 ∨ x = sqrt(3)
   → A = (-sqrt(3), 0)
   ≈ A = (-1.732050808, 0)
   → B = (0, 0)
   → C = (sqrt(3), 0)
   ≈ C = (1.732050808, 0)
   ```

3. Velg **Ekstremalpunkt** i **Graf**. Svaret sier hvilket punkt som er toppunkt og hvilket som er bunnpunkt, og punktene tegnes.

   ```cas
   f(x) := x^3 - 3x
   → f(x) = x^3 - 3*x
   Ekstremalpunkt(f)
   → {Toppunkt = (-1, 2), Bunnpunkt = (1, -2)}
   → A = (-1, 2)
   → B = (1, -2)
   ```

Vil du bare ha én sort, skriv `Toppunkt(f)` eller `Bunnpunkt(f)`. De gir en liste uten å tegne punkter:

```cas
f(x) := x^3 - 3x
→ f(x) = x^3 - 3*x
Toppunkt(f)
= {(-1, 2)}
Bunnpunkt(f)
= {(1, -2)}
```

**Vendepunkt** i **Graf** finner vendepunktene, også terrassepunkter.

Har funksjonen en definisjonsmengde, gjelder svaret bare der. Se [Tegn en graf med definisjonsmengde](graf-definisjonsmengde.md).
