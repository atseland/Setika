---
id: definisjonsmengde
type: begrep
title: Definisjonsmengde
summary: Hvordan du gir en funksjon en definisjonsmengde, og hva den endrer i svarene.
commands: Maks, Min, Ekstremalpunkt
errors: cas.undefinedAt
---

Definisjonsmengden er x-verdiene funksjonen gjelder for. Skriv den som en ulikhet etter et komma i definisjonen:

```cas
f(x) := x^2, -1 < x <= 2
→ f(x) = x^2, -1 < x <= 2
```

Du kan også høyreklikke på funksjonsraden og velge **Definisjonsmengde …**. På tastaturet åpner `Shift+F10` den samme menyen.

## Hva den endrer

Grafen tegnes bare i definisjonsmengden. Utenfor den har funksjonen ingen verdi:

```cas
f(x) := 2x + 1, 0 <= x <= 5
→ f(x) = 2*x + 1, 0 <= x <= 5
f(7)
Feil: Ikke definert for x = 7.
```

Maks og Min gir største og minste verdi i definisjonsmengden, også i endepunktene:

```cas
f(x) := x^3 - 6x^2 + 9x, 0 <= x <= 5
→ f(x) = x^3 - 6*x^2 + 9*x, 0 <= x <= 5
Maks(f)
= 20
Min(f)
= 0
```

## Bare som ulikhet

Skriv intervallet med `<`, `<=`, `>` og `>=`, for eksempel `0 <= x <= 3`. Skrivemåten `x ∈ [0, 3]` gir en feilmelding.

Uten definisjonsmengde gjelder funksjonen for alle x der uttrykket har en verdi. `f(0)` for $f(x) = \frac{1}{x}$ gir derfor feilmeldingen «Ikke definert for x = 0.».
