---
id: ulikhet
type: veiledning
title: Løs en ulikhet i CAS
summary: Finn hvilke x som oppfyller en ulikhet med Løs, og les svaret.
commands: Løs
---

Du trenger en oppgave der **CAS** er åpent.

1. Skriv ulikheten inne i `Løs( )` i en tom rad i **CAS**. Skriv `<`, `>`, `<=` eller `>=`.
2. Trykk `Enter`.

**Svar:** Løs gir x-verdiene som oppfyller ulikheten:

```cas
Løs(2x + 1 > 5)
→ x > 2
```

## Når svaret er et intervall

Ligger løsningene mellom to tall, står x mellom grensene:

```cas
Løs(x^2 - 4 < 0)
→ -2 < x < 2
```

Er løsningene to adskilte deler av tallinja, står delene med ∨ («eller») mellom:

```cas
Løs(x^2 - 4 >= 0)
→ x <= -2 ∨ x >= 2
```

En brøk kan ikke ha null i nevneren. Grensen der nevneren er null, er derfor aldri med:

```cas
Løs((x - 1)/(x + 2) <= 0)
→ -2 < x <= 1
```

## Når alle eller ingen tall passer

```cas
Løs(x^2 + 1 > 0)
→ {x ∈ ℝ}
```

```cas
Løs(x^2 + 1 < 0)
= {}
Merknad: Ingen reelle løsninger.
```

Hvordan du leser ∨ og `{}`, står i [Løsningsmengde](losningsmengde.md).
