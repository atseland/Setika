---
id: summer-og-rekker
type: veiledning
title: Regn ut summer og rekker
summary: Regn ut en sum med Sum, en uendelig rekke med Rekke, og aritmetiske og geometriske summer.
commands: Sum, Rekke, AritmetiskSum, GeometriskSum
errors: cas.seriesDiverges
---

Du trenger en oppgave der **CAS** er åpent.

1. Skriv `Sum(ledd; k, start, slutt)` i en tom rad. `ledd` er et uttrykk i `k`.
2. Trykk `Enter`.

**Svar:** Summen av $k^2$ for $k = 1, 2, \ldots, 10$:

```cas
Sum(k^2; k, 1, 10)
= 385
```

Er slutten en bokstav, gir Sum en formel når Setika finner en. Ellers står summen uregnet:

```cas
Sum(2k - 1; k, 1, n)
= n^2
Sum(sin(k); k, 1, n)
= Sum(sin(k); k, 1, n)
```

## Uendelige rekker

Rekke summerer til uendelig. Skriv `∞` eller `inf` som slutt:

```cas
Rekke(1/2^k; k, 1, ∞)
= 1
```

Konvergerer ikke rekken, får du en feilmelding:

```cas
Rekke(1/k; k, 1, ∞)
Feil: Rekken konvergerer ikke, eller kan ikke summeres.
```

## Aritmetiske og geometriske summer

AritmetiskSum tar første ledd, differansen og antall ledd. GeometriskSum tar første ledd, kvotienten og antall ledd:

```cas
AritmetiskSum(3, 4, 20)
= 820
GeometriskSum(5, 2, 8)
= 1275
```

Med `∞` som antall ledd gir GeometriskSum summen av den uendelige rekken:

```cas
GeometriskSum(5, 0.5, ∞)
= 10
```

Alle skrivemåtene står i kommandooppslagene for [Sum](kommando:Sum), [Rekke](kommando:Rekke) og [GeometriskSum](kommando:GeometriskSum).
