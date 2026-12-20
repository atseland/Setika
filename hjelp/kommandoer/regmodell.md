---
kommando: RegModell
---

## Svaret

Gir modellen med konstantene tilpasset punktene, som en funksjon med et navn, som `f(x)`. Konstantene vises med tre desimaler, men funksjonen regner med flere siffer, så `f(10)` bruker de nøyaktige konstantene.

## Begrensninger

- Punktene skrives som argumenter, som en liste, eller som x-verdiene og y-verdiene skilt med semikolon. De to listene må være like lange.
- Modellen skrives etter semikolon. Alle navn utenom x er konstanter som skal finnes.
- Modellen må være en sum av ledd med én konstant foran hvert, som `a x^2 + b ln(x) + c`. En modell som `a e^(b x)` gir en melding; bruk [RegEkspE](kommando:RegEkspE) for den.

## Se også

- [RegPoly](kommando:RegPoly): et polynom uten at du skriver modellen.
- [Forklaringsgrad](kommando:Forklaringsgrad): hvor godt modellen passer.
