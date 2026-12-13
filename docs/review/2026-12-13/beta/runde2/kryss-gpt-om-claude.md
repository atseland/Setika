VERDICT: BLOCKERS (L1-C-03/L5-C-2, L2-C-1, L2-C-4, L2-C-10, L3-C-2, L3-C-3). Seks unike blokkere på main 53b47f84. Gjenskapt betyr kjørt med eksisterende `gap_runner`; enig betyr kontrollert i kode, ikke i brukergrensesnittet.

| ID | Dom | Alvor jeg foreslår | Kort begrunnelse |
|---|---|---|---|
| L1-C-01 | Enig | Viktig | Samme navn foreslås. Overskriving krever fortsatt bekreftelse fra operativsystemet. Samme som L5-C-1. |
| L1-C-02 | Enig | Viktig | En utløpt brukeraktivering kan låse kommandokøen. Ikke påvist ved vanlig innlasting. |
| L1-C-03 | Enig | **Blokker ↑** | Avbrutt nedlasting kan gi permanent datatap uten varsel. Samme som L1-G-1, L5-G-1 og L5-C-2. |
| L1-C-04 | Enig | Viktig | CSS-reglene gir stablede kort med minst 420 px høyde. Ikke prøvd i WebView2. |
| L2-C-1 | Gjenskapt | **Blokker** | `2n` gir også −11/2. Samme som L2-G-1. Derimot er n=11/2 gyldig for ledd nummer 2n=11 uten særskilt heltallskrav til n. |
| L2-C-2 | Gjenskapt | Viktig | Bare endepunktene av [100,100.001]. Uvanlig smalt intervall. Beslektet med L2-G-3, men annen feilmekanisme. |
| L2-C-3 | Gjenskapt | Viktig | ≈ gir 34359738370 for 2³⁵. Avrundingen er tillatt, men nullene skjuler presisjonen. |
| L2-C-4 | Gjenskapt | **Blokker ↑** | Befolkningsmodellen gir N/8 = 2704813830 med eksakt likhetstegn. Vanlig viderebruk av modeller. |
| L2-C-5 | Gjenskapt | Viktig | tan(89.9999999°) gir 572957714.4. Kanttilfelle, samme feilanslag som L2-G-5. |
| L2-C-6 | Gjenskapt | Viktig | `Bytt` gir `cas.undefined` selv om x=0 fortsatt gjelder. Ingen falsk løsning vises. |
| L2-C-7 | Gjenskapt | Viktig | Fotonenergien vises med 18 nuller etter desimaltegnet. Riktig verdi, vanskelig å lese. |
| L2-C-10 | Gjenskapt | **Blokker ↑** | Også systemet y=(x²−1)/(x−1), y=x+1 mister x≠1. Vanlig undervisning om definisjonsmengde. |
| L3-C-1 | Gjenskapt | Viktig | Midtpunkt og linje viser 6.123233996·10⁻¹⁷ i stedet for null. |
| L3-C-2 | Gjenskapt | **Blokker ↑** | Radius 0.7 gir forskjøvet punkt. Radius 1.1 mister hele berøringspunktet. Samme som L3-G-1. |
| L3-C-3 | Gjenskapt | **Blokker** | 50 punkter for identiske eksponentialfunksjoner, mens Løs gir alle reelle. |
| L3-C-4 | Enig | Viktig | Symbolsk søk gjentas ved omregning. Claudes tidsmålinger er ikke gjentatt. |
| L3-C-5 | Gjenskapt | Viktig ↑ | Gjentatt sluttpunkt avviser en vanlig trekant. Samme som L3-G-3. |
| L3-C-7 | Gjenskapt | Viktig | To linjer gir `geo.arguments`. Vanlig konstruksjon, men mulig via tre punkter. |
| L3-C-8 | Gjenskapt | Viktig ↑ | Identiske parabler gir uregnet uttrykk uten forklaring. Samme som L3-G-4, ikke L3-C-3. |
| L4-C-1 | Gjenskapt | Viktig | Store brøker og avrundet e. Lagret modell regner riktig. Samme visningsfeil som L4-G-02, annet inndata. |
| L4-C-2 | Gjenskapt | Viktig | Gradmodus viser feil faktor, men f(30) gir 0.25. Visningsfeil, ikke feil beregnet funksjonsverdi. |
| L4-C-3 | Gjenskapt | Viktig | Binomisk med n:=10 og Sum blir stående uregnet. Ugyldige parametre overlapper L4-G-04. |
| L4-C-4 | Gjenskapt | Mindre | Samme som L4-G-03. |
| L4-C-8 | Enig | Viktig ↑ | Norsk måleserie uten overskrift kan bli to heltallskolonner uten varsel. Formatet er tvetydig, så ikke blokker. |
| L5-C-1 | Enig | Viktig | Samme som L1-C-01. |
| L5-C-2 | Enig | **Blokker ↑** | Samme datatap som L1-C-03, L1-G-1 og L5-G-1. |
| L5-C-3 | Enig | Viktig | Ingen filtilknytning eller argumenthåndtering. Fil → Åpne fungerer fortsatt. |

