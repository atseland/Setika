---
id: grafikk
type: kom-i-gang
title: Kom i gang med Grafikk
summary: Tegn grafer og lag punkter og linjer i Grafikk, med CAS eller med verktøyene i verktøylinja.
commands: Linje, Nullpunkt, Skjæring
---

Velg fanen **2D** øverst i vinduet. Da står **CAS** til venstre og **Grafikk** til høyre. En funksjon, et punkt eller en linje du skriver i CAS, tegnes i Grafikk. Det du lager med verktøyene i Grafikk, får en rad i CAS.

På en smal skjerm, som en telefon eller et nettbrett på høykant, står **Grafikk** øverst og radene i **CAS** under. Åpner du det matematiske tastaturet på en telefon, er Grafikk skjult til du lukker det eller velger et verktøy.

1. Definer en funksjon. Grafen tegnes.

   ```cas
   f(x) := x^2 - 4
   → f(x) = x^2 - 4
   ```

2. Lag to punkter og linjen gjennom dem:

   ```cas
   A = (0, -2)
   → A = (0, -2)
   B = (2, 2)
   → B = (2, 2)
   Linje(A, B)
   → l: y = 2*x - 2
   ```

   Linjen heter $l$. Linjer får navn fra $l$, så $f$, $g$, … er ledige til funksjoner. Skriver du selv et navn Setika har valgt, som `l := 3`, får du navnet, og linjen får et nytt.

   Eller velg ▾ ved **Linje**, velg **Linje** og klikk to steder i Grafikk. Et klikk på et tomt sted lager et nytt punkt.

   En likning med $y$ er også en linje. `x = c` er en loddrett linje, og `y = c` en vannrett:

   ```cas
   x = 5
   → m: x = 5
   y = 4
   → n: y = 4
   ```

   I en kommando er `x = 5` en likning: `Løs(x = 5)` gir `x = 5`.

3. Velg **Flytt** (`1`) og dra et punkt. Linjen og radene som bygger på punktet, følger med.

   Skriver du om raden til punktet så den ikke gir et punkt lenger, som `A := 3`, forsvinner linjen, og raden med linjen viser en feil. Skriv punktet tilbake, så kommer linjen igjen. **Angre** (`⌘Z` på Mac, `Ctrl+Z` ellers) gir også alt tilbake.

## Når grafen ikke er synlig

Ligger det du nettopp har laget i CAS, utenfor det området Grafikk viser, står det øverst i Grafikk, for eksempel «g er utenfor utsnittet». Velg **Vis alt** for å se alle objektene, eller lukk beskjeden. Området endres ikke før du gjør det selv.

## Når en likning ikke tegnes helt

En likning i $x$ og $y$ tegnes som en kurve, også når den har en potens eller en absoluttverdi rundt seg, som `(y - x^2)^2 = 0`.

Noen likninger har løsninger Grafikk ikke finner, som `cos(x - y) = 1`. Da står det under raden at likningen kan ha løsninger som ikke blir tegnet.

## Verktøylinja

Over Grafikk står verktøygruppene: **Flytt**, **Punkt**, **Linje**, **Vektor**, **Figur** og **Mål** har hurtigtastene `1` til `6`. Så følger **Graf**, **Løs**, **Algebra**, **Kalkulus**, **Alle verktøy** og **Regresjon**. Klikk en gruppeknapp for å velge verktøyet den viser, eller ▾ for å se alle variantene. Er vinduet smalere enn 1024 px, eller får ikke hele verktøylinja plass på én rad, er gruppene mellom **Flytt** og **Mål** samlet i **Konstruer**, med hver gruppe som en overskrift i menyen. Hurtigtastene virker likt.

Øverst i Grafikk står det hva verktøyet venter på. `Esc` eller **Avbryt** stopper det.

- [Verktøyene i Punkt](verktoy-punkt.md)
- [Verktøyene i Linje](verktoy-linje.md)
- [Verktøyene i Vektor](verktoy-vektor.md)
- [Verktøyene i Figur](verktoy-figur.md)
- [Verktøyene i Mål](verktoy-mal.md)
- [Verktøyene i Graf](verktoy-graf.md)
- [Regresjon](verktoy-regresjon.md)
- [Glider](verktoy-glider.md)
- [Alle verktøy](alle-verktoy.md)
