---
id: diagram-i-regnearket
type: veiledning
title: Lag et diagram i regnearket
summary: Marker dataene, velg Diagram og en type (stolpe, linje, sektor eller histogram), og skriv tittel og aksenavn på diagrammet.
---

**Regneark** lager stolpediagram (søylediagram), linjediagram, sektordiagram, gruppert og stablet stolpediagram og histogram av cellene du markerer. Diagrammet følger cellene: endrer du et tall, endres diagrammet.

## Skriv dataene

Første kolonne er navnene på den vannrette aksen. Kolonnene etter den har tallene, én kolonne per serie.

| | A | B | C |
|---|---|---|---|
| 1 | Fag | Gutter | Jenter |
| 2 | Norsk | 12 | 15 |
| 3 | Matte | 14 | 11 |
| 4 | Engelsk | 9 | 13 |

Er den andre cellen i første rad tekst, er første rad overskrifter. Da blir overskriftene navnene på seriene og forslaget til aksenavn. Er den et tall, er første rad data. Skal tall være overskrifter, skriv dem som tekst med apostrof foran: `'1`.

En tom celle er et hull: søylen mangler, og linjen brytes der. Skriv `0` når verdien er null.

## Sett inn diagrammet

1. Marker cellene, med overskriftene, for eksempel A1:C4.
2. Velg **Diagram** i verktøylinja over cellene. Galleriet viser hver type med de markerte dataene.
3. Klikk typen du vil ha.

**Svar:** Diagrammet står til høyre for de markerte cellene. Velg **Diagram** igjen mens diagrammet er markert for å bytte type.

En type som ikke passer til dataene, er grå, og grunnen står på kortet. **Stolpe**, **Sektor** og **Histogram** trenger én tallkolonne etter den første kolonnen. **Gruppert stolpe** og **Stablet stolpe** trenger en kolonne med navn og minst to tallkolonner. **Linje** tar én eller flere tallkolonner. Har første kolonne bare tall, leses også de som navn, og kortene for **Stolpe** og **Sektor** sier det. Står det over kortene at første rad er lest som data, er tallene i første rad med i diagrammet.

## Tittel, akser og tall på søylene

Klikk **Tittel**, **Vannrett akse** eller **Loddrett akse** på diagrammet og skriv teksten. `Enter` lagrer den. Skriv enheten i aksenavnet, for eksempel `Antall elever`.

Knappen **Diagramvalg** (⋯) på diagrammet har **Vis verdier**, som skriver tallene på diagrammet, og **Fjern diagram**. Dra i diagrammet for å flytte det.

## Histogram

Til et histogram står klassene i første kolonne som intervaller, `[0, 5>`, `[5, 10>` og så videre, uten hull mellom dem, og frekvensene i andre kolonne. Søylene viser frekvenstettheten, frekvensen delt på klassebredden, så den loddrette aksen heter alltid **Frekvenstetthet**. I **Diagramvalg** velger du om tallene på søylene er frekvens eller frekvenstetthet.

Et linjediagram og et histogram kan også sendes til grafikken fra **Diagramvalg**. Se [Lag en regresjon fra data i regnearket](regresjon-fra-regnearket.md) for statistikk og regresjon av dataene.

## Diagrammet i besvarelsen

Diagrammet kommer med i besvarelsen sammen med regnearket. Se [Lag besvarelsen og lever den som PDF](besvarelse-og-pdf.md).