Øvrige mindre funn: ingen innvendinger. Ikke verifisert i Windows, den ekte appen eller nettleseren. Ingen repoendringer.

Full review comments:

- [P0] Behold ulagret-status til webnedlastingen er bekreftet — /Users/mainframe/ATSeland/SkoleCAS/ui/src/files.ts:63-69
  L1-C-03/L5-C-2. **Bevist i kode, normal bruk, fantes på main.** Vanlig Lagre kvitterer før nettleseren har fullført nedlastingen. Ved avbrutt eller blokkert nedlasting kan læreren lukke fanen eller velge Ny uten varsel og miste hele dokumentet. Samme som L1-G-1 og L5-G-1.

- [P1] Kontroller sammensatte grenser i sumlikninger — /Users/mainframe/ATSeland/SkoleCAS/crates/skolecas-cas/src/command/counts.rs:24-30
  L2-C-1. **Testet, normal bruk, fantes på main.** `Løs(Sum(k;k,1,2n)=55;n)` gir også −11/2, som gjør øvre grense negativ. Kontroller selve grenseuttrykket etter innsetting. Ikke krev generelt at n er heltall når bare 2n er en indeks. Samme som L2-G-1.

- [P1] Bevar presisjonsinformasjon ved viderebruk av avrundede svar — /Users/mainframe/ATSeland/SkoleCAS/crates/skolecas-cas/src/numeric.rs:417-428
  L2-C-4. **Testet, normal bruk, fantes på main.** Etter `N:=8*10^9*1.01^100` gir `N/8` eksakt likhet med 2704813830, mens verdien er omtrent 2704813829.42. Avrundet standardform må ikke bli et eksakt heltall ved videre regning.

- [P1] Bevar definisjonsmengden i parametriske systemløsninger — /Users/mainframe/ATSeland/SkoleCAS/crates/skolecas-cas/src/solve/systems.rs:297-303
  L2-C-10. **Testet, normal bruk, fantes på main.** `Løs({y=(x^2-1)/(x-1),y=x+1};x,y)` gir `x = y - 1` uten unntaket y≠2. Dermed inngår et ugyldig punkt i løsningen. Dette er en vanlig oppgave om forkorting og definisjonsmengde, ikke bare det kunstige eksemplet x/x.

- [P1] Kvadrer sirkelradiusen uten å ødelegge dobbeltroten — /Users/mainframe/ATSeland/SkoleCAS/crates/skolecas-geo/src/graph.rs:823-823
  L3-C-2. **Testet, normal bruk, fantes på main.** Med `Sirkel((0,0),1.1)` og `f(x):=1.1-x^2` opprettes bare to skjæringspunkter. Det tredje, (0,1.1), mangler. Radius 0.7 gjenskaper også Claudes forskjøvede punkt. Samme som L3-G-1.

- [P1] Avvis falske skjæringspunkter mellom identiske grafer — /Users/mainframe/ATSeland/SkoleCAS/crates/skolecas-geo/src/input.rs:624-627
  L3-C-3. **Testet, normal bruk, fantes på main.** `Skjæring` oppretter 50 punkter mellom 2^x og e^(x·ln(2)), mens `Løs` korrekt gir alle reelle tall. Sammenfall må kontrolleres også når det numeriske søket finner punkter i avrundingsstøy.

