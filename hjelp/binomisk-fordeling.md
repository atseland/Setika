---
id: binomisk-fordeling
type: veiledning
title: Regn ut binomiske sannsynligheter
summary: Finn P(X = k), P(X ≤ k), P(X ≥ k) og sannsynligheten for et intervall i en binomisk fordeling.
commands: Binomisk, InversBinomisk
---

En binomisk fordeling passer når et forsøk gjentas n ganger, hvert forsøk enten lykkes eller ikke, og sannsynligheten p er den samme hver gang. Eksemplene bruker n = 20 og p = 0.3.

## I panelet Sannsynlighet

1. Velg **Sannsynlighet** i toppfeltet. Panelet åpner med binomisk fordeling.
2. Skriv 20 i feltet `n` og 0.3 i feltet `p`. Trykk `Enter` etter hvert felt.
3. Velg intervallet: `P(X ≤ b)`, `P(a ≤ X ≤ b)` eller `P(X ≥ a)`.
4. Skriv grensene a og b i feltene inne i formelen.

**Svar:** Sannsynligheten står i formelen, som $P(X \le 4) \approx 0.238$, og grafen markerer stolpene i intervallet. Under grafen står kommandoen etter **I CAS:**, med knappen **Kopier kommandoen**, så du kan lime den inn i en CAS-rad.

Hvis du vil ha $P(X = 4)$, velg `P(a ≤ X ≤ b)` og skriv 4 i begge feltene. Skriver du en sannsynlighet i feltet **Sannsynlighet** og trykker `Enter`, finner panelet grensene. **Tabell** viser alle sannsynlighetene, og **Normaltilnærming** legger normalfordelingen over stolpene. **Sett inn i besvarelsen** legger grafen inn som et bilde.

## I CAS

1. Skriv `Binomisk(n, p, k)` med tallene i en tom rad i **CAS**.
2. Hvis du vil ha $P(X \le k)$, skriv `sann` til slutt.
3. Trykk `Enter`.

**Svar:** Uten `sann` får du sannsynligheten for nøyaktig k, med `sann` for høyst k:

```cas
Binomisk(20, 0.3, 4)
≈ 0.13
Binomisk(20, 0.3, 4, sann)
≈ 0.238
```

### Minst k og et intervall

$P(X \ge 4)$ er $1 - P(X \le 3)$. Sannsynligheten for et intervall, som $P(3 \le X \le 6)$, er $P(X \le 6) - P(X \le 2)$:

```cas
1 - Binomisk(20, 0.3, 3, sann)
≈ 0.893
Binomisk(20, 0.3, 6, sann) - Binomisk(20, 0.3, 2, sann)
≈ 0.573
```

### Finn k fra en sannsynlighet

[InversBinomisk](kommando:InversBinomisk) gir den minste k der $P(X \le k)$ er minst sannsynligheten du oppgir:

```cas
InversBinomisk(20, 0.3, 0.95)
≈ 9
```

Svaret er et helt tall, selv om det står med ≈.

### Eksakte brøker

Med p som brøk står svaret som en eksakt brøk når nevneren i den forkortede brøken er høyst 1000 og tallene ikke er for store:

```cas
Binomisk(10, 1/2, 3)
= 15/128
```
