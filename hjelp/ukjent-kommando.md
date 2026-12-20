---
id: ukjent-kommando
type: feilsøking
title: Ukjent kommando
summary: Hva meldingen «Ukjent kommando» betyr, og hvordan du retter den.
errors: cas.unknownCommand, cas.unknownCommandNear
---

Meldingen står i raden i stedet for et svar:

```cas
Lsø(x^2 = 4)
Feil: Ukjent kommando «Lsø».
```

**Årsak:** Setika kjenner ikke navnet foran parentesen som en kommando. Ofte er navnet skrevet feil, eller det er et navn fra et annet program.

Er navnet én skrivefeil unna en kommando Setika kjenner, foreslår meldingen den:

```cas
Faktorisr(x^2 - 9)
Feil: Ukjent kommando «Faktorisr». Mente du Faktoriser?
```

**Gjør dette:** Rett navnet, og trykk `Enter` igjen. Hvis du ikke vet hva kommandoen heter, åpne **Kommandohjelp** med `F1` og søk etter navnet eller det du vil gjøre.

```cas
Løs(x^2 = 4)
→ x = -2 ∨ x = 2
```
