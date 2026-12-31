---
kommando: Filtrer
---

## Svaret

Gir en ny liste med leddene som oppfyller vilkåret, i samme rekkefølge.

## Begrensninger

- Vilkåret skrives med x for leddet, eller med en annen bokstav som oppgis til slutt: `Filtrer(l; k < 3, k)`. For punkter er x og y koordinatene, og `Filtrer(l; Avstand(Z, (0, 0)) > 3, Z)` velger etter avstanden fra et punkt.
- Et vilkår uten variabelen, som `Filtrer({1, 2}; 3)` eller `Filtrer({1, 6}; x > 3, k)`, gir en melding.
- Er vilkåret ikke definert for et ledd, som `1/x > 0` for 0, eller avhenger det av en ukjent bokstav, gir Filtrer en melding.

## Se også

- [AntallHvis](kommando:AntallHvis): teller verdiene i stedet, i regnearket.
- [Del](kommando:Del): velger etter nummer i stedet for vilkår.
