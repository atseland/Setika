---
kommando: Hvis
---

## Svaret

Gir den første verdien når vilkåret er sant, ellers den andre. Uten den andre verdien er svaret 0 i **Regneark** (usant, som i Excel) og ikke definert i CAS. I regnearket kan flere vilkår følge etter hverandre: `Hvis(A1 < 1; "a"; A1 < 3; "b"; "c")`.

## Begrensninger

- I CAS må vilkåret kunne avgjøres. Med en ukjent, som `Hvis(x > 2, 10, 20)`, gir Hvis en melding. For en delt funksjon gir du den et navn: `f(x) = Hvis(x > 0, x, -x)`.
- Kommandoer som `Løs` og `Deriver` trenger et vilkår som deler tallinja i et endelig antall deler, som `x^2 < 4`. Med `sin(x) > 0` kan du bare regne ut verdier, som `f(1)`.

## Se også

- [OG](kommando:OG): flere vilkår som alle må gjelde.
- [ELLER](kommando:ELLER): minst ett vilkår må gjelde.
