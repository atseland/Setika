---
id: kom-i-gang-kalkulator
type: kom-i-gang
title: Kom i gang med Kalkulator
summary: Regn ut tall, brøker og røtter i Kalkulator, og bruk tidligere svar.
commands: Løs
---

**Kalkulator** regner ut tall, brøker og røtter. Du finner den under **Arbeidsområde**. Kalkulatoren ser ikke objektene i figuren, og ingenting den regner ut, lagres i dokumentet.

## Regn ut

1. Skriv regnestykket i feltet **Regnestykke**.
2. Trykk `Enter`. `Ctrl+Enter` (`⌘+Enter` på Mac) gir desimaltall.

Svaret står i **Tidligere utregninger**. Under **Visning** velger du **Eksakt** eller **Desimaltall**.

## Bruk tidligere svar

- Begynner du med et regnetegn, som `+` eller `*`, fortsetter regnestykket fra forrige svar. Det heter `ans`.
- Klikk på en tidligere utregning for å sette inn navnet, `ans1`, `ans2` og så videre.
- Pil opp og ned henter tidligere regnestykker til feltet.
- **Tøm historikken** fjerner alle tidligere utregninger.

Slå på **Talltaster** hvis du vil trykke på tastene på skjermen.

## Vinkelmål

Velg **Radianer** eller **Grader** under **Vinkelmål**. Valget gjelder hele dokumentet: CAS, grafikk og 3D, ikke bare kalkulatoren.

## Likninger og funksjoner

Kalkulatoren løser ikke likninger og tegner ikke grafer. Velg **Åpne CAS** for det:

```cas
Løs(x + 2 = 5)
→ x = 3
```

Se [Kom i gang med CAS](kom-i-gang-cas.md).
