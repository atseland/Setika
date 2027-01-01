---
id: verktoy-figur
type: verktøy
title: Verktøyene i Figur
summary: Lag mangekanter, sirkler og kjeglesnitt med klikk i Grafikk.
commands: Mangekant, RegulærMangekant, Sirkel, Passer, Ellipse, Hyperbel, Parabel, Kjeglesnitt
---

Gruppa **Figur** står i verktøylinja over **Grafikk**, med hurtigtasten `5`. Er vinduet smalere enn 1024 px, eller får ikke hele verktøylinja plass på én rad, ligger den i **Konstruer**. Velg ▾ ved knappen for å se verktøyene. De står under tre overskrifter: **Figurer og legemer**, **Sirkler** og **Kjeglesnitt**.

Hvert verktøy legger til en rad i **CAS** med kommandoen det brukte. Klikker du på et tomt sted i stedet for et punkt, lages et nytt punkt der.

## Figurer og legemer

- **Mangekant**: Klikk hjørnene og avslutt på det første. Kommando: [Mangekant](kommando:Mangekant).
- **Regulær mangekant**: Klikk to nabohjørner og oppgi antallet. Kommando: [RegulærMangekant](kommando:RegulærMangekant).

```cas
A = (0, 0)
→ A = (0, 0)
B = (2, 0)
→ B = (2, 0)
RegulærMangekant(A, B, 4)
→ mangekant1 = 4
→ C = (2, 2)
→ D = (0, 2)
```

## Sirkler

- **Sirkel med sentrum og punkt**: Klikk sentrum og et punkt på sirkelen. Kommando: [Sirkel](kommando:Sirkel).
- **Sirkel med radius**: Klikk sentrum og oppgi radien, for eksempel `3` eller `a` når du har raden `a := 3` i **CAS**. Kommando: [Sirkel](kommando:Sirkel).
- **Sirkel gjennom tre punkter**: Klikk tre punkter. Kommando: [Sirkel](kommando:Sirkel).
- **Passer**: Klikk et linjestykke eller to punkter for radien, deretter sentrum. Kommando: [Passer](kommando:Passer).

```cas
M = (1, 2)
→ M = (1, 2)
Sirkel(M, 3)
→ c: (x - 1)^2 + (y - 2)^2 = 9
```

## Kjeglesnitt

- **Ellipse**: Klikk de to brennpunktene og et punkt på ellipsen. Kommando: [Ellipse](kommando:Ellipse).
- **Hyperbel**: Klikk de to brennpunktene og et punkt på hyperbelen. Kommando: [Hyperbel](kommando:Hyperbel).
- **Parabel**: Klikk brennpunktet og styrelinjen. Kommando: [Parabel](kommando:Parabel).
- **Kjeglesnitt gjennom fem punkter**: Klikk fem punkter. Kommando: [Kjeglesnitt](kommando:Kjeglesnitt).

Veiledningen [Kjeglesnitt](kjeglesnitt.md) viser likningene og hvordan du velger formen på dem.
