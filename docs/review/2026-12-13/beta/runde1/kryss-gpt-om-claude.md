# Krysskontroll av Claude, runde 1

## Del A

Mine vurderinger etter beta-README. L2-C er utenfor oppdraget. «Bare lest [kode]» inkluderer visuell kontroll av de oppgitte bildene i lys-1366 og lys-1366-ekstra der det er relevant. Ingen ny appkjøring. Filnavn er relative til det aktuelle crate-et eller ui/src. Rettingene er mine forslag.

### L1-C-01
**Delvis · bare lest [kode] · viktig.** 780 logiske piksler overstiger både 768 og 1080/1,5 = 720 før vindusrammen. Startstørrelsen er bekreftet, faktisk plassering på Windows er ukjent. Se src-tauri/tauri.conf.json:14 og src-tauri/src/lib.rs:475–503. Tilpass ytre mål til arbeidsområdet ved oppstart.

### L1-C-02
**Delvis · bare lest [kode] · viktig ved bekreftet klipping.** Bildet 15 viser rullbar historikk ved 768 px. En halv rad ved kanten er normalt. Ved bredde ≤1100 kan valgfrie talltaster stables, mens tastaturet har fast plass og historikken kan krympe til null (calculator.css:22–24,111,175 og choices.ts:88). Forsvinning ved 690 px er ikke påvist. La tastaturet rulle før siste svar forsvinner.

### L1-C-03
**Delvis · bare lest [kode] · viktig.** Bildene 02 og 30 viser at feilkortet tar plass fra loggen. Høyde ≤480 utløser siderulling (a11y.css:169–182), men minste vindushøyde er selv 480 og 150 % alene bestemmer ikke høyden. Antall rader ved 535 px er et anslag. Begrens høyden på feilkortet og bevar tilgang til raden med feil.

### L1-C-04
**Delvis · ja [kjørt] · viktig.** gap_runner gir gjentatt tekst for "Løs likningen", figur for Tekst("Løs likningen") og parse.unmatched ved ) i «a) Løs likningen». Feilen forklarer syntaksen korrekt, men gir ingen vei videre. Motorprøven avgjør ikke alle skrivemåter i UI. Foreslå å sette deloppgavemerket alene når raden begynner slik. Eget oppgavetekstfelt er et produktvalg.

### L1-C-05
**Enig · bare lest [kode] · viktig.** Bilde 23 viser hjelpen uten merkene. Panelet starter lukket (choices.ts:93), og teksten står fast (DeliveryPreview.tsx:93, nb.json:1283). Fortell hvor utvalget endres og skill besvarelsen fra eventuell full logg.

### L1-C-06
**Enig · bare lest [kode] · viktig.** Bilde 15 viser to like brytere. CalculatorPanel.tsx:26,439–446 endrer lokal desimalvisning, mens prefs.ts:179–186 skriver vinkelmålet til dokumentet. Merk vinkelmålet «hele dokumentet» slik at en kort beregning ikke uventet endrer andre flater.

### L1-C-07
**Delvis · bare lest [kode] · mindre.** Bilde 02 viser bare ikoner. Workspace.tsx:165–192 har både title og aria-label. Problemet er synlig forklaring, særlig ved berøring. Bruk korte navn der det er plass.

### L1-C-08
**Enig · bare lest [kode] · mindre.** Bildene 11 og 20c og nb.json:520,624,1154 viser tre betydninger. Kall kameramenyen «Synsvinkel» og feltet i innstillingene «Grafikkvindu».

### L1-C-09
**Enig · bare lest [kode] · mindre.** Bilde 20e og SettingsPreferences.tsx:439–454 viser to innganger til samme verdi. Segmentet viser nærmeste trinn. Samle hurtigvalg og presis størrelse under én etikett.

### L1-C-10
**Enig · ja [kjørt] · mindre.** pdffonts på eksport-test.pdf viser Atkinson Hyperlegible Next Italic og STIX Two Math. delivery.css:150–159 velger tekstskrift for variabler for å bevare Unicode. Prøv STIX Two Text kursiv og sjekk kopiering før bytte.

### L1-C-11
**Delvis · bare lest [kode] · mindre.** Bilde 20d viser en svak ring rundt valgt alternativ sammenlignet med de tomme. a11y.css:152–161 setter størrelse, ingen dokumentert feil i valgtilstanden. Sjekk kontrast i begge webvisningene før eventuell ny stil.

