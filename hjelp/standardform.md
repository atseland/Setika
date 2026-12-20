---
id: standardform
type: veiledning
title: Skriv tall på standardform
summary: Gjør om et tall til standardform med Standardform, og skriv tall på standardform med e.
commands: Standardform
---

Du trenger en oppgave der **CAS** er åpent.

1. Skriv tallet inne i `Standardform( )` i en tom rad.
2. Trykk `Enter`.

**Svar:**

```cas
Standardform(4500000)
= 4.5*10^6
Standardform(0.000023)
= 2.3*10^-5
```

Hvis du vil runde av, skriver du antall gjeldende siffer etter et semikolon. Svaret er da tilnærmet:

```cas
Standardform(123456; 3)
≈ 1.23*10^5
```

## Skriv et tall på standardform

Skriv `e` mellom tallet og eksponenten, uten mellomrom: `2.3e-5` betyr $2.3 \cdot 10^{-5}$.

```cas
2.3e-5
= 2.3*10^-5
3e8*2e3
= 600000000000
```

Alle skrivemåtene står i [kommandooppslaget for Standardform](kommando:Standardform).
