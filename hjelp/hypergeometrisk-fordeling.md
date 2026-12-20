---
id: hypergeometrisk-fordeling
type: veiledning
title: Regn ut hypergeometriske sannsynligheter
summary: Finn sannsynligheter når du trekker uten tilbakelegging, i CAS.
commands: Hypergeometrisk, InversHypergeometrisk
---

En hypergeometrisk fordeling passer når du trekker uten å legge tilbake, for eksempel 5 elever fra en klasse på 30 der 12 har sykkel. X er antall med sykkel blant de 5.

## I panelet Sannsynlighet

1. Velg **Sannsynlighet** i toppfeltet.
2. Velg **Fordeling** og så **Hypergeometrisk fordeling**.
3. Skriv 30 i feltet `N`, 12 i feltet `M` og 5 i feltet `n`.
4. Velg intervallet og skriv grensene, som i [Regn ut binomiske sannsynligheter](binomisk-fordeling.md).

## I CAS

1. Skriv `Hypergeometrisk(N, M, n, k)` i en tom rad i **CAS**: N er hele gruppen, M er antall merkede i gruppen, n er antall trekk og k er antall merkede du spør om.
2. Hvis du vil ha $P(X \le k)$, skriv `sann` til slutt.
3. Trykk `Enter`.

**Svar:**

```cas
Hypergeometrisk(30, 12, 5, 2)
≈ 0.378
Hypergeometrisk(30, 12, 5, 2, sann)
≈ 0.696
```

Den første raden er sannsynligheten for nøyaktig 2 med sykkel, den andre for høyst 2.

### Minst én

$P(X \ge 1)$ er $1 - P(X = 0)$:

```cas
1 - Hypergeometrisk(30, 12, 5, 0)
≈ 0.94
```

### Eksakte brøker

Er nevneren i den forkortede brøken høyst 1000 og tallene ikke er for store, står svaret som en eksakt brøk. Ellers står det med ≈, som over:

```cas
Hypergeometrisk(20, 8, 5, 2)
= 385/969
```

Rekkefølgen på tallene avgjør svaret. Står antall merkede eller antall trekk større enn hele gruppen, gir kommandoen en melding.
