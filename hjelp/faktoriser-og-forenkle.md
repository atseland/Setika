---
id: faktoriser-og-forenkle
type: veiledning
title: Faktoriser, utvid og forenkle et uttrykk
summary: Skriv om et uttrykk med Faktoriser, Utvid og Forenkle i CAS.
commands: Faktoriser, Utvid, Forenkle
---

Du trenger en oppgave der **CAS** er åpent. Velg kommando etter hva du vil ha:

| Du vil | Kommando |
|---|---|
| skrive uttrykket som et produkt | `Faktoriser( )` |
| gange ut parentesene | `Utvid( )` |
| få et kortere uttrykk | `Forenkle( )` |

1. Skriv uttrykket inne i kommandoen i en tom rad i **CAS**.
2. Trykk `Enter`.

**Svar:**

```cas
Faktoriser(3x^2 - 12)
= 3*(x - 2)*(x + 2)
```

```cas
Utvid((x - 3)^2)
= x^2 - 6*x + 9
```

```cas
Forenkle((x^2 - 9)/(x + 3))
= x - 3
```

Svaret skriver alltid `*` for ganging.

## Faktorer med røtter

Faktoriser bruker røtter når det trengs:

```cas
Faktoriser(x^2 - 5)
= (x - sqrt(5))*(x + sqrt(5))
```

Forenkle trekker ut kvadrattall fra en rot:

```cas
Forenkle(sqrt(12))
= 2*sqrt(3)
```

Mer om hver kommando står i kommandooppslagene for [Faktoriser](kommando:Faktoriser), [Utvid](kommando:Utvid) og [Forenkle](kommando:Forenkle).
