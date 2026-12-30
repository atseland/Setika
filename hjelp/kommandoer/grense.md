---
kommando: Grense
---

## Svaret

Gir grenseverdien når variabelen går mot verdien. Verdien kan være `inf` eller `-inf`, og svaret kan være $\infty$ eller $-\infty$. Uten fjerde argument er grensen tosidig; `+` gir grensen ovenfra og `-` grensen nedenfra.

## Begrensninger

- Finnes ikke grensen, eller kan den ikke bestemmes, gir Grense en feilmelding. `Grense(1/x; x, 0)` gir feilmeldingen, fordi grensene ovenfra og nedenfra er ulike.
- Uttrykket må være definert nær verdien. `Grense(sqrt(x); x, -1)` gir feilmelding. Er det bare definert på den ene siden, er det grensen derfra som gis: `Grense(sqrt(x); x, 0)`.
- Noen grenseverdier regnes ut numerisk og står med ≈, også når den eksakte verdien er et helt tall.
- Har uttrykket bare én variabel, kan den utelates: `Grense(x^2; 3)`.

## Se også

- [inf](kommando:inf): uendelig som verdi.
- [Deriver](kommando:Deriver): den deriverte, som er en grenseverdi.
