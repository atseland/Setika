---
id: grenseverdi
type: veiledning
title: Finn en grenseverdi i CAS
summary: Regn ut en grenseverdi med Grense, også fra én side og mot uendelig.
commands: Grense
---

Du trenger en oppgave der **CAS** er åpent.

1. Skriv `Grense(uttrykk; x, a)` i en tom rad, der `a` er tallet x går mot.
2. Trykk `Enter`.

**Svar:**

```cas
Grense((x^2 - 1)/(x - 1); x, 1)
= 2
```

## Mot uendelig

Skriv `inf` for $\infty$:

```cas
Grense((3x^2 + 1)/(x^2 - 2); x, inf)
= 3
```

## Fra én side

Skriv `+` eller `-` til slutt hvis du vil ha grenseverdien fra høyre eller fra venstre:

```cas
Grense(1/x; x, 0, +)
= ∞
Grense(1/x; x, 0, -)
= -∞
```

Er grenseverdiene fra de to sidene ulike, finnes ikke grenseverdien. Se [Grenseverdien finnes ikke](grense-feil.md).

Alle skrivemåtene står i [kommandooppslaget for Grense](kommando:Grense).
