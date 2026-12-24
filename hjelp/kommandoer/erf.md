---
kommando: erf
---

## Svaret

Gir feilfunksjonen, $\operatorname{erf}(x) = \frac{2}{\sqrt{\pi}} \int_0^x e^{-t^2}\,dt$. `erf(0)` gir $0$. Med et annet eksakt tall inn står svaret eksakt, som `erf(1)`, med desimalverdien på linjen under. Et desimaltall inn gir bare desimalverdien, med ≈.

## Begrensninger

- erf tar ett tall. Med ingen eller flere tall gir den en feilmelding.
- Deriver og Grense kjenner erf: `Deriver(erf(x))` gir $\frac{2e^{-x^2}}{\sqrt{\pi}}$, og `Grense(erf(x); inf)` gir $1$.
- Integral uttrykker ikke svar med erf. `Integral(e^(-x^2))` gir en feilmelding, og et bestemt integral av `e^(-x^2)` med endelige grenser regnes numerisk.

## Se også

- [Integral](kommando:Integral): gir et bestemt integral, også numerisk.
