---
id: parenteser
type: feilsøking
title: Parentesene eller regnetegnene går ikke opp
summary: Feilene når en parentes mangler eller er til overs, et regnetegn står feil, eller uttrykket slutter for tidlig.
commands: Løs
errors: parse.expected, parse.unmatched, parse.incomplete, parse.unexpected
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

```cas
2 + * 3
Feil: Uventet «*».
```

**Årsak:** Hver `(` må ha en `)`. Den første meldingen betyr at en `)` mangler, den andre at det er én for mye. Den tredje betyr at uttrykket slutter med et regnetegn eller et komma. Den fjerde betyr at et tegn står der det ikke kan stå, for eksempel to regnetegn etter hverandre.

**Gjør dette:** Tell parentesene, fjern tegnet som står feil, eller fullfør uttrykket, og trykk `Enter`.

```cas
Løs(x + 1 = 3)
→ x = 2
```
