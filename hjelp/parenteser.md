---
id: parenteser
type: feilsøking
title: Parentesene går ikke opp
summary: Feilene når en parentes mangler, er til overs, eller uttrykket slutter for tidlig.
commands: Løs
errors: parse.expected, parse.unmatched, parse.incomplete
---

En av disse meldingene står i raden i stedet for et svar:

```cas
Løs((x + 1 = 3)
Feil: Forventet «)», men fant slutten av uttrykket.
```

```cas
Løs(x + 1 = 3))
Feil: «)» har ingen tilhørende start.
```

```cas
2 +
Feil: Uttrykket er ikke fullført.
```

**Årsak:** Hver `(` må ha en `)`. Den første meldingen betyr at en `)` mangler, den andre at det er én for mye. Den tredje betyr at uttrykket slutter med et regnetegn eller et komma.

**Gjør dette:** Tell parentesene, eller fullfør uttrykket, og trykk `Enter`.

```cas
Løs(x + 1 = 3)
→ x = 2
```
