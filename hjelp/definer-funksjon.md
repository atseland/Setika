---
id: definer-funksjon
type: veiledning
title: Definer en funksjon og regn ut verdier
summary: Gi en funksjon et navn med := i CAS, og regn ut funksjonsverdier og løs likninger med den.
commands: Løs, Nullpunkt, Hvis
errors: cas.undefinedAt, parse.coordinateName, parse.reservedName
---

Du trenger en oppgave der **CAS** er åpent.

1. Skriv navnet, variabelen i parentes, `:=` og funksjonsuttrykket i en tom rad, for eksempel `f(x) := x^2 - 3x`.
2. Trykk `Enter`.

**Svar:** Raden viser funksjonen med navnet. Deretter kan du bruke navnet i nye rader:

```cas
f(x) := x^2 - 3x
→ f(x) = x^2 - 3*x
f(4)
= 4
f(-1)
= 4
f(a + 1)
= a^2 - a - 2
```

Navnet virker også i kommandoer. Løs finner x-verdiene der funksjonen har en bestemt verdi, og Nullpunkt finner nullpunktene som punkter på grafen:

```cas
Løs(f(x) = 4)
→ x = -1 ∨ x = 4
Nullpunkt(f)
→ A = (0, 0)
→ B = (3, 0)
```

Står det «Ukjent navn» i en rad, er funksjonen ikke definert i en rad over, eller navnet er skrevet annerledes.

$x$, $y$ og $z$ er koordinater, så de kan ikke være navn på en funksjon eller et tall. Velg et annet navn:

```cas
y(x) := 2x + 1
Feil: «y» er en koordinat (x, y og z) og kan ikke defineres som et navn. Velg et annet navn, for eksempel g.
```

$e$, $i$ og $π$ er innebygde tall, så de kan heller ikke være navn på en funksjon, verken med `:=` eller `=`:

```cas
e(x) = 2x + 1
Feil: «e» er et innebygd navn og kan ikke få en verdi. Velg et annet navn.
```

## Når funksjonen bare gjelder for noen x

Skriv definisjonsmengden etter et komma. Utenfor den har funksjonen ingen verdi. Her heter funksjonen $g$, fordi $f$ alt er definert:

```cas
g(x) := 2x + 1, 0 <= x <= 5
→ g(x) = 2*x + 1, 0 <= x <= 5
g(7)
Feil: Ikke definert for x = 7.
```

Mer om dette står i [Definisjonsmengde](definisjonsmengde.md).

## Når funksjonen har flere uttrykk

Skriv hvert uttrykk med sine x-verdier, og skill dem med semikolon. En del kan også gjelde for bare én x-verdi:

```cas
h(x) := x + 1, x ≠ 2; 5, x = 2
→ h(x) := x + 1, x != 2; 5, x = 2
h(2)
= 5
Løs(h(x) = 5)
→ x = 2 ∨ x = 4
```

Du kan også bruke Hvis, med vilkåret først. Det virker både i en definisjon og rett i en kommando:

```cas
Løs(Hvis(x < 1, x^2, 2x) = 4)
→ x = -2 ∨ x = 2
```

Hva som skiller et uttrykk fra en funksjon, står i [Uttrykk eller funksjon](uttrykk-eller-funksjon.md).
