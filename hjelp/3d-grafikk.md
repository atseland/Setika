---
id: 3d-grafikk
type: kom-i-gang
title: Kom i gang med 3D-grafikk
summary: Lag punkter, en vektor og et plan i rommet, og regn med dem i CAS.
flate: 3d
commands: Plan, Vektor, Avstand
---

Velg fanen **3D** øverst i vinduet. Da står **CAS** til venstre og **3D-grafikk** til høyre. Det du skriver i CAS, tegnes i rommet.

1. Skriv tre punkter, ett i hver rad. Et punkt i rommet har tre koordinater:

   ```cas
   A = (1, 0, 0)
   → A = (1, 0, 0)
   B = (0, 2, 0)
   → B = (0, 2, 0)
   C = (0, 0, 3)
   → C = (0, 0, 3)
   Plan(A, B, C)
   → plan1: 6x + 3y + 2z = 6
   ```