### L1-C-12
**Delvis · bare lest [kode] · mindre.** 13 og 27 viser ulik veiledning før kjøring. 26 viser allerede en gyldig normalfordeling. Tabell er for diskrete fordelinger (ProbabilityDistribution.tsx:549–564), og normaltilnærming til normalfordelingen er overflødig. Tydeliggjør neste handling i hypotesetesten og forklar deaktivert tabell.

### L1-C-13
**Uenig · bare lest [kode] · mindre.** «Rate» er også et norsk fagord. Identisk tekst i nb.json og nn.json:344 og engelsk beviser ingen oversettelsesfeil. Eventuelt forklar λ som forventet antall hendelser i intervallet.

### L1-C-14
**Enig · bare lest [kode] · mindre.** Bilde 23b viser kun bekreftelse. delivery.ts:149–153 leser bare done. Vis filnavnet dersom eksportkallet utvides til å returnere det.

### L1-C-15
**Enig · bare lest [kode] · mindre.** På bilde 11 havner −2 på neste linje. Uttrykket x²/8 − y²/8 − 2 er riktig. Det er ikke målt om én linje er mulig. Prøv tettere avstand før linjebrudd uten å kutte ledd.

### L3-C-1
**Enig · ja [kjørt] · blokker.** l3samp '1/(x-1)^2' -5 5 800 gir en tredje linje ved x=1,00001220703125 fra y=0 til 6710886399,95. Funksjonen er strengt positiv og udefinert ved 1. Dette forfalsker en vanlig asymptotedemonstrasjon. skolecas-num/src/sample.rs:272–292 kan returnere b uklippet når hi rundes til 1. Forkast segmenter helt på samme utside før divisjon og test pol på prøvepunkt. Mellomverdiene er ikke instrumentert.

### L3-C-2
**Enig · ja [kjørt] · viktig.** l3exp med A=(1,0), O=(0,0), B=Roter(A,O,90°), show B gir (6,123233996·10⁻¹⁷,1) med ≈. Fasit (0,1) følger av cos 90°=0. Komponentvis visning i skolecas-api/src/format.rs:126 bevarer resten. Bruk eksakte kvartomdreininger. En generell terskel ville også skjule reelle små koordinater.

### L3-C-3
**Enig · ja [kjørt] · viktig.** gap_runner gir e−8 og 2·E3. l3exp gir tomt kjeglesnitt for x²+y²=1e-8. Det stemmer for e−8<0, mens vitenskapelig notasjon gir radius 10⁻⁴. skolecas-expr/src/lexer/literals.rs:8–28 avslutter tallet før e. Gi avklaring ved tvetydighet og vis 1·10^(-8) som entydig form.

### L3-C-4
**Enig · ja [kjørt] · viktig.** For f(x)=x²−2 avvises PunktPå(f,1). l3exp gir Ignored på (2,2), Created med vanlig punkt på (1,−1), så Pending og Ignored med tangentverktøyet. Begge punktene ligger på grafen. Tangenten ved x=1 er y=2x−3. skolecas-geo/src/definition.rs:72–83 og tools/slots.rs:101–103 utelater funksjoner. Støtt x som parameter for funksjonsgrafer og bruk eksisterende tangentberegning.

### L3-C-5
**Enig · ja [kjørt] · mindre.** e=Linje((0,2),(1,2)) gir krav om x eller y (skolecas-geo/src/expression.rs:326). Ved tydelig objekttildeling bør meldingen forklare navnekonflikten. Behold gyldige likninger med konstanten e.

### L3-C-6
**Enig · ja [kjørt] · mindre.** To definisjoner x² og Skjæring(f,g) gir «Zoom ut» (skolecas-geo/src/input.rs:82). Alle x er løsninger. Gjenkjenn identiske uttrykk med samme domene. Likhet i endelig mange prøver beviser ikke identitet.

### L3-C-7
**Enig · ja [kjørt] · mindre.** I space gir P=(0,0,0), k=Sphere(P,2), show k engelsk definisjon og korrekt x²+y²+z²=4. Lokaliser funksjonsnavnet ved visning, behold opprinnelig inndata. Endelig UI-tekst er ikke kontrollert.

