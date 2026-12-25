---
id: eksponentiallikning
type: veiledning
title: Løs en eksponentiallikning i CAS
summary: Løs en likning der den ukjente står i eksponenten, med Løs.
commands: Løs
errors: cas.noSolutionTryInterval
---

Du trenger en oppgave der **CAS** er åpent.

1. Skriv likningen inne i `Løs( )` i en tom rad. Skriv `^` foran eksponenten. Et tall blir i eksponenten (`3^14`, `2^1.5`). Er eksponenten mer enn et tall eller én bokstav, setter du den i parentes: `e^(0.2x)`. Etter `)` skriver du videre utenfor eksponenten. Hvis du trykker Backspace rett etter eksponenten, slettes det siste tegnet i den, og du skriver videre utenfor eksponenten. Skriver du `^` rett etter en eksponent, får du en eksponent inne i den: `2^3^4` er 2 opphøyd i $3^4$.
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
→ x ≈ 3.322
```

Står det desimaltall i likningen, er svaret et desimaltall:

```cas
Løs(2000*1.05^x = 3000)
→ x ≈ 8.31
```

## Når Løs ikke finner noen løsning

Noen likninger kan ikke løses eksakt. Da leter Setika numerisk, og finner det ingen løsning, ber meldingen deg om et intervall:

```cas
Løs(e^x = x)
Feil: Fant ingen løsning i intervallet [-1000000, 1000000] (numerisk søk – beviser ikke at det ikke finnes løsninger). Prøv et intervall: Løs(likning, a <= x <= b).
```

Se på grafen for å finne et intervall der løsningen ligger. Se også [Løs finner ingen løsning](los-feil.md).
