---
kommando: Poisson
---

## Svaret

Uten `sann` til slutt gir Poisson sannsynligheten $P(X = k)$ når forventet antall hendelser er λ. Med `sann` til slutt gir den $P(X \le k)$. Er k ikke et helt tall, gir den uten `sann` 0 med en merknad. Med `sann` gir den uten merknad $P(X \le k)$, altså sannsynligheten for høyst det største hele tallet under k.

## Begrensninger

- λ må være større enn 0 og høyst $10^9$.
- Det siste argumentet er `sann` eller `usann`. Et tall der, som `Binomisk(10, 0.5, 3, 2)`, gir en melding som foreslår hvordan du regner ut et intervall.
- Panelet **Sannsynlighet** viser den samme fordelingen med graf, tabell og intervaller, og har knappen **Kopier kommandoen**.

## Se også

- [InversPoisson](kommando:InversPoisson): finner k fra en sannsynlighet.
- [Binomisk](kommando:Binomisk): et fast antall forsøk.
