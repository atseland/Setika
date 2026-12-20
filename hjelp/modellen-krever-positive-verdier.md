---
id: modellen-krever-positive-verdier
type: feilsøking
title: Modellen krever positive verdier
summary: Hvorfor en eksponential-, potens- eller logaritmeregresjon avviser dataene, og hva du kan gjøre.
commands: RegEksp, RegEkspE, RegPot, RegLog, RegOmvProp
errors: stats.notPositive, stats.zeroX
---

Meldingen står i raden i stedet for en funksjon:

```cas
RegEksp((0, 0), (1, 2), (2, 5))
Feil: Modellen krever positive verdier.
```

**Årsak:** Modellen regnes ut med logaritmen til verdiene, og logaritmen finnes bare for positive tall. Det gjelder disse verdiene:

- [RegEksp](kommando:RegEksp) og [RegEkspE](kommando:RegEkspE): alle y-verdiene.
- [RegPot](kommando:RegPot): alle x-verdiene og y-verdiene.
- [RegLog](kommando:RegLog): alle x-verdiene.

Ett punkt med 0 eller et negativt tall er nok, som y = 0 i eksempelet.

**Gjør dette:** Sjekk om punktet er en målefeil eller en skrivefeil. Hører punktet med, passer modellen ikke til dataene; prøv en annen modell, som [RegLin](kommando:RegLin) eller [RegPoly](kommando:RegPoly), og sammenlign med [Forklaringsgrad](kommando:Forklaringsgrad).

```cas
RegPoly((0, 0), (1, 2), (2, 5); 2)
→ f(x) = 0.5*x^2 + 1.5*x
```

## Når x-verdien er 0

[RegOmvProp](kommando:RegOmvProp) har x i nevneren og gir en annen melding når en x-verdi er 0:

```cas
RegOmvProp((0, 1), (1, 2))
Feil: Modellen har x i nevneren, så ingen x-verdi kan være 0.
```
