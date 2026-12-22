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

2. Regn med punktene. Vektoren fra $A$ til $B$ og lengden av den:

   ```cas
   Vektor(A, B)
   → u = [-1, 2, 0]
   Avstand(A, B)
   = sqrt(5)
   ```

## Verktøyene i 3D-grafikk

Over 3D-grafikk står verktøygruppene **Flytt**, **Punkt**, **Linje**, **Vektor**, **Plan**, **Legeme** og **Mål**, med hurtigtastene `1` til `7`. Er vinduet smalere enn 1024 px, eller får ikke hele verktøylinja plass på én rad, er gruppene mellom **Flytt** og **Mål** samlet i **Konstruer**, med hver gruppe som en overskrift i menyen. Hurtigtastene virker likt.

- **Punkt**: **Punkt**, **Skjæringspunkt**.
- **Linje**: **Linje**.
- **Vektor**: **Kryssprodukt**, **Gjør om til punkt/vektor**.
- **Plan**: **Plan gjennom 3 punkter**.
- **Legeme**: **Kule**, **Prisme**, **Pyramide**.
- **Mål**: **Avstand**, **Volum**.

Et legeme viser volumet i CAS-raden:

```cas
M = (0, 0, 0)
→ M = (0, 0, 0)
Kube(M, 2)
→ figur1 = 8
```

En flate skrives som en likning i $z$:

```cas
z = x^2 + y^2
→ flate1: z = x^2 + y^2
```

Skriver du `z(x, y) := x^2 + y^2`, viser raden en feil, fordi $z$ er en koordinat og ikke kan være et navn. Under feilen står en knapp med flaten, `z = x^2 + y^2`. Velg den, så skrives raden om.

Veiledningen [Vektorer, linjer og plan i rommet](vektorer-rommet.md) viser mer.
