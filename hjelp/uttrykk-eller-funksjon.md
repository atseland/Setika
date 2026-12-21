---
id: uttrykk-eller-funksjon
type: begrep
title: Uttrykk eller funksjon
summary: Når en rad i CAS er et uttrykk du regner med, og når den definerer en funksjon med navn og graf.
commands: Løs, Nullpunkt
---

En rad med et uttrykk i x er bare et uttrykk. Den får ikke noe navn og ingen graf:

```cas
x^2 - 4
= x^2 - 4
```

Du kan regne med uttrykket direkte, for eksempel løse en likning eller finne nullpunkter:

```cas
Løs(x^2 - 4 = 0)
→ x = -2 ∨ x = 2
Nullpunkt(x^2 - 4)
→ x = -2 ∨ x = 2
```

## Definer en funksjon

En rad med et navn og variabelen i parentes definerer en funksjon. Funksjonen får en graf i **Grafikk**, og du kan bruke navnet i rader under:

```cas
f(x) = x^2 - 1
→ f(x) = x^2 - 1
f(3)
= 8
```

`f(x) := …` gjør det samme. En rad som begynner med `y =`, lager også en graf. Setika gir den et navn. En rett linje får navn fra `l`, så `f`, `g`, … er ledige til funksjoner:

```cas
y = 2x + 1
→ l: y = 2*x + 1
```

Hvordan du bruker en funksjon, står i [Definer en funksjon](definer-funksjon.md).
