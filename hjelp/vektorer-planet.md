---
id: vektorer-planet
type: veiledning
title: Regn med vektorer i planet
summary: Lag vektorer, legg dem sammen, finn lengden, skalarproduktet og vinkelen, og regn mellom punkter og vektorer.
commands: Vektor, Lengde, Skalarprodukt, Vinkel, Punkt
---

En vektor skrives med hakeparenteser, et punkt med vanlige parenteser.

```cas
u = [3, 4]
→ u = [3, 4]
v = [2, -1]
→ v = [2, -1]
u + v
→ w = [5, 3]
2u
→ u_1 = [6, 8]
Lengde(u)
= 5
Skalarprodukt(u, v)
= 2
u*v
= 2
Vinkel(u, v)
→ α ≈ 79.695°
```

`u*v` mellom to vektorer er skalarproduktet. Vinkelen mellom to vektorer står i grader med standardinnstillingen for vinkelmål, som andre målte vinkler.

## Punkter og vektorer

Vektoren fra $A$ til $B$ er `Vektor(A, B)`. Et punkt pluss en vektor gir et nytt punkt:

```cas
A = (1, 2)
→ A = (1, 2)
B = (4, 6)
→ B = (4, 6)
Vektor(A, B)
→ v_1 = [3, 4]
A + 2 [1, 1]
→ C = (3, 4)
```

En linje kan skrives som parameterframstilling, med punktet og retningsvektoren i én likning eller én likning for hver koordinat. Svaret er likningen til linjen:

```cas
l: (x, y) = (1, 2) + t*[1, 3]
→ l: y = 3*x - 1
m: {x = 1 - t, y = 2 + t}
→ m: y = 3 - x
```

Du kan ikke trekke et punkt fra et annet eller gange et punkt med et tall. Se [Regn med punkter og vektorer](punkt-og-vektor.md).

Vektorene tegnes i **Grafikk**. Verktøyene står i [Verktøyene i Vektor](verktoy-vektor.md).
