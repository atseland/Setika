---
id: lagre-og-gjenopprette
type: veiledning
title: Lagre, åpne og gjenopprett et dokument
summary: Lagre arbeidet, åpne det igjen og få tilbake endringer etter et krasj, i appen og i webappen.
---

Alt du lagrer, ligger i én Setika-fil: CAS, grafikk, regneark, Python og besvarelsen.

## Lagre og åpne i appen

1. Velg **Arkiv** øverst til venstre. Knappen viser navnet på dokumentet og om det er lagret.
2. Velg **Lagre** (`⌘S` på Mac, `Ctrl+S` ellers). Første gang velger du navn og mappe. **Lagre som …** lagrer en kopi med et nytt navn.
3. Hvis du vil åpne et dokument, velg **Åpne …** (`⌘O` eller `Ctrl+O`), eller et dokument under **Nylige filer**.

Det du har skrevet i en CAS-rad uten å trykke Enter, blir ikke lagret. Setika sier hvilke rader det gjelder når du lagrer, og spør før du lukker eller åpner et annet dokument. Trykk Enter i raden, og lagre igjen.

Dobbeltklikker du på en fil som alt er åpen, kommer vinduet fram, og Setika sier **Filen er alt åpen.**

## Lagre og åpne i webappen

Webappen husker dokumentet bare i fanen du arbeider i. Lukker du fanen, er det borte, så lagre selv:

1. Velg **Arkiv** og **Lagre**. Nettleseren laster ned filen.
2. Kan nettleseren ikke skrive rett til en fil, spør Setika **Ble filen lagret?** Sjekk nedlastingene, og velg **Ja, lagret**, eller **Last ned på nytt**.
3. Hvis du vil åpne en fil, velg **Åpne …** og velg filen.

## Gjenopprett etter et krasj

Appen tar en sikkerhetskopi av endringene som ikke er lagret, hvert tiende sekund. Starter du appen etter et krasj, spør den **Gjenopprette arbeid?**

- **Gjenopprett** åpner sikkerhetskopien.
- **Forkast …** og så **Forkast** sletter den. **Behold** går tilbake til valgene.
- **Lagre og gjenopprett** står når dokumentet som er åpent, har endringer som ikke er lagret.

Gjenopprett arbeidet, og velg så **Lagre** så det ligger i en fil.

Kan appen ikke skrive sikkerhetskopien, for eksempel fordi disken er full, sier et varsel «Setika får ikke lagret sikkerhetskopien av dokumentet». Lagre dokumentet som fil med en gang. Varselet kommer én gang, og på nytt hvis kopien har virket og så feiler igjen.

Webappen tar kopi i nettleseren etter hver endring. Finner webappen en slik kopi når den starter, spør den **Gjenopprette arbeid?** med **Gjenopprett**, **Last ned**, som lagrer kopien som en fil, og **Ikke nå**. Kopier eldre enn ett døgn slettes.

Kan en fil ikke åpnes, se [Filen kan ikke åpnes](filen-kan-ikke-apnes.md). I en eksamensprofil kan ingen filer åpnes. Se [Eksamensprofilen og kandidatnummeret](eksamensprofil.md).

## Når en del av webappen ikke lastes

Faller nettet ut, kan det hende at 3D, Python, mattefeltet eller **Om Setika** ikke lastes. Da står det en beskjed der delen skulle vært, og resten av Setika virker som før. Velg **Prøv igjen** når nettet er tilbake. Hjelper ikke det, velg **Last inn siden på nytt**. Setika tar vare på dokumentet i nettleseren først.
