---
id: verktoy-glider
type: verktøy
title: Glider
summary: Lag en glider for et tall og se hvordan grafen og konstruksjonen endrer seg når du drar.
commands: SettVerdi
---

En glider er et tall du kan dra mellom to grenser. Grafer og objekter som bruker tallet, følger med.

## Fra CAS

Skriv en funksjon eller et objekt med et navn som ikke er definert, for eksempel `a`:

```cas
f(x) := a x^2
→ f(x) = a*x^2
```

Under raden står knappen «Lag glider a». Velg knappen, eller trykk `Skift+Enter` i feltet. Glideren står under raden med verdien 1. Dra den, så endres grafen til $f$. Rader under bruker fortsatt $a$, ikke tallet. **Intervall og steg** ved glideren endrer **Minste verdi**, **Største verdi** og **Steg**.

Det samme gjelder radiusen i en sirkel og halvaksen i en ellipse eller hyperbel. `Sirkel((0, 0), r)` har ingen svarlinje, og under raden står knappen «Lag glider r».

## Med verktøyet

1. Velg **Alle verktøy** (`Alt+V`).
2. Velg **Glider** under **Annet**.
3. Klikk i **Grafikk** der glideren skal stå.

Glideren starter på 1, går fra -5 til 5 og har steg 0.1.

Et tall definert i CAS, som `a = 2`, er ikke en glider. Det gir et fast tall i resten av radene.

[SettVerdi](kommando:SettVerdi) gir glideren en ny verdi fra CAS: `SettVerdi(α, 3)`. Raden har ingen svarlinje. Et tall definert i CAS må vises i **Grafikk** (øyet) før det er en glider som kan settes.
