---
id: verktoy-mal
type: verktøy
title: Verktøyene i Mål
summary: Mål vinkler, avstander, arealer og stigningstall med klikk i Grafikk.
commands: Vinkel, Avstand, Areal, Stigning
---

Gruppa **Mål** er den sjette knappen i verktøylinja over **Grafikk**, med hurtigtasten `6`. Velg ▾ ved knappen for å se verktøyene. Målet står som svar i en ny rad i **CAS** og følger med når objektene flyttes.

| Verktøy | Slik bruker du det | Kommando |
|---|---|---|
| **Vinkel** | Klikk tre punkter med toppunktet i midten, eller to linjer. | [Vinkel](kommando:Vinkel) |
| **Avstand** | Klikk to punkter, eller et punkt og en linje. | [Avstand](kommando:Avstand) |
| **Areal** | Klikk en mangekant eller sirkel. | [Areal](kommando:Areal) |
| **Stigning** | Klikk en linje. | [Stigning](kommando:Stigning) |

```cas
A = (0, 0)
→ A = (0, 0)
B = (4, 0)
→ B = (4, 0)
C = (1, 3)
→ C = (1, 3)
Vinkel(B, A, C)
≈ α = 71.565°
Avstand(A, C)
= sqrt(10)
Areal(Mangekant(A, B, C))
= 6
g = Linje(A, C)
→ y = 3*x
Stigning(g)
= 3
```

Vinkelen følger vinkelmålet i **Innstillinger**. Med **Radianer i uttrykk, grader på målte vinkler** står vinkelen mellom tre punkter i grader.
