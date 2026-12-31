---
kommando: Sum
---

## Svaret

Gir summen som et tall eller et uttrykk. Med en bokstav som øvre grense, som i `Sum(k^2; k, 1, n)`, er svaret en formel i n når motoren finner en lukket form. Med en liste eller tall skilt med komma legges tallene sammen.

## Begrensninger

- Grensene må være hele tall.
- Med høyst 100 ledd regnes summen eksakt. Med 101 til 1000 ledd er den eksakt når leddene kan trekkes sammen, som i `Sum(k; k, 1, 1000)`. Ellers regnes den med desimaltall, og svaret står med ≈. Det gjelder også med flere ledd, opp til 100 000. Over det gir Sum en melding om at uttrykket blir for stort.
- Et eksakt svar med mer enn ti ledd vises først som desimaltall. Klikk på knappen til høyre i raden for å se det eksakte svaret.
- Finner motoren ingen lukket form for en bokstavgrense, står summen uregnet tilbake.
- Utregninger med summen holder seg der leddene er definert. `Sum(sqrt(a)^2*k; k, 1, 3)` gir $6a$, men `Løs(Sum(sqrt(a)^2*k; k, 1, 3) = -6)` har ingen løsning.
- Med to lister, `Sum({1, 2, 3}, {4, 5, 6})`, leses den første som verdier og den andre som frekvenser, og svaret er summen av verdi ganger frekvens.
- I **Regneark** summerer Sum et område, som `Sum(A1:A5)`.

## Se også

- [Rekke](kommando:Rekke): summerer også uendelig mange ledd.
- [Produkt](kommando:Produkt): ganger leddene sammen i stedet.
- [AritmetiskSum](kommando:AritmetiskSum): summen av en aritmetisk rekke fra første ledd og differanse.
