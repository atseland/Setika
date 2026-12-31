# Grafer og figurer

## 2D-grafikk (2D, Regneark)

- **Bakgrunn og rutenett:** grafikken ligger på `flate`. Rutenettet (`.g-rute`) er `linje`, ett for hver andre enhet. Aksene (`.g-akse`) er `blekk`, og akseverdiene er tekst i `mono` og `blekk-dempet`. Tallene tegnes etter alle kurver og har en glorie i `flate` (`strokeText` under teksten), så de leses over kurver og rutenett i både lyst og mørkt tema og i PDF/eksport (samme tegnekode).
- **Kurver** har runde ender (tegnes i `crates/setika-api/src/render/draw.rs`):
  - første kurve heltrukket i `matte`
  - andre kurve stiplet i `fysikk`
  - flere kurver får egne strektyper, aldri bare ny farge; fargene er `kurve-3` til `kurve-6`
- **Navn:** hver kurve har navnet sitt (*f*, *g*) i kursiv `matte` ved enden, i samme farge som kurven og på en liten `flate`-lapp.
- **Punkter:** fylte sirkler i `blekk` med `flate`-kant (`crates/setika-api/src/render/draw.rs`). Navnet (*A*, *B*) følger valgt matematikkskrift i kursiv (`.g-punkt-h`).
- **Merket i CAS-loggen** (`.pattern-badge` i venstre kant av raden) viser det samme som tegnes: en loddrett strek med samme strektype, eller punktmerket.

## 3D

- **Kamera:** sett ovenfra og på skrå, med standardvinklene i `ui/src/space/`. Ikke bruk 45° eller 40°: da ser du langs de rette linjene i sadelflaten, og den kollapser til en linje. Unngå 0° og 90°, der en akse forsvinner.
- **Navn:** flater heter *f* og skrives «*f*(*x*, *y*) = …» i CAS-loggen. Bare aksen heter *z*.
- **Flater (brukerens valg S2)** har jevn lyssetting mellom hjørnene. Standardnettet har omtrent ti intervaller per retning, uavhengig av antall trekanter. Hjelpelinjer, ytterkanter og dekkevne står i `ui/src/space/renderer.ts` og `ui/src/design/components.css`. Silhuetten får ekstra fylde ved slake synsvinkler. Lukkede legemer beholder sine egne konturer. Se `crates/setika-space/src/surface.rs`, `ui/src/space/shading.ts` og `ui/src/space/renderer.ts`.
- Hjelpenettet tegnes over flatefyllet. Akser, punkter og navn har egne tegneregler.
- **Legemer** er gjennomsiktige:
  - Kuben har lett `blekk`-fyll, ulikt på de tre synlige sidene.
  - Kula har et radialt `fysikk`-fyll, så den ser rund ut og skiller seg fra bakgrunnen.
  - Verdiene står i `ui/src/space/renderer.ts`.
- **Skjulte kanter** er stiplet. Det gjelder både kantene bak på kuben og bakre halvdel av ekvator på kula.
- **Aksene** har små streker og tallene 2 og 4 i `mono` og `blekk-dempet`. Tallene ligger i HTML-laget over lerretet, altså alltid foran flatene, med en smal glorie i `flate` (`.space-label.g-tall-h` i `styles/space.css`; i PNG-bildet `strokeText`). Et tall bak en flate vises likevel, men dempet av gloria. I 3D plasseres hvert tall ved sitt eget aksemerke, og tall som overlapper eller kunne hørt til en annen akse, utelates; reglene og målene står i `ui/src/space/ticks.ts` (felles for visningen og PNG-bildet; testet i `ui/e2e/space-ticks.test.mjs`).

## Python-figurer

### «Som i Python» (standard)

Figuren tegnes nøyaktig slik matplotlib gjør det, uten pynt:
- hvit `py-bakgrunn`, ramme rundt hele plottet og akseverdiene matplotlib velger (for eksempel −2.0 … 2.0)
- seriefargene `py-c0` og `py-c1`, heltrukket
- forklaringsboks bare hvis koden kaller `plt.legend()`
- ingen rutenett, ingen akser gjennom origo og ingen navn ved kurvene
- figuren er hvit også i mørkt tema

### «Lettlest»

Lettlest velges under Visning → Figurer fra Python, eller i Innstillinger → Python. Data, aksegrenser, akseverdier og tittel er de samme som i «Som i Python». Det som endres:
- tykkere linjer
- seriefargene `py-lettlest-1` og `py-lettlest-2` (`py-lettlest-2-tekst` er en mørkere variant av den andre, brukt til tekst, siden den under 4,5:1 mot hvitt)
- egen strektype og egne merker per serie (rund og heltrukket, firkant og stiplet)
- større tekst
- bare forklaringsboksen, ingen navn ved enden av kurvene (brukerens valg 2026-12-17, M3 i `beslutninger.md`)

Lettlest tegner bare en figur der den kan tegne alt: kurver, punkter, søyler, kakebiter og tekst i aksene. Har figuren noe annet (hjelpelinjer med `axhline`, piler, feilstreker, fylte områder, trappelinjer, boksplott, åpne ringer, matteskrift mellom `$`, dreid tekst, en tittel på tegnforklaringen, flere delplott), vises originalen uten merknaden, så ingenting faller bort (D166; `_all_redrawable` i `skolepy_mpl.py`).

Under en figur Lettlest har tegnet, står merknaden (`.tilpasset`):

> **Tilpasset av Setika.** Figuren ser annerledes ut enn det koden din tegner. Vi har lagt til tykkere linjer, merker, andre farger og større tekst for å gjøre den lettere å lese. Tallene og kurvene er de samme.
> [Slik gjør du det selv i koden] [Slå av under Visning]

«Kopier» og «Lagre» gir originalen.

### Figurkortet

Kortet har «Figur *n*» og «Laget av plt.show() på linje *n*» øverst, figuren i midten og tekstknappene Kopier, Lagre … og Send til CAS og grafikk nederst. Figuren har en tekstbeskrivelse for skjermleser i begge visningene.
