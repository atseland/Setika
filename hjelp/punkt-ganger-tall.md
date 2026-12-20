---
id: punkt-ganger-tall
type: feilsøking
title: Et tall ganger et punkt i rommet
summary: Feilmeldingen når en retning i rommet skrives med vanlige parenteser.
flate: 3d
commands: Linje, Vektor
errors: space.pointTimesNumber
---

I **3D-grafikk** er `(1, 2, 3)` et punkt. Et tall ganger et punkt gir en feil:

```cas
2 (1, 2, 3)
Feil: Et tall ganger et punkt gir ikke mening. Skriv retningen som en vektor med klammer, for eksempel [2, 0, 1].
```

**Årsak:** En retning eller en vektor er skrevet med vanlige parenteser, ofte i en parameterframstilling.

**Gjør dette:** Skriv vektoren med hakeparenteser:

```cas
A = (1, 2, 3)
→ A = (1, 2, 3)
A + 2 [1, 0, 1]
→ B = (3, 2, 5)
2 [1, 2, 3]
→ u = [2, 4, 6]
```

Se [Vektorer, linjer og plan i rommet](vektorer-rommet.md).
