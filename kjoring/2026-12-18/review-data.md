# Review data (Astra), Rust
VERDICT: BLOCKERS (Skjul R² når alle y-verdiene er like). Regresjonsvisningen gir et misvisende tall for konstante data, og diagramgalleriet gir feil begrunnelse for enkelte avviste datasett. Funnene er kontrollert mot koden, ikke ved testkjøring eller i appen.

Full review comments:

- [P1] Skjul R² når alle y-verdiene er like — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-18f93df6-49b15ba1c5b302ca/crates/setika-api/src/panels/regression.rs:363-364
  [kode] Vanlig bruk, påvist i koden og eksisterende test: Med punktene `(1,5), (2,5), (3,5)` viser lineær regresjon R² = 1.000 i stedet for «–». Filteret teller bare ulike punkter, mens `setika_num::r_squared` returnerer 1 når modellen treffer konstante data. `regression_view.rs:295` forventer fortsatt denne verdien. Sjekk også om y-verdiene varierer, uten å gjøre modellen utilgjengelig. Dette bryter D338 og kravet om riktige svar i [CLAUDE.md:7](CLAUDE.md#L7).

- [P2] Oppgi riktig grunn når diagrammet avviser tallene — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-18f93df6-49b15ba1c5b302ca/crates/setika-api/src/panels/sheet/charts.rs:155-159
  [kode] Vanlig bruk, påvist ved kodegjennomgang: Med gyldige intervaller `[0, 5>` og `[5, 10>` og frekvensene 3 og −1 blir histogrammet grått med beskjed om at det trenger intervaller. Intervallene er allerede riktige, men `fit` tolker enhver histogramfeil der linjediagrammet virker som en intervallfeil. Tilsvarende får et sektordiagram med bare nuller beskjed om at tallene ikke må være negative. Skill disse årsakene slik at eleven får vite hva som må rettes, som D339 krever.
# Review data (Astra), UI
VERDICT: BLOCKERS (F1, F2). Modellvelgeren kan låse ute en gyldig regresjonsmodell, og histogrammets faste aksebetegnelse kan overskrives. I tillegg fant jeg to viktige regresjoner i regnearket. Funnene er kodeverifisert, ikke kjørt i appen.

Full review comments:

- [P1] F1: La eleven rette ugyldig polynomgrad etter modellbytte — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-18f93df6-49b15ba1c5b302ca/ui/src/components/sheet/ModelPicker.tsx:107-110
  [kode] Vanlig bruk, regresjon fra grenen. Legg inn fire punkter, velg polynom og sett graden til 7. Bytt deretter til lineær. Polynom blir nå grått fordi grad 7 ikke passer, og `pick` avviser valget. Gradvelgeren finnes bare når polynom allerede er valgt, så eleven kommer ikke tilbake til grad 2 eller 3. Det samme kan skje ved datasettbytte fordi modellinnstillingene beholdes. Skill mellom en ubrukelig modell og en ugyldig innstilling som eleven kan rette, slik at gyldige modeller fortsatt kan velges (D338, [CLAUDE.md](CLAUDE.md#kjøringen)).

- [P1] F2: Behold fast y-aksebetegnelse på histogrammer — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-18f93df6-49b15ba1c5b302ca/ui/src/components/sheet/ChartFrame.tsx:213-215
  [kode] Vanlig bruk, regresjon fra grenen. Lag et histogram med ulike klassebredder og skriv «Frekvens» i y-aksefeltet. `ChartText` lagrer teksten uten begrensning, og `sheet_chart` i `charts.rs` godtar den. Søylehøydene viser fortsatt frekvenstetthet, men diagrammet får en misvisende aksebetegnelse som også lagres. På main var dette feltet deaktivert for histogrammer. Behold den faste betegnelsen fra D330 også ved direkte redigering, i tråd med [CLAUDE.md](CLAUDE.md#formål).

- [P2] F3: Gi eleven en vei tilbake til automatiske desimaler — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-18f93df6-49b15ba1c5b302ca/ui/src/components/sheet/SheetTools.tsx:64-68
  [kode] Vanlig bruk, regresjon fra grenen. Skriv 1.2345, velg færre desimaler til cellen viser 1.23, og erstatt deretter tallet med 1.234567. Cellen beholder to desimaler, og ingen av de nye knappene kan gjenopprette automatisk visning. På main sendte valget «Automatisk» en tom verdi til `style("decimals", ...)`. Den nye `step` sender bare faste heltall. Behold en tilgjengelig nullstilling uten å måtte angre senere redigeringer.

- [P2] F4: Flytt fokus til diagramkortet når galleriet er lastet — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-18f93df6-49b15ba1c5b302ca/ui/src/components/sheet/ChartGallery.tsx:55-59
  [kode] Vanlig bruk, regresjon fra grenen. Åpne «Diagram» med Enter når et gyldig tallområde er markert. `createPopup` søker etter første brukbare kort i én mikrotask ved åpning, men kortene opprettes først når det asynkrone `sheetApi.gallery`-svaret kommer. Ved normal asynkron transport blir fokus derfor stående på åpningsknappen, og neste Enter lukker galleriet i stedet for å velge diagram. Sett fokus etter at kortene er tegnet, forutsatt at galleriet fortsatt er åpent og brukeren ikke har flyttet fokus.