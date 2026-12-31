---
kommando: Skjæring
---

## Svaret

Lager skjæringspunktene i grafikken og viser koordinatene, ett per linje, for eksempel $A = (-2, 0)$ og $B = (3, 5)$. Finner Setika koordinatene eksakt, står punktene eksakt, og knappen til høyre i raden bytter dem til desimaltall. Er en eksakt koordinat lang, står desimaltallet på linja under. Kan skjæringen bare finnes ved et numerisk søk i utsnittet, står punktene bare med ≈ og en merknad om at det kan finnes flere. Skjærer grafene hverandre i uendelig mange punkter, som $\sin(x)$ og $y = 0$, står punktene i utsnittet med en merknad om det. Gi en av funksjonene en definisjonsmengde, for eksempel `f(x) := sin(x), 0 <= x <= 7`, så står alle punktene i den. I **3D-grafikk** kan svaret være ett eller flere punkter, en linje eller en sirkel med sentrum $M$ og radius $r$, og tre plan som `Skjæring(x + y + z = 1, y = 0, z = 0)` gir punktet der de møtes.

## Begrensninger

- To kuler som skjærer hverandre, har en sirkel felles. Den lager ikke Setika, og raden sier det.
- I planet kan argumentene være `x` og tall: `x` er grafen $y = x$, og `4` er grafen $y = 4$. Skriv `Skjæring(f, g, 2)` med to grafer og et nummer for å få punkt nummer 2. Det virker også med en kurve i 3D-grafikk.
- En likning som `x^3 + y^3 = 9` kan skjære en linje, et linjestykke eller en graf. To slike kurver, eller en slik kurve og en sirkel, kan Setika ikke skjære. Da står det i raden.
- Kan Setika vise at objektene ikke skjærer hverandre, står «Objektene skjærer ikke hverandre.» under raden: som feil for to funksjoner, som merknad for en sirkel og en linje.
- Har objektene uendelig mange punkter felles, som to like linjer, et linjestykke på en linje, en linje som er en del av kurven eller to kurver med en linje felles, står «Objektene har uendelig mange punkter felles.» som merknad. Møtes to linjestykker på samme linje bare i et endepunkt, er endepunktet svaret.
- I planet kan en kurve med parameter, som `r(t) := (t, t^2)`, ikke stå i Skjæring. Raden sier hva du kan skrive i stedet.
- Med et navn foran, `P := Skjæring(f, g)`, får det første punktet navnet, og de andre får egne navn.
- Finner det numeriske søket ingen punkter i utsnittet, står det «Ingen svar: fant ingen skjæringspunkter i det synlige utsnittet (numerisk søk). Zoom ut.». Det beviser ikke at grafene ikke møtes.

## Se også

- [Løs](kommando:Løs): x-verdiene der to funksjoner er like.
- [Nullpunkt](kommando:Nullpunkt): skjæringen med x-aksen.