### L4-C-1
**Enig · ja [kjørt] · blokker.** apiprobe gir 0,12 for 1/8 i numerisk CAS og 0,125 i celle ved to desimaler, samt 12 for 12,5 i kalkulatoren ved null desimaler. Halvveis til partall er en legitim regel, men avviker fra skolens 0,13 og 13 i vanlige oppgaver. skolecas-api/src/format.rs:170 bruker standardformatering. Bruk desimal avrunding med halve bort fra null og test negative tall og 1,005.

### L4-C-2
**Enig · ja [kjørt] · viktig.** RegLin på (1,2),(2,3.9),(3,6.1),(4,8) og direkte f(x):=2.02x-0.05 gir begge 101*x/50 - 0.05 i numeric. Minste kvadrater gir 10,1/5=2,02 og konstant 5−2,02·2,5=−0,05. Verdien er riktig. Bevar desimalkoeffisienter i numerisk visning av funksjoner. Nøyaktig omskrivingssted er ikke isolert.

### L4-C-3
**Delvis · ja [kjørt] · viktig.** Histogram({0,10,20,50},{5,8,3}) gir cas.notList. skolecas-geo/src/paths.rs:121–130 tar et antall klasser, og skolecas-api/src/stats.rs:233–236 velger Sturges. Gitte grenser er en utvidelse. Feilen bør vise gyldige former. Ved frekvenstetthet skal høydene være 0,5, 0,8 og 0,1 slik at arealene summerer til 16.

### L4-C-4
**Delvis · ja [kjørt] · mindre.** Normal(0,-1,1) og Binomisk(10,1.3,3,false) returneres uendret uten feil. Standardavvik må være positivt og sannsynlighet i [0,1]. Derimot er P(X=2,5)=0 riktig for heltallig X. Valider kjente parametre før symbolsk retur og forklar endepunkter for inversfordelinger separat.

### L4-C-5
**Enig · ja [kjørt] · mindre.** R2 med punktene fra C-2 returneres uregnet. Uten valgt modell er det ingen entydig R². For regresjonslinjen er restkvadratsummen 0,018 og totalen 20,42, altså R²≈0,9991185. Vis at modellen må oppgis som andre argument.

### L4-C-6
**Delvis · ja [kjørt] · mindre.** apiprobe gir #SYNTAKS for =Sum(C:C). Dette er manglende støtte for en skrivemåte. Foreslå et avgrenset område i feilmeldingen. Ved eventuell støtte må en formel i C selv oppdage sirkelreferanse.

### L4-C-7
**Delvis · ja [kjørt] · mindre.** proportion_test(15,20,0.5,Greater,0.95) gir z=√5 og p=0,01267366, riktig for oppgitt z-test (nb.json:370). Eksakt binomisk hale er summen av binomialkoeffisientene fra 15 til 20 delt på 2²⁰ = 0,02069473. Begge forventede antall er 10 og passerer grensen 5 (hypothesis.rs:370–383). Merk resultatet «normaltilnærming». Eksakt test er et eget tilbud.

### L5-C-1
**Enig · ja [kjørt] · viktig.** To Host-økter i isolert mappe gjenga både sletting ved avslag i B og ved lagring i A. Neste autosave i B uten endring gjenopprettet ingenting. Ny Host fant ingen kopi. Se skolecas-api/src/backup.rs:12,66–68. Bruk egne filer per økt og skill aktive økter fra foreldreløse kopier. Tap av selve dokumentet krever også unormal avslutning.

### L5-C-2
**Enig · bare lest [kode] · mindre.** src-tauri/src/pdf.rs:83,94,97 setter norske årsaker inn i en oversatt melding. Sjeldne feilbaner. Send oversettbare årsakskoder og behold eventuelle systemdetaljer separat.

### L5-C-3
**Delvis · bare lest [kode] · mindre.** src-tauri/src/pdf.rs:71–97 frigir BUSY i Drop. Tidsavbrudd alene beviser ingen permanent lås. Den krever at plattformen beholder jobben på ubestemt tid. Vis status etter tidsavbrudd og tilby trygg avbrytelse der plattformen støtter det. Ikke slipp sperren mens gammel jobb kan skrive.

