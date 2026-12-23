---
id: eksponentiallikning
type: veiledning
title: Løs en eksponentiallikning i CAS
summary: Løs en likning der den ukjente står i eksponenten, med Løs.
commands: Løs
errors: cas.noSolutionTryInterval
---

Du trenger en oppgave der **CAS** er åpent.

1. Skriv likningen inne i `Løs( )` i en tom rad. Skriv `^` foran eksponenten, og sett eksponenten i parentes hvis den er mer enn ett siffer eller én bokstav: `3^(14)`, `e^(0.2x)`.
2. Trykk `Enter`.

**Svar:** Går svaret opp, er det eksakt:

```cas
Løs(3^x = 81)
→ x = 4
```

Ellers får du det eksakte svaret med logaritmer og et desimaltall under:

```cas
Løs(2^x = 10)
→ x = ln(10)/ln(2)
≈ x = 3.322
```

Står det desimaltall i likningen, er svaret et desimaltall:

```cas
Løs(2000*1.05^x = 3000)
≈ x = 8.31
```

## Når Løs ikke finner noen løsning

Noen likninger kan ikke løses eksakt. Da leter Setika numerisk, og finner det ingen løsning, ber meldingen deg om et intervall:

```cas
Løs(e^x = x)
Feil: Fant ingen løsning i intervallet [-1000000, 1000000] (numerisk søk – beviser ikke at det ikke finnes løsninger). Prøv et intervall: Løs(likning, a <= x <= b).
```

Se på grafen for å finne et intervall der løsningen ligger. Se også [Løs finner ingen løsning](los-feil.md).
