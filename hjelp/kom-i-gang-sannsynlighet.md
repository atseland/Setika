---
id: kom-i-gang-sannsynlighet
type: kom-i-gang
title: Kom i gang med sannsynlighet
summary: Finn en binomisk sannsynlighet i panelet Sannsynlighet og regn den samme i CAS.
commands: Binomisk
---

Målet er å finne sannsynligheten for å få minst 6 riktige på en prøve med 12 spørsmål når du gjetter, og hvert spørsmål har 4 svaralternativer. Antall riktige X er binomisk fordelt med $n = 12$ og $p = 0.25$.

## Velg fordelingen

1. Velg **Sannsynlighet** i toppfeltet. Panelet åpner med binomisk fordeling.
2. Skriv 12 i feltet `n` og 0.25 i feltet `p`. Trykk `Enter` etter hvert felt.

Feltene tar også tall fra **CAS**: har du raden `k := 12`, kan du skrive `k` i feltet `n`. Endrer du raden, regnes svaret ut på nytt.

**Svar:** Grafen viser en stolpe for hvert antall riktige fra 0 til 12. Den høyeste stolpen står ved 3.

## Velg intervallet

1. Velg `P(X ≥ a)`.
2. Skriv 6 i feltet for a inne i formelen.

**Svar:** Formelen viser $P(X \ge 6)$, omtrent 0.054, og grafen markerer stolpene fra 6 og oppover. Det er omtrent 5 % sjanse for minst 6 riktige.

## Det samme i CAS

Under grafen står kommandoen etter **I CAS:**. **Kopier kommandoen** kopierer den, så du kan lime den inn i en rad i **CAS**. Du kan også skrive den selv:

```cas
1 - Binomisk(12, 0.25, 5, sann)
≈ 0.054
```

`Binomisk(12, 0.25, 5, sann)` er $P(X \le 5)$, og $P(X \ge 6)$ er det som er igjen.

## Det du har laget

Du har funnet en sannsynlighet i panelet og regnet den samme i CAS. **Sett inn i besvarelsen** legger grafen inn i besvarelsen som et bilde.

Prøv dette: velg `P(a ≤ X ≤ b)` og skriv 3 i begge grensene for sannsynligheten for nøyaktig 3 riktige. Mer om fordelingen står i [Regn ut binomiske sannsynligheter](binomisk-fordeling.md).
