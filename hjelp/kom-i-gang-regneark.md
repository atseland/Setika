---
id: kom-i-gang-regneark
type: kom-i-gang
title: Kom i gang med regnearket
summary: Skriv tall og formler, kopier en formel nedover og finn summen.
commands: Sum, Snitt
---

Målet er en liten prisliste: fire priser uten merverdiavgift, prisene med 25 % avgift og summen av begge kolonnene.

## Tall i cellene

1. Velg **Regneark** i toppfeltet.
2. Klikk i A1 og skriv `120`. Trykk `Enter`, så går markeringen til A2.
3. Skriv `80`, `45` og `200` i A2, A3 og A4.

Fyller du en rad, går `Tab` til neste celle mot høyre. `Enter` går så til neste rad, i kolonnen du startet i. Vil du til en bestemt celle, klikker du i feltet øverst til venstre, skriver for eksempel `B3` og trykker `Enter`.

Du kan også lime inn tall fra et annet program. `1 234` leses som 1234. Tall med komma eller «kr», som `1 234,50` og `500 kr`, blir tekst og regnes ikke med; da sier en melding hvor mange det gjelder, og **Gjør om til tall med punktum** gjør dem om.

## En formel

En formel begynner med `=`. Den kan regne med andre celler.

1. Skriv `1.25` i D1. Det er faktoren for 25 % avgift.
2. Skriv `=A1*$D$1` i B1.

**Svar:** B1 viser 150. Feltet over cellene viser formelen når B1 er markert. Skriver du `=a1*$d$1`, blir det til `=A1*$D$1`.

## Kopier formelen nedover

1. Marker B1 og dra den lille firkanten nederst til høyre i markeringen ned til B4. Du kan også kopiere B1 og lime inn i B2:B4.

**Svar:** B2, B3 og B4 viser 100, 56.25 og 250. `A1` i formelen flytter seg en rad for hver rad, mens `$D$1` står fast. Uten `$` hadde B2 regnet med den tomme cellen D2 og vist 0.

Klipper du ut celler i stedet for å kopiere dem, flytter du dem: formler, diagrammer og CAS-rader som viser til cellene, viser til den nye plassen når du har limt inn.

## Summen

1. Skriv `=Sum(A1:A4)` i A5 og `=Sum(B1:B4)` i B5.

**Svar:** A5 viser 445 og B5 viser 556.25. `A1:A4` er området fra A1 til A4.

## Det du har laget

Du har en prisliste der kolonne B følger kolonne A og faktoren i D1. Endre en pris, og B og summene regnes på nytt.

Prøv dette: skriv `1.15` i D1 for 15 % avgift, eller `=Snitt(A1:A4)` i en tom celle for gjennomsnittsprisen. Vil du vise dataene i et diagram, se [Lag et diagram i regnearket](diagram-i-regnearket.md). Vil du ha statistikk eller en regresjon av dataene, se [Lag en regresjon fra data i regnearket](regresjon-fra-regnearket.md). Viser en celle en kode som `#REF`, se [En celle i regnearket viser en feilkode](feil-i-en-celle.md).
