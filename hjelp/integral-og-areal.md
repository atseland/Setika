---
id: integral-og-areal
type: veiledning
title: Regn ut et bestemt integral og arealet mellom to grafer
summary: Regn ut et bestemt integral med Integral, og finn arealet mellom to grafer.
commands: Integral, Løs
---

Du trenger en oppgave der **CAS** er åpent.

1. Skriv `Integral(uttrykk; x, a, b)` i en tom rad, der `a` og `b` er grensene.
2. Trykk `Enter`.

**Svar:**

```cas
Integral(x^2; x, 0, 3)
= 9
```

Uten grenser gir Integral en antiderivert, uten konstanten $C$:

```cas
Integral(x^2)
= x^3/3
```

## Integral er ikke det samme som areal

Ligger grafen under x-aksen, teller den delen negativt. Hvis du vil ha arealet, integrerer du absoluttverdien med `abs( )`:

```cas
Integral(x^2 - 1; x, 0, 2)
= 2/3
Integral(abs(x^2 - 1); x, 0, 2)
= 2
```

## Arealet mellom to grafer

1. Definer de to funksjonene.
2. Finn skjæringspunktene med Løs.
3. Integrer absoluttverdien av differansen mellom skjæringspunktene.

```cas
f(x) := x^2
→ f(x) = x^2
g(x) := 2x + 3
→ g(x) = 2*x + 3
Løs(f(x) = g(x))
→ x = -1 ∨ x = 3
Integral(abs(f(x) - g(x)); x, -1, 3)
= 32/3
```

`IntegralMellom(g, f; -1, 3)` gir det samme som `Integral(g(x) - f(x); x, -1, 3)`. Den bruker ikke absoluttverdi, så svaret har fortegn. Se [IntegralMellom](kommando:IntegralMellom).

Grensene kan også være uendelige. Skriv `inf` for $\infty$:

```cas
Integral(1/x^2; x, 1, inf)
= 1
```

Når integralet ikke kan regnes ut, se [Integralet kan ikke regnes ut](integral-feil.md). Alle skrivemåtene står i [kommandooppslaget for Integral](kommando:Integral).
