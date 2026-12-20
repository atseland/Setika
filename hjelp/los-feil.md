---
id: los-feil
type: feilsøking
title: Løs finner ingen løsning
summary: Feilene når Løs leter numerisk og ikke finner noen løsning.
commands: Løs
errors: cas.noSolutionTryInterval, cas.noSolutionInInterval
---

Meldingen står i raden i stedet for et svar:

```cas
Løs(e^x = x)
Feil: Fant ingen løsning i intervallet [-1000000, 1000000] (numerisk søk – beviser ikke at det ikke finnes løsninger). Prøv et intervall: Løs(likning, a <= x <= b).
```

**Årsak:** Likningen kan ikke løses eksakt, så Setika leter etter løsninger med tall. At søket ikke finner noen, beviser ikke at det ikke finnes noen.

**Gjør dette:** Tegn begge sidene som grafer, og se om de skjærer hverandre. Gjør de det, skriver du et intervall rundt skjæringspunktet:

```cas
Løs(e^x = x + 2, 0 <= x <= 3)
≈ x = 1.146
Merknad: Numerisk løsning. Det kan finnes flere; sjekk med grafen.
```

Finner Løs heller ingen løsning i intervallet, står intervallet i meldingen:

```cas
Løs(e^x = x, -10 <= x <= 10)
Feil: Fant ingen løsning i intervallet [-10, 10] (numerisk søk – beviser ikke at det ikke finnes løsninger).
```
