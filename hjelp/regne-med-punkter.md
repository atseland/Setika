---
id: regne-med-punkter
type: feilsøking
title: Punkter kan ikke legges sammen
summary: Feilene når du regner med punkter som om de var vektorer.
commands: Vektor
errors: cas.pointSum, cas.pointDifference, cas.pointDifferenceGeneral, cas.pointProduct
---

En av disse meldingene står i raden i stedet for et svar:

```cas
A = (1, 2)
→ A = (1, 2)
B = (3, 5)
→ B = (3, 5)
A + B
Feil: To punkter kan ikke legges sammen.
B - A
Feil: Skriv Vektor(A, B).
A - (1, 1)
Feil: Bruk Vektor med startpunkt og sluttpunkt.
2A
Feil: Bruk Vektor(A) for å regne med posisjonsvektoren.
```

**Årsak:** Et punkt er en plassering, ikke en vektor. Setika regner ikke med punkter som om de var vektorer.

**Gjør dette:** Lag en vektor med Vektor, og regn med den. `Vektor(A, B)` er vektoren fra A til B:

```cas
A = (1, 2)
→ A = (1, 2)
B = (3, 5)
→ B = (3, 5)
Vektor(A, B)
→ u = [2, 3]
```

Alle skrivemåtene står i [kommandooppslaget for Vektor](kommando:Vektor).
