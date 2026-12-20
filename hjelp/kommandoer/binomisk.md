---
kommando: Binomisk
---

## Svaret

Uten `sann` til slutt gir Binomisk sannsynligheten $P(X = k)$ når forsøket gjentas n ganger med sannsynlighet p hver gang. Med `sann` til slutt gir den $P(X \le k)$. En k som ikke er et helt tall gir 0 med en merknad.

## Begrensninger

- n må være et helt tall fra 0 til $10^9$.
- Sannsynligheten p må være et tall fra 0 til 1.
- Med hele tall og brøker som argumenter står svaret som en eksakt brøk når nevneren er liten, som `Binomisk(10, 1/2, 3)` $= \frac{15}{128}$. Ellers, og med et desimaltall som 0.5, står svaret med ≈.
- Det siste argumentet er `sann` eller `usann`. Et tall der, som `Binomisk(10, 0.5, 3, 2)`, gir en melding som foreslår hvordan du regner ut et intervall.
- Panelet **Sannsynlighet** viser den samme fordelingen med graf, tabell og intervaller, og har knappen **Kopier kommandoen**.

## Se også

- [InversBinomisk](kommando:InversBinomisk): finner k fra en sannsynlighet.
- [Hypergeometrisk](kommando:Hypergeometrisk): trekk uten tilbakelegging.
- [Normalfordeling](kommando:Normalfordeling): tilnærming når n er stor.
