---
id: normalfordeling
type: veiledning
title: Regn ut sannsynligheter i en normalfordeling
summary: Finn P(X ≤ x), P(X ≥ x), sannsynligheten for et intervall og en grense fra en sannsynlighet.
commands: Normalfordeling, InversNormal
---

Eksemplene bruker en normalfordeling med forventning μ = 170 og standardavvik σ = 8, for eksempel høyder i centimeter.

## I panelet Sannsynlighet

1. Velg **Sannsynlighet** i toppfeltet.
2. Velg **Fordeling** og så **Normalfordeling**.
3. Skriv 170 i feltet `μ` og 8 i feltet `σ`.
4. Velg `P(a ≤ X ≤ b)`, og skriv 160 i feltet for a og 180 i feltet for b inne i formelen.

**Svar:** Sannsynligheten står i formelen, og arealet under kurven er markert. Skriver du 0.9 i feltet **Sannsynlighet** med `P(X ≤ b)` valgt, finner panelet grensen b. Kommandoen står etter **I CAS:**.

## I CAS

1. Skriv `Normalfordeling(μ, σ, x)` med tallene i en tom rad i **CAS**.
2. Trykk `Enter`.

**Svar:** Normalfordeling gir $P(X \le x)$:

```cas
Normalfordeling(170, 8, 180)
≈ 0.894
```

### Større enn og mellom

$P(X \ge 180)$ er $1 - P(X \le 180)$. $P(160 \le X \le 180)$ er differansen mellom to kumulative sannsynligheter:

```cas
1 - Normalfordeling(170, 8, 180)
≈ 0.106
Normalfordeling(170, 8, 180) - Normalfordeling(170, 8, 160)
≈ 0.789
```

I en kontinuerlig fordeling er $P(X = x) = 0$, så det er likegyldig om grensene står med $<$ eller $\le$.

### Finn en grense fra en sannsynlighet

[InversNormal](kommando:InversNormal) gir x der $P(X \le x)$ er lik sannsynligheten. Hvilken høyde har 90 % av gruppen under seg?

```cas
InversNormal(170, 8, 0.9)
≈ 180.252
```

Sannsynligheten skrives som et desimaltall fra 0 til 1, ikke i prosent. Se [Ugyldige parametre i en fordeling](ugyldige-parametre-i-fordelingen.md).
