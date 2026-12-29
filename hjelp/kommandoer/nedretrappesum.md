---
kommando: NedreTrappesum
---

## Svaret

Gir summen for $n$ like brede rektangler fra $a$ til $b$, der høyden i hver del er den minste verdien til funksjonen i delen. Hvert rektangel teller med bredden ganger funksjonsverdien, så der grafen ligger under x-aksen, teller det negativt. Summen er da ikke et areal. Med hele tall og brøker som grenser og høyst 100 deler er svaret eksakt. Med desimaltall eller flere deler kan det stå med ≈. Et eksakt svar med mer enn ti ledd vises først som desimaltall. Klikk på knappen til høyre i raden for å se det eksakte svaret.

## Begrensninger

- Antall deler må være et helt tall fra 1 til 1000, og starten må være mindre enn slutten.
- Variabelen kan stå først etter semikolon: `NedreTrappesum(x^2; x, 0, 4, 4)`.
- `SumUnder` er et annet navn på den samme kommandoen: `SumUnder(x^2; 0, 4, 4)` gir det samme som `NedreTrappesum(x^2; 0, 4, 4)`.

## Se også

- [ØvreTrappesum](kommando:ØvreTrappesum): bruker den største verdien i hver del.
- [Trapesmetoden](kommando:Trapesmetoden): bruker trapeser i stedet for rektangler.
- [Integral](kommando:Integral): gir det bestemte integralet.
