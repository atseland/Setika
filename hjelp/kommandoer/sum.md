---
kommando: Sum
---

## Svaret

Gir summen som et tall eller et uttrykk. Med en bokstav som øvre grense, som i `Sum(k^2; k, 1, n)`, er svaret en formel i n når motoren finner en lukket form. Med en liste eller tall skilt med komma legges tallene sammen.

## Begrensninger

- Grensene må være hele tall.
- Med høyst 1000 ledd regnes summen eksakt. Med flere ledd, opp til 100 000, regnes den med desimaltall, og svaret står med ≈. Over det gir Sum en melding om at uttrykket blir for stort.
- Finner motoren ingen lukket form for en bokstavgrense, står summen uregnet tilbake.
- Med to lister, `Sum({1, 2, 3}, {4, 5, 6})`, leses den første som verdier og den andre som frekvenser, og svaret er summen av verdi ganger frekvens.
- I **Regneark** summerer Sum et område, som `Sum(A1:A5)`.

## Se også

- [Rekke](kommando:Rekke): summerer også uendelig mange ledd.
- [Produkt](kommando:Produkt): ganger leddene sammen i stedet.
- [AritmetiskSum](kommando:AritmetiskSum): summen av en aritmetisk rekke fra første ledd og differanse.
