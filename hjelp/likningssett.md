---
id: likningssett
type: veiledning
title: Løs et likningssett i CAS
summary: Løs to eller flere likninger med flere ukjente samtidig med Løs.
commands: Løs
---

Du trenger en oppgave der **CAS** er åpent.

1. Skriv likningene inne i `Løs( )` i en tom rad i **CAS**, med komma mellom.
2. Trykk `Enter`.

**Svar:** Løs gir én verdi for hver ukjent:

```cas
Løs(2x + y = 7, x - y = 2)
→ x = 3, y = 1
```

Med tre ukjente trenger du tre likninger:

```cas
Løs(x + y + z = 6, x - y = 1, x + 2z = 8)
→ x = 2, y = 1, z = 3
```

Vil du bestemme hvilke bokstaver som er ukjente, skriver du dem etter et semikolon: `Løs(2x + y = 7, x - y = 2; x, y)`.

## Når et sett har flere løsninger

Er en av likningene ikke lineær, kan settet ha flere løsninger. Hvert løsningspar står i en parentes, med ∨ («eller») mellom:

```cas
Løs(x^2 + y = 5, x - y = 1)
→ (x = -3, y = -4) ∨ (x = 2, y = 1)
```

## Når settet ikke har én bestemt løsning

Motsier likningene hverandre, får du den tomme mengden $\{\}$:

```cas
Løs(x + y = 2, x + y = 3)
= {}
Merknad: Ingen reelle løsninger.
```

Sier likningene det samme, har settet uendelig mange løsninger. Løs uttrykker da én ukjent ved den andre:

```cas
Løs(x + y = 2, 2x + 2y = 4)
→ x = 2 - y
```

Alle skrivemåtene til Løs står i [kommandooppslaget for Løs](kommando:Løs).
