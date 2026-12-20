---
kommando: Hypergeometrisk
---

## Svaret

Uten `sann` til slutt gir Hypergeometrisk sannsynligheten $P(X = k)$ for antall merkede i et utvalg på n trukket uten tilbakelegging fra en populasjon på N der M er merket. Rekkefølgen er `Hypergeometrisk(N, M, n, k)`. Med `sann` til slutt gir den $P(X \le k)$. Er k ikke et helt tall, gir den uten `sann` 0 med en merknad. Med `sann` gir den uten merknad $P(X \le k)$, altså sannsynligheten for høyst det største hele tallet under k.

## Begrensninger

- Antall merkede og utvalget må være hele tall fra 0 til populasjonen.
- Med hele tall som argumenter står svaret som en eksakt brøk når nevneren i den forkortede brøken er høyst 1000 og tallene ikke er for store, som `Hypergeometrisk(20, 8, 5, 2)` $= \frac{385}{969}$. Ellers står svaret med ≈, som `Hypergeometrisk(30, 12, 5, 2)`.
- Det siste argumentet er `sann` eller `usann`. Et tall der, som `Binomisk(10, 0.5, 3, 2)`, gir en melding som foreslår hvordan du regner ut et intervall.
- Panelet **Sannsynlighet** viser den samme fordelingen med graf, tabell og intervaller, og har knappen **Kopier kommandoen**.

## Se også

- [Binomisk](kommando:Binomisk): trekk med tilbakelegging.
- [InversHypergeometrisk](kommando:InversHypergeometrisk): finner k fra en sannsynlighet.
