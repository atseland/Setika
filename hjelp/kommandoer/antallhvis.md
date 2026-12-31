---
kommando: AntallHvis
---

## Svaret

Gir hvor mange celler i området som oppfyller vilkåret. Vilkåret er en tekst i anførselstegn, som `">=4"` eller `"<>1"`, et tall som må stemme nøyaktig, eller et uttrykk i x, som `x > 4`. `"<>1"` teller alle de andre cellene, også tomme celler og tekst, som i Excel, mens `x <> 1` teller bare tall. `""` teller de tomme.

## Begrensninger

- Virker bare i **Regneark**. Argumentene skilles med semikolon eller komma.
- Et vilkår som ikke kan leses, som `">=a"`, gir `#VERDI` i cellen.

## Se også

- [Antall](kommando:Antall): teller alle tallene.
- [Filtrer](kommando:Filtrer): velger ut leddene i en liste i CAS.
