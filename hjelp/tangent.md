---
id: tangent
type: veiledning
title: Tegn en tangent
summary: Tegn tangenten til en graf i et punkt, med verktøyet Tangent eller med kommandoen Tangent i CAS.
commands: Tangent, PunktPå
---

Du tegner tangenten til $f(x) = x^2 - 2x$ i $x = 3$ og finner likningen.

## Med kommandoen

1. Definer funksjonen.
2. Skriv `Tangent(3, f)`. Tallet er x-verdien til tangeringspunktet.

```cas
f(x) := x^2 - 2x
→ f(x) = x^2 - 2*x
Tangent(3, f)
→ l: y = 4*x - 9
f'(3)
= 4
```

Stigningstallet til tangenten er $f'(3) = 4$.

## Med verktøyet

1. Definer funksjonen i CAS.
2. Velg **Tangent** i **Graf**.
3. Klikk på grafen der tangenten skal gå.

Verktøyet lager et punkt på grafen der du klikket og tangenten i punktet, i to nye rader: `A := PunktPå(f, 1)` og `l := Tangent(A, f)`. Tallet i `PunktPå` er x-verdien der du klikket.

Verktøyet **Tangenter** under **Linje** trenger både et punkt og grafen: klikk punktet og grafen. Det kan også lage tangentene fra et punkt til en sirkel. Se [Verktøyene i Linje](verktoy-linje.md).