- [P2] Foreslå et eget filnavn ved lagring av konfliktkopi — /Users/mainframe/ATSeland/SkoleCAS/ui/src/files.ts:53-53
  L1-C-01/L5-C-1. **Bevist i kode, normal bruk, fantes på main.** Kopivalget bruker vanlig Lagre som med originalnavnet. Hvis velgeren åpner samme mappe, kan læreren overskrive den nyere versjonen etter operativsystemets bekreftelse. Mappen er ikke verifisert.

- [P2] Unngå at en avvist filvelger låser webmotorens kø — /Users/mainframe/ATSeland/SkoleCAS/ui/src/web/files.ts:37-38
  L1-C-02. **Bevist i kode, kanttilfelle, fantes på main.** Hvis brukeraktiveringen utløper før `input.click()`, kan Chromium avvise velgeren uten å sende `change` eller `cancel`. Da blir alle senere motorkall stående bak et uavsluttet kall.

- [P2] Tilpass stablede arbeidskort til lave vinduer — /Users/mainframe/ATSeland/SkoleCAS/ui/src/styles/shell.css:374-379
  L1-C-04. **Bevist i CSS, normal bruk, fantes på main.** Ved eksempelvis 895 × 424 CSS-piksler stables kortene med minst 420 piksler høyde før toppfelt og verktøylinjer er trukket fra. Læreren må rulle mellom inntasting og graf.

- [P2] Avgjør smale nullintervaller i abs-ulikheter eksakt — /Users/mainframe/ATSeland/SkoleCAS/crates/skolecas-cas/src/inequality.rs:418-419
  L2-C-2. **Testet, kanttilfelle, rapportert regresjon fra R-CAS.** `Løs(abs(x-100)+abs(x-100.001)<=0.001)` gir bare endepunktene. Hele intervallet oppfyller ulikheten. Dette er ikke samme tilfelle som falske nullpunkter i L2-G-3.

- [P2] Vis presisjonen til store avrundede heltall i numerisk modus — /Users/mainframe/ATSeland/SkoleCAS/crates/skolecas-cas/src/numeric.rs:403-409
  L2-C-3. **Testet, normal bruk, fantes på main.** Numerisk modus viser 2⁴⁰ som ≈1099511628000. Standardform ville vist hvilke sifre som faktisk er beregnet. Dette er ikke i seg selv et eksakt galt svar siden raden bruker ≈.

- [P2] Begrens viste sifre nær poler og definisjonsgrenser — /Users/mainframe/ATSeland/SkoleCAS/crates/skolecas-cas/src/numeric.rs:495-495
  L2-C-5. **Testet, kanttilfelle, fantes på main.** `tan(89.9999999)` i grader gir 572957714.4 mot omtrent 572957795.13. Differansesteget kan krysse polen og undervurdere usikkerheten. Samme feilanslag som L2-G-5.

- [P2] Fjern utelukkede løsningsgrener før Bytt evaluerer dem — /Users/mainframe/ATSeland/SkoleCAS/crates/skolecas-cas/src/lib.rs:120-121
  L2-C-6. **Testet, normal bruk, fantes på main.** Etter løsning av `a x²+x=0` gir `Bytt($1;a=0)` feilen `cas.undefined`. Grenen med −1/a evalueres før den forkastes, selv om x=0 fortsatt er gyldig.

- [P2] Bruk standardform også for små tall i CAS-hovedsvaret — /Users/mainframe/ATSeland/SkoleCAS/crates/skolecas-cas/src/numeric.rs:405-407
  L2-C-7. **Testet, normal bruk, fantes på main.** En vanlig fotonenergiberegning gir `0.0000000000000000003978` fremfor 3.978·10⁻¹⁹. Verdien er riktig, men nullene gjør svaret vanskelig å lese og bruke.

- [P2] Skjul avrundingsstøy i avledede geometriske verdier — /Users/mainframe/ATSeland/SkoleCAS/crates/skolecas-api/src/format.rs:167-174
  L3-C-1. **Testet, normal bruk, fantes på main.** Rotasjon av (1,0) med 180° rundt origo gir midtpunkt (0,6.123233996·10⁻¹⁷) og linje y=6.123233996·10⁻¹⁷. Punktvis relativ opprydding dekker ikke dette.

