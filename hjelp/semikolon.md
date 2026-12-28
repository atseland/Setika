---
id: semikolon
type: feilsøking
title: Valgene står etter semikolon
summary: Feilen når variabelen eller grensene i en kommando er skilt med komma i stedet for semikolon.
commands: Deriver, Integral, Løs
errors: parse.optionsSemicolon, cas.solveUnknowns
---

Meldingen står i raden i stedet for et svar, og viser riktig skrivemåte:

```cas
Integral(x^2, x, 0, 1)
Feil: Valgene i «Integral» står etter semikolon. Skriv Integral(x^2; x, 0, 1).
```

```cas
Løs(x^2 = 4, x)
Feil: De ukjente skrives etter semikolon: «Løs(x^2 = 4; x)».
```

**Årsak:** I Setika skiller semikolon uttrykket fra valgene: variabelen, grensene og de ukjente. Komma skiller ting av samme slag, som to likninger i Løs.

**Gjør dette:** Skriv `;` mellom uttrykket og valgene, og trykk `Enter`. Står det en knapp under feilen, som «Mente du Løs(x^2 = 4; x)?», kan du velge den i stedet. Da rettes raden og regnes ut.

```cas
Integral(x^2; x, 0, 1)
= 1/3
Løs(x^2 = 4; x)
→ x = -2 ∨ x = 2
```
