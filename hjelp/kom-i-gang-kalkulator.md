---
id: kom-i-gang-kalkulator
type: kom-i-gang
title: Kom i gang med Kalkulator
summary: Regn ut tall, brøker og røtter i Kalkulator, og bruk tidligere svar.
commands: Løs
---

**Kalkulator** regner ut tall, brøker og røtter. Du finner den i fanen **Kalkulator** øverst. Kalkulatoren ser ikke objektene i figuren, og ingenting den regner ut, lagres i dokumentet.

## Regn ut

1. Skriv regnestykket i feltet **Regnestykke** nederst, eller trykk på tastene over feltet.
2. Trykk `Enter`. `Ctrl+Enter` (`⌘+Enter` på Mac) gir desimaltall.

Svaret står over feltet. Med **Eksakt** valgt øverst står det eksakte svaret først og desimaltallet under. Har det eksakte svaret mer enn ti ledd, står bare desimaltallet. Med **Desimaltall** valgt står bare desimaltallet. Et avrundet svar har `≈`. Bruker du det videre, regner Setika med det eksakte svaret når det finnes.

## Bruk tidligere svar

- Hver utregning får et navn til venstre: `ans1`, `ans2` og så videre. Klikk på navnet for å sette det inn i feltet.
- Begynner du med et regnetegn, som `+` eller `*`, fortsetter regnestykket fra forrige svar, `ans`.
- Pil opp og ned henter tidligere regnestykker til feltet.
- **Tøm historikken** fjerner alle tidligere utregninger.

Slå på **Talltaster** hvis du vil ha tastene for tall og regnearter på skjermen.

## Vinkelmål

Velg **Radianer** eller **Grader** øverst. Valget gjelder hele dokumentet: CAS, grafikk og 3D, ikke bare kalkulatoren.

## Likninger og funksjoner

Kalkulatoren løser ikke likninger og tegner ikke grafer og figurer. Bruk **CAS** i fanen **2D** for det. Før første utregning står knappen **Åpne CAS** i kalkulatoren.

```cas
Løs(x + 2 = 5)
→ x = 3
```

Se [Kom i gang med CAS](kom-i-gang-cas.md).
