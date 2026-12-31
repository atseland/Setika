---
id: skjaerer-ikke
type: feilsøking
title: Objektene skjærer ikke hverandre
summary: Hva meldingen betyr når Skjæring ikke finner noe punkt, og hva du kan gjøre.
commands: Skjæring
errors: row.noCrossing, row.noPoints
---

Meldingen kommer når Setika har vist at objektene ikke har noe felles punkt, enten du skriver kommandoen i en rad eller bruker verktøyet **Skjæringspunkt**:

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

## Når et numerisk søk ikke finner noe

Kan skjæringen ikke regnes ut eksakt, leter Setika numerisk i utsnittet av **Grafikk**. Finner søket ingen punkter, står en annen melding:

```cas
h(x) := cos(x) - x^2 - 2
→ h(x) = cos(x) - x^2 - 2
k(x) := 0
→ k(x) = 0
Skjæring(h, k)
Feil: Ingen svar: fant ingen skjæringspunkter i det synlige utsnittet (numerisk søk). Zoom ut.
```

**Årsak:** Søket fant ingen punkter der grafene er synlige. Det beviser ikke at grafene ikke møtes utenfor utsnittet.

**Gjør dette:** Zoom ut i **Grafikk** og prøv igjen, eller se etter skjæringspunkter på grafene.
