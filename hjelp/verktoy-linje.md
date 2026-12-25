---
id: verktoy-linje
type: verktøy
title: Verktøyene i Linje
summary: Lag linjer, linjestykker, stråler, normaler, parallelle linjer, midtnormaler, halveringslinjer og tangenter med klikk i Grafikk.
commands: Linje, Linjestykke, Stråle, LinjestykkeMedLengde, Vinkelrett, Parallell, Midtnormal, Halveringslinje, Tangent
---

Gruppa **Linje** står i verktøylinja over **Grafikk**, med hurtigtasten `3`. Er vinduet smalere enn 1024 px, eller får ikke hele verktøylinja plass på én rad, ligger den i **Konstruer**. Velg ▾ ved knappen for å se verktøyene. De står under to overskrifter: **Linjer** og **Konstruksjoner**. Øverst i **Grafikk** står det hva verktøyet venter på, og `Esc` eller **Avbryt** stopper det.

Hvert verktøy legger til en rad i **CAS** med kommandoen det brukte.

## Linjer

- **Linjestykke**: Klikk to punkter. Kommando: [Linjestykke](kommando:Linjestykke).
- **Linje**: Klikk to punkter. Kommando: [Linje](kommando:Linje).
- **Stråle**: Klikk startpunktet og et punkt til. Kommando: [Stråle](kommando:Stråle).
- **Linjestykke med lengde**: Klikk startpunktet og oppgi lengden. Linjestykket går vannrett mot høyre. Kommando: [LinjestykkeMedLengde](kommando:LinjestykkeMedLengde).

Klikker du på et tomt sted i stedet for et punkt, lages et nytt punkt der.

```cas
A = (0, 0)
→ A = (0, 0)
B = (4, 2)
→ B = (4, 2)
Linje(A, B)
→ l: y = x/2
Linjestykke(A, B)
→ a = 2*sqrt(5)
→ a ≈ 4.472
```

## Konstruksjoner

- **Normal**: Klikk et punkt og en linje, i hvilken som helst rekkefølge. Kommando: [Vinkelrett](kommando:Vinkelrett).
- **Parallell**: Klikk et punkt og en linje, i hvilken som helst rekkefølge. Kommando: [Parallell](kommando:Parallell).
- **Midtnormal**: Klikk to punkter eller et linjestykke. Kommando: [Midtnormal](kommando:Midtnormal).
- **Halveringslinje**: Klikk tre punkter med toppunktet i midten, eller to linjer. To linjer gir begge halveringslinjene. Kommando: [Halveringslinje](kommando:Halveringslinje).
- **Tangenter**: Klikk et punkt og en sirkel eller graf. Fra **Graf** er ett klikk på grafen nok, se **Tangent** i [Verktøyene i Graf](verktoy-graf.md). Kommando: [Tangent](kommando:Tangent).

```cas
P = (1, 3)
→ P = (1, 3)
Vinkelrett(l, P)
→ m: y = 5 - 2*x
Parallell(l, P)
→ n: y = x/2 + 5/2
```

Fra et punkt utenfor en sirkel går det to tangenter, og begge lages:

```cas
M = (0, 0)
→ M = (0, 0)
c = Sirkel(M, 2)
→ x^2 + y^2 = 4
Q = (0, 4)
→ Q = (0, 4)
Tangent(Q, c)
→ y = sqrt(3)*x + 4 ∨ y = 4 - sqrt(3)*x
→ p: y = sqrt(3)*x + 4
≈ p: y = 1.732x + 4
→ q: y = 4 - sqrt(3)*x
≈ q: y = -1.732x + 4
```

Tangenten til en graf står i veiledningen [Tegn en tangent](tangent.md).
