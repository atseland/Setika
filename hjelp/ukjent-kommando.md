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

Finner Setika én kommando med et navn som ligner, eller som navnet begynner med, kan meldingen foreslå den:

```cas
Faktorisr(x^2 - 9)
Feil: Ukjent kommando «Faktorisr». Mente du Faktoriser?
```

```cas
Nullpunkter(x^2 - 9)
Feil: Ukjent kommando «Nullpunkter». Mente du Nullpunkt?
```

**Gjør dette:** Rett navnet, og trykk `Enter` igjen. Hvis du ikke vet hva kommandoen heter, åpne **Kommandohjelp** med `F1` og søk etter navnet eller det du vil gjøre. Sider i Brukerhjelpen som har ordet, står under **Se også i brukerhjelpen**, under treffene.

```cas
Løs(x^2 = 4)
→ x = -2 ∨ x = 2
```
