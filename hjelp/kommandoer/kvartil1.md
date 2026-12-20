---
kommando: Kvartil1
---

## Svaret

Gir den nedre kvartilen: medianen av den nedre halvdelen av de sorterte tallene. Med et oddetall antall tall er den midterste verdien ikke med i noen av halvdelene, så `Kvartil1(1, 3, 5, 7, 9)` gir $2$.

## Begrensninger

- Tallene kan stå i en liste, `Kvartil1({3, 5, 10})`, eller etter hverandre med komma, `Kvartil1(3, 5, 10)`. I **Regneark** tar den et område.
- Med to lister, verdiene og frekvensene, regnes hver verdi med så mange ganger frekvensen sier: `Kvartil1({1, 2, 3}, {2, 3, 1})`.

## Se også

- [Kvartil3](kommando:Kvartil3): den øvre kvartilen.
- [Median](kommando:Median): den midterste verdien.
- [Boksplott](kommando:Boksplott): viser kvartilene i et diagram.
