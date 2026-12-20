---
id: rekken-konvergerer-ikke
type: feilsøking
title: Rekken konvergerer ikke
summary: Hvorfor en uendelig rekke ikke får en sum, og hvordan du sjekker kvotienten.
commands: Rekke, GeometriskSum, Sum
errors: cas.geometricQuotient, cas.geometricOnlyBelowOne, cas.seriesDiverges
---

En uendelig rekke med ∞ som øvre grense har bare en sum når leddene blir små fort nok. Meldingen står i raden i stedet for et svar:

```cas
Rekke(2^k; k, 0, ∞)
Feil: En uendelig geometrisk rekke konvergerer bare når kvotienten er et tall mellom -1 og 1.
GeometriskSum(4, 1.5, ∞)
Feil: Den geometriske rekken konvergerer bare når |k| < 1.
```

**Årsak:** I en geometrisk rekke blir hvert ledd kvotienten ganger leddet før. Er kvotienten 1 eller større, eller -1 eller mindre, blir leddene ikke mindre, og delsummene nærmer seg ikke ett bestemt tall. De kan vokse uten grense, eller veksle, som $1 - 1 + 1 - \ldots$ med kvotient $-1$. Rekken har da ingen sum.

**Gjør dette:** Sjekk kvotienten. Står det et tall som $\frac{3}{2}$ der du mente $\frac{2}{3}$, rett det. Med en kvotient mellom -1 og 1 får rekken en sum:

```cas
GeometriskSum(4, 0.5, ∞)
= 8
Rekke((1/2)^k; k, 0, ∞)
= 2
```

Hvis oppgaven spør etter summen av et bestemt antall ledd, skriv antallet i stedet for ∞: `GeometriskSum(4, 1.5, 10)`.

## Når rekken ikke er geometrisk

For andre rekker sier meldingen at rekken ikke konvergerer, eller at Setika ikke kan summere den:

```cas
Rekke(1/k; k, 1, ∞)
Feil: Rekken konvergerer ikke, eller kan ikke summeres.
```

Meldingen skiller ikke mellom de to. Summen av $\frac{1}{k}$ vokser uten grense, men andre rekker med samme melding kan ha en sum som Setika ikke finner. Regn ut summen av mange ledd med [Sum](kommando:Sum) for å se hvordan den utvikler seg.
