---
id: trekantberegning
type: veiledning
title: Regn ut sider og vinkler i en trekant
summary: Bruk sinussetningen og cosinussetningen med Løs, og kontroller med en konstruksjon i Grafikk.
commands: Løs, Avstand, Vinkel, Areal
---

Skriv gradtegnet: `sin(40°)`. Med standardinnstillingen for vinkelmål er en vinkel uten gradtegn radianer. Med **Grader overalt** i **Innstillinger** er tallet grader.

## Sinussetningen

I en trekant er $A = 40°$, $B = 65°$ og $b = 7$. Du skal finne $a$. Sinussetningen gir $\frac{a}{\sin A} = \frac{b}{\sin B}$:

```cas
Løs(x/sin(40°) = 7/sin(65°))
→ x = 7*sin(2*π/9)/sin(13*π/36)
≈ x = 4.965
```

Det eksakte svaret står med vinklene i radianer.

## Cosinussetningen

To sider er 5 og 7, og vinkelen mellom dem er 50°. Den tredje siden $c$ er gitt ved $c^2 = 5^2 + 7^2 - 2 \cdot 5 \cdot 7 \cos 50°$. En side er positiv, så skriv vilkåret `c > 0`:

```cas
Løs(c^2 = 5^2 + 7^2 - 2*5*7*cos(50°), c > 0)
→ c = sqrt(296 - 280*cos(5*π/18))/2
≈ c = 5.386
```

Uten vilkåret får du også den negative løsningen.

## Kontroller med en konstruksjon

Legg hjørnene inn som punkter og mål. **Avstand** og **Vinkel** under **Mål** gir det samme som kommandoene:

```cas
A = (0, 0)
→ A = (0, 0)
B = (6, 0)
→ B = (6, 0)
C = (2, 3)
→ C = (2, 3)
Avstand(B, C)
= 5
Vinkel(B, A, C)
≈ α = 56.31°
Areal(Mangekant(A, B, C))
= 9
```

Vinkelen mellom tre punkter står i grader med standardinnstillingen for vinkelmål.
