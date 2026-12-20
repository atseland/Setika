---
id: derivert
type: veiledning
title: Finn den deriverte i CAS
summary: Deriver en funksjon med f'(x) eller Deriver, og regn ut stigningstallet i et punkt.
commands: Deriver, Løs
---

Du trenger en oppgave der **CAS** er åpent, og en funksjon som er definert, se [Definer en funksjon](definer-funksjon.md).

1. Skriv `f'(x)` i en tom rad. Apostrofen er tegnet `'`.
2. Trykk `Enter`.

**Svar:** Raden viser den deriverte. `f'(2)` gir stigningstallet til grafen i $x = 2$, og `f''(x)` gir den andrederiverte:

```cas
f(x) := x^3 - 6x^2 + 9x
→ f(x) = x^3 - 6*x^2 + 9*x
f'(x)
→ f'(x) = 3*x^2 - 12*x + 9
f'(2)
= -3
f''(x)
→ f''(x) = 6*x - 12
```

Hvis du vil finne hvor den deriverte er null, bruker du Løs:

```cas
f(x) := x^3 - 6x^2 + 9x
→ f(x) = x^3 - 6*x^2 + 9*x
Løs(f'(x) = 0)
→ x = 1 ∨ x = 3
```

## Uten å definere en funksjon

Deriver tar et uttrykk direkte. Etter semikolon kan du gi variabelen og hvor mange ganger du vil derivere:

```cas
Deriver(x^3; x, 3)
= 6
```

Alle skrivemåtene står i [kommandooppslaget for Deriver](kommando:Deriver).
