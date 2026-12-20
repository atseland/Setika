---
id: skjaerer-ikke
type: feilsøking
title: Objektene skjærer ikke hverandre
summary: Hva meldingen betyr når Skjæring ikke finner noe punkt, og hva du kan gjøre.
commands: Skjæring
errors: row.noCrossing
---

Meldingen står i raden når Skjæring ikke finner noe punkt der objektene møtes:

```cas
f(x) := x^2 + 1
→ f(x) = x^2 + 1
g(x) := x - 3
→ g(x) = x - 3
Skjæring(f, g)
Feil: Objektene skjærer ikke hverandre.
```

**Årsak:** Grafene har ingen felles punkter. Her ligger parabelen over linjen for alle x.

**Gjør dette:** Se på grafene i **Grafikk**, og sjekk at funksjonene er skrevet slik du mente. Møtes de ikke, har oppgaven ingen skjæringspunkter.
