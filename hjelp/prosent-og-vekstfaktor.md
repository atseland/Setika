---
id: prosent-og-vekstfaktor
type: veiledning
title: Regn med prosent og vekstfaktor
summary: Regn ut prosentdeler, vekstfaktorer og prosentvis endring med prosentkommandoene i CAS.
commands: Prosent, Vekstfaktor, ProsentFraVekstfaktor, Prosentendring, Løs
---

Du trenger en oppgave der **CAS** er åpent. Velg kommando etter hva du vil finne:

| Du vil finne | Skriv |
|---|---|
| 20 % av 500 | `Prosent(20, 500)` |
| vekstfaktoren for en endring på -15 % | `Vekstfaktor(-15)` |
| prosentendringen for vekstfaktoren 0.85 | `ProsentFraVekstfaktor(0.85)` |
| hvor mange prosent det endrer seg fra 400 til 500 | `Prosentendring(400, 500)` |

**Svar:**

```cas
Prosent(20, 500)
= 100
Vekstfaktor(-15)
= 0.85
Vekstfaktor(8)
= 1.08
ProsentFraVekstfaktor(0.85)
= -15
Prosentendring(400, 500)
= 25
Prosentendring(500, 400)
= -20
```

En nedgang gir et negativt tall.

## Vekst over flere år

Gang startverdien med vekstfaktoren opphøyd i antall år. Med desimaltall i uttrykket blir svaret et desimaltall:

```cas
2000*1.05^10
≈ 3257.789
```

Hvis du vil vite når verdien når et bestemt beløp, løser du likningen med Løs:

```cas
Løs(2000*1.05^x = 3000)
→ x ≈ 8.31
```

Mer om dette står i [Løs en eksponentiallikning](eksponentiallikning.md).
