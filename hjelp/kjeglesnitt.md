---
id: kjeglesnitt
type: veiledning
title: Kjeglesnitt
summary: Lag sirkler, ellipser, hyperbler og parabler fra brennpunkter eller likninger, og finn sentrum, brennpunkter og akser.
commands: Ellipse, Hyperbel, Parabel, Kjeglesnitt, Sentrum, Radius, Brennpunkt, Aksepunkt
---

Et kjeglesnitt kan lages med en kommando eller verktøyene under **Kjeglesnitt** i **Figur**, eller skrives som en likning med navn.

## Fra brennpunktene

```cas
F = (-3, 0)
→ F = (-3, 0)
G = (3, 0)
→ G = (3, 0)
k = Ellipse(F, G, 5)
→ x^2/25 + y^2/16 = 1
h = Hyperbel(F, G, 2)
→ x^2/4 - y^2/5 = 1
```

Tallet i `Ellipse` er den store halvaksen, og i `Hyperbel` den halve hovedaksen. En parabel lages fra brennpunktet og styrelinjen:

```cas
P = (0, 1)
→ P = (0, 1)
Parabel(P, y = -1)
→ c: x^2 = 4y
```

## Fra en likning

Skriv likningen med et navn foran. Svaret står på standardform:

```cas
s: x^2 + y^2 - 4x + 2y = 4
→ s: (x - 2)^2 + (y + 1)^2 = 9
Sentrum(s)
→ A = (2, -1)
Radius(s)
= 3
```

```cas
d: x^2/9 + y^2/4 = 1
→ d: x^2/9 + y^2/4 = 1
Brennpunkt(d)
→ B = (-sqrt(5), 0)
→ C = (sqrt(5), 0)
≈ C = (2.236, 0)
Aksepunkt(d)
→ D = (-3, 0)
→ E = (3, 0)
→ H = (0, -2)
→ I = (0, 2)
```

`Aksepunkt` gir endepunktene på storaksen først.

## Standardform eller generell form

Høyreklikk raden og velg **Innstillinger …**. Under **Grunnleggende** står en bryter som **Vis med sentrum og radius** for en sirkel eller **Vis med sentrum og halvakser** for en ellipse. Slå den av, så står likningen på generell form i raden og i grafikken.