- [P2] Unngå gjentatte symbolske skjæringssøk under draing — /Users/mainframe/ATSeland/SkoleCAS/crates/skolecas-geo/src/graph.rs:810-813
  L3-C-4. **Bevist i kode, normal bruk, regresjon fra R-GEO.** Hver omregning kan starte et nytt symbolsk søk med 300 ms tidsgrense. Det forklarer tregheten Claude målte ved draing av sirkelens sentrum. Tidsmålingene er ikke gjentatt her.

- [P2] Godta eksplisitt lukking av en mangekant — /Users/mainframe/ATSeland/SkoleCAS/crates/skolecas-geo/src/geom.rs:239-245
  L3-C-5. **Testet, normal bruk, regresjon fra R-GEO.** En trekant med det første hjørnet gjentatt til slutt gir `geo.polygonCrosses` i stedet for areal 6. Samme som L3-G-3. Dette er en misvisende feilmelding i en vanlig konstruksjon.

- [P2] Støtt vinkel mellom to linjer i 2D — /Users/mainframe/ATSeland/SkoleCAS/crates/skolecas-expr/src/commands.rs:926-926
  L3-C-7. **Testet, normal bruk, fantes på main.** To linjer med henholdsvis stigning 1 og 0 gir `geo.arguments` i stedet for 45°. Registreringen krever tre objekter. Læreren kan fortsatt konstruere vinkelen via tre punkter.

- [P2] Vis meldingen om sammenfallende grafer i CAS — /Users/mainframe/ATSeland/SkoleCAS/crates/skolecas-api/src/cas_rows.rs:2341-2346
  L3-C-8. **Testet, normal bruk, fantes på main.** To identiske parabler gir `Skjæring(x^2, x^2)` med likhetstegn uten forklaring. Samme som L3-G-4. Dette er en annen feil enn de 50 falske punktene i L3-C-3.

- [P2] Behold regresjonsmodellens lesbare form i numerisk modus — /Users/mainframe/ATSeland/SkoleCAS/crates/skolecas-api/src/cas_engine.rs:241-246
  L4-C-1. **Testet, normal bruk, fantes på main.** Heltallsdata gir store brøker og avrundet e, selv om beregningen av den lagrede funksjonen er riktig. Samme valg av visningsvei som L4-G-02, men med direkte heltallsdata.

- [P2] Fjern omregningsstøy fra trigonometriske uttrykk i grader — /Users/mainframe/ATSeland/SkoleCAS/crates/skolecas-geo/src/angles.rs:125-135
  L4-C-2. **Testet, normal bruk, fantes på main.** `f(x):=0.5*sin(x)` viser en faktor 12500000001/12500000000 foran x. Den lagrede funksjonen gir riktig verdi 0.25 ved 30°, men formelen læreren leser av, stemmer ikke med inndataene.

- [P2] Evaluer fordelingskall etter innsetting av CAS-variabler — /Users/mainframe/ATSeland/SkoleCAS/crates/skolecas-api/src/probability.rs:923-933
  L4-C-3. **Testet, normal bruk, fantes på main.** Etter `n:=10` blir `Binomisk(n,0.3,3,false)` stående uregnet med ≈. Det samme skjer i Sum. Ugyldige parametre etter innsetting overlapper L4-G-04, men gyldige kall utvider omfanget.

- [P2] Varsle ved tvetydig CSV-import med desimalkomma — /Users/mainframe/ATSeland/SkoleCAS/crates/skolecas-api/src/sheet/edit.rs:243-248
  L4-C-8. **Bevist i kode, normal bruk, fantes på main.** En norsk måleserie uten overskrift med linjene `5,5` og `6,25` kan splittes til to heltallskolonner uten varsel. Ettersom filen også kan være en gyldig CSV med to kolonner, bør brukeren få velge tolkning.

- [P2] Åpne skcas-filer som sendes til skrivebordsappen — /Users/mainframe/ATSeland/SkoleCAS/src-tauri/tauri.conf.json:25-28
  L5-C-3. **Bevist i kode, normal bruk, fantes på main.** Tauri-konfigurasjonen mangler filtilknytning, og oppstartskoden håndterer ikke dokumentstier. Lærere kan derfor ikke åpne elevbesvarelser direkte fra filbehandleren, men Fil → Åpne er fortsatt tilgjengelig.