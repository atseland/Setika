---
id: mangler-gangetegn
type: feilsøking
title: Mente du … med *?
summary: Feilen når Setika ikke vet om et navn foran en parentes eller to bokstaver betyr ganging.
commands: Løs
errors: parse.notAFunction, parse.spacedProduct, parse.product, parse.units
---

Meldingen står i raden i stedet for et svar, med et forslag der `*` er satt inn:

```cas
Løs(k(k - 2) = 0; k)
Feil: k er ikke en funksjon. Mente du k*(k - 2)?
```

**Årsak:** Et navn rett foran en parentes leses som et funksjonskall, og `k` er ingen funksjon. To bokstaver uten tegn (`ab`) eller med mellomrom (`a b`) gir samme slags melding: Setika gjetter ikke på ganging.

**Gjør dette:** Velg knappen med forslaget under feilen, eller skriv `*` der du mener ganging, og trykk `Enter`.

```cas
Løs(k*(k - 2) = 0; k)
→ k = 0 ∨ k = 2
```

Mente du å bruke en funksjon, må du definere den først, for eksempel `k(x) := x^2`. Når ganging uten tegn er lov, står i [Gangetegn, og når du må skrive *](gangetegn.md).

En enhet rett etter et tall, som `cm` i `40 cm*25 cm` eller `min` i `20 min`, gir «CAS regner uten enheter. Skriv bare tallene.» uten forslag. Skriv `40*25`.
