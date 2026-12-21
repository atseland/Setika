---
id: vektorer-rommet
type: veiledning
title: Vektorer, linjer og plan i rommet
summary: Regn med vektorer i rommet, lag plan og linjer, og finn skjæringspunkter, avstander og vinkler i 3D-grafikk.
flate: 3d
commands: Vektor, Lengde, Kryssprodukt, Skalarprodukt, Plan, Linje, Skjæring, Avstand, Vinkel
---

Velg fanen **3D** først. Da tegnes det du skriver i CAS, i **3D-grafikk**. I **2D** gir et punkt med tre koordinater en feil, se [Uttrykk i rommet i 2D](rommet-i-planet.md).

## Vektorer

```cas
Vektor((1, 1, 0), (3, 2, 2))
→ u = [2, 1, 2]
Lengde([1, 2, 2])
= 3
Skalarprodukt([1, 2, 3], [2, 0, 1])
= 5
Kryssprodukt([1, 0, 0], [0, 1, 0])
→ v = [0, 0, 1]
```

Kryssproduktet står vinkelrett på begge vektorene.

## Plan og linjer

Et plan gjennom tre punkter:

```cas
A = (1, 0, 0)
→ A = (1, 0, 0)
B = (0, 2, 0)
→ B = (0, 2, 0)
C = (0, 0, 3)
→ C = (0, 0, 3)
Plan(A, B, C)
→ plan1: 6x + 3y + 2z = 6
```

Et plan kan også skrives som en likning. Skjæringen mellom planet og en linje gjennom origo med retning $[1, 1, 1]$:

```cas
p: x + y + z = 6
→ p: x + y + z = 6
Skjæring(p, Linje((0, 0, 0), [1, 1, 1]))
≈ D = (2, 2, 2)
```

To plan som ikke er parallelle, skjærer hverandre i en linje, som står på parameterform:

```cas
q: z = 0
→ q: z = 0
r: x = 1
→ r: x = 1
Skjæring(q, r)
→ l = (1, 0, 0) + t·[0, 1, 0]
```

## Avstand og vinkel

```cas
P = (0, 0, 5)
→ P = (0, 0, 5)
Avstand(P, Linje((0, 0, 0), [1, 0, 0]))
= 5
Vinkel([1, 0, 0], [1, 1, 0])
= π/4
```
