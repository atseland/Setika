---
kommando: LøsODE
---

## Svaret

Gir løsningen som en likning `y = …`. Med startverdier er løsningen én funksjon, som tegnes. Uten startverdier har den konstanter, som `C_1` og `C_2`, og en merknad sier at den generelle løsningen ikke har noen graf. Har likningen flere løsninger, står de med ∨ mellom.

## Begrensninger

- LøsODE løser likninger av første orden som er separable eller lineære på formene som støttes, og lineære likninger av andre orden med konstante koeffisienter.
- Likninger av tredje orden eller høyere gir en melding.
- En likning som verken er lineær eller separabel på en form som støttes, gir en melding som foreslår [NLøsODE](kommando:NLøsODE).

## Se også

- [NLøsODE](kommando:NLøsODE): tegner en numerisk løsning når LøsODE ikke finner noen.
- [Retningsfelt](kommando:Retningsfelt): viser stigningen i hvert punkt.