### L5-C-4
**Enig · ja [kjørt] · mindre.** l5probe open i debug ga 0,74 og 4,29 s totalt ved 1000 og 3000 ledd, mot 0,89 s for 3000 uavhengige. ui_snapshot alene tok 0,231, 1,761 og 0,094 s. Totalen inkluderer etterfølgende RPC-kall. Veksten er forenlig med kvadratisk arbeid, men beviser ikke kompleksiteten. Profiler objektlisten før eventuell mellomlagring. Avbrudd er ikke prøvd.

### L5-C-5
**Enig · bare lest [kode] · mindre.** skolecas-api/src/host.rs:68 kaller skolecas-doc/src/file.rs:288 på datamappen. Et krasj før omdøping kan etterlate filer utenfor den. Spor egne midlertidige filer og vurder gjenoppretting før rydding. Filnavnmønster alene er for svakt i brukerens mappe.

### L5-C-6
**Delvis · bare lest [kode] · mindre.** skolecas-api/src/sheet/files.rs:53–64 bruker char::from etter ugyldig UTF-8. Da blir Windows-1252-byte 0x80 kontrolltegnet U+0080 i stedet for €. ÆØÅ rammes ikke. Begrens påstanden til aktuelle CSV-filer. Bruk Windows-1252 som reserve for disse.

## Del B

- **L1-G-1 – godtar.** Mindre inntil klipping er bekreftet, viktig hvis bekreftet. Talltaster er av som standard, og bredde 1280 utløser ikke stabling.
- **L1-G-2 – står på mitt.** Viktig. DeliveryPreview.tsx:93 lover utelatelse rett under valget, mens delivery.rs:151–160 legger ved alle rader. Læreren kan sende med arbeid som skulle holdes utenfor.
- **L2-G-1 – står på mitt.** Blokker. Ny gap_runner ga alle reelle for x/x=1 og x<0 for Løs(sqrt(x)^2=x,x<0;x), der fasiten er tom mengde. Å demonstrere bortforkorting og x=0 er vanlig bruk, og candidates.rs:556–557 mister betingelsene også uten intervall.
- **L2-G-3 – godtar.** Viktig. Fortegnsfeilen krever uvanlig små steg for en vanlig undervisningsdemonstrasjon.
- **L3-G-1 – står på mitt.** Blokker. En skrå takkant fra høyde 1 til 2 over grunnplanet er en ordinær modell med minsteavstand 1. Svaret 0 gjelder den forlengede linjen.
- **L3-G-3 – godtar.** Mindre. Den smale toppen er under pikselbredde, og sinus krever spesielt samsvar mellom oppløsning og periode.
- **L3-G-5 – godtar.** Mindre. Avstanden ligger innenfor toleransen ved tangering. Behold stabiliteten under drag.
- **L4-G-02 – står på mitt.** Blokker. En frekvenstabell over summerte desimalmålinger kan telle en grenseverdi dobbelt. statistics.rs:23–31 bruker to uforenlige sammenlikningsregler.
- **L4-G-03 – står på mitt.** Blokker. Ny Session::stats_one på A1:A5 med 0, 0.1, 0.2, 0.3, 0.4 ga automatisk [1,1,2,1] mot [1,1,1,2] etter klassereglene. En enkel jevn serie er nok, uten manuelt klassevalg eller beregnede data.
- **L4-G-04 – godtar.** Blokker. L4-C-1 bekrefter omfanget på tvers av flater og presisjonsvalg.
- **L5-G-1 – står på mitt.** Blokker. Arbeid på samme synkroniserte dokument hjemme og på skolen er en vanlig lærerflyt. En gammel økt kan overskrive lagret arbeid uten varsel, og ekstern versjonshistorikk er ingen garanti.
- **L5-G-3 – godtar.** Mindre. Manglende program med ellers lesbart arkiv er ikke påvist ved vanlig lagring. Varsle likevel ved manglende forventet oppføring.

**Dekket.** 35 Claude-funn og 12 innvendinger. Kjøringer med gap_runner, l3exp, l3samp, apiprobe, pdffonts og egne Rust-prøver under /tmp/skolecas-beta-r1/kryss-gpt/.

**Ikke dekket.** L2-C, ny bred feiljakt og e2e.

**Ikke verifisert.** Windows-skalering, ekte parallelle appprosesser, heng i plattformens PDF-kall og ytelse i release. Kjørte funn viser representative tilfeller, ikke alle variantene i originalrapportene.
