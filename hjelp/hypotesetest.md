---
id: hypotesetest
type: veiledning
title: Gjør en hypotesetest
summary: Velg en test i panelet Sannsynlighet, fyll inn tallene og les p-verdien og konklusjonen.
commands: Binomisk
---

Eksempelet tester om en mynt gir kron oftere enn halvparten av gangene: 25 kast ga 17 kron. Nullhypotesen er $p = 0.5$, og den alternative hypotesen er $p > 0.5$.

1. Velg **Sannsynlighet** i toppfeltet, og velg **Hypotesetest**.
2. Velg **Binomisk test for en andel** i lista **Test**.
3. Skriv 0.5 i feltet `p₀`, 25 i feltet `n` og 17 i feltet `x`. Signifikansnivået står i feltet `α`; skriv 0.05 hvis det står noe annet.
4. Velg **Høyresidig (>)** under **Alternativ hypotese**.

**Svar:** Testen regnes ut mens du skriver. Panelet viser H₀ og H₁, α og p-verdien, og konklusjonen er enten **p-verdi < α: H₀ forkastes** eller **p-verdi ≥ α: H₀ forkastes ikke**. Under står kommandoen etter **I CAS:**. For den binomiske testen er p-verdien $P(X \ge 17) = 1 - P(X \le 16)$:

```cas
1 - Binomisk(25, 0.5, 16, sann)
≈ 0.054
```

p-verdien er større enn 0.05, så H₀ forkastes ikke på 5 % nivå.

## Andre tester

Lista **Test** har også **z-test for forventning**, **t-test for forventning**, **z-test for en andel**, **t-test for to utvalg**, **Kjikvadrattest: tilpasning** og **Kjikvadrattest: uavhengighet**. Testene for forventning tar gjennomsnitt, standardavvik og størrelsen på utvalget, eller dataene skilt med mellomrom i feltet **Eller data (skilt med mellomrom)**. En tosidig test velger du med **Tosidig (≠)**.

Hvis du vil regne ut sannsynlighetene selv, se [Regn ut binomiske sannsynligheter](binomisk-fordeling.md) og [Regn ut sannsynligheter i en normalfordeling](normalfordeling.md).
