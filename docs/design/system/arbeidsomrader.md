# Arbeidsområder og layout

Beskrivelsen følger appen slik den er bygget (2026-12-14). Koden er fasit: `ui/src/state/layout.ts` (hvilke paneler hver fane viser og standardbredder), `ui/src/components/app/Workspace.tsx` (panelene) og `ui/src/styles/shell.css` (toppfelt og skall). Mål er bare tatt med der de står i koden. Standardbredder kan dras: et panel kan være fra 280 px, og grafikken beholder minst 320 px.

Under toppfeltet (`toppfelt`, 64 px) ligger oppgaveradene (se «Oppgavefaner»), og under dem arbeidsflaten (`.kropp`) med en 1 px skillelinje mellom panelene. Besvarelsen (`.answer-sheet`) legger seg over arbeidsflaten når «Besvarelse» er valgt i oppgaveraden.

## Toppfeltet

Komponent: `Toppfelt`. Toppfeltet bruker `topp` i begge temaer og har tre deler fra venstre til høyre:

- **Venstre:** logomerket og «Setika». Ved siden av står filknappen med dokumentnavn og status («Uten navn», «Ikke lagret»/«Lagret»). Den åpner Arkiv-menyen.
- **Midten:** de seks arbeidsområdene som hovedfaner (`.fane.hovedfane`, `role="tab"`), i fast rekkefølge: 2D, 3D, Regneark, Python, Sannsynlighet, Kalkulator. Fanen «2D» er CAS-arbeidsområdet (`app.cas`); panelet i den heter CAS-panelet. Valgt fane har mintfarget tekst og understreking. Faner som er skjult i Innstillinger, forsvinner herfra, men fanen som er framme, blir stående.
- **Høyre:** Angre, Gjør om og en skillelinje. Så kommer «Visning» med meny og menyknappen ☰ som åpner samme Arkiv-meny som filknappen. «Visning» har Lesemodus for dysleksi, Tekststørrelse, Fargetema, Figurer fra Python, Lineær matematikk, Storskjerm og lenken «Flere innstillinger».
- **Trange vinduer:** toppfeltet velger form etter hva som får plass: normal, smal (uten merkenavnet), kompakt (navnet og «Visning» står bare for skjermleser) og brutt (arbeidsområdene på en egen linje).

**Arkiv-menyen** har disse gruppene:
- Ny, Åpne …, Lagre, Lagre som …
- Nylige filer
- Eksporter …, Eksporter animasjon …, Skriv ut …
- Innstillinger …, Hjelp og hurtigtaster …, Om Setika

«Egne verktøy» (Lag nytt verktøy, Administrer verktøy) er koblet ut (`CUSTOM_TOOLS_ENABLED` i `ui/src/state/flags.ts`) og står ikke i menyen.

## Oppgavefaner

Komponent: `Oppgavefaner`. En egen rad rett under toppfeltet, felles for alle arbeidsområder. Hver oppgave har sin egen CAS, grafikk, regneark og sitt eget Python-program.

- **Venstre:** oppgavene som faner (`.fane` i `.task-tabs`), «+» for ny oppgave. Dobbeltklikk eller F2 gir nytt navn, kryss eller Delete sletter. En oppgave med innhold slettes først etter et spørsmål, og slettingen kan angres.
- **Høyre:** segmentet Arbeid / Besvarelse og «Eksporter PDF …». Se «Besvarelse og levering» under.
- Fanen får en liten prikk (`.task-missing`) når en deloppgave mangler svar.

Oppgavefanene er ikke panelfaner: panelet har fortsatt aldri egne faner.

## 2D (CAS og grafikk)

Fanen «2D» viser CAS-panelet til venstre og grafikken til høyre. Alt eleven lager, er en rad i CAS-loggen, og loggen eier objektene. Verktøyene i grafikken gir nye rader, og øyet på hver rad viser eller skjuler objektet i grafikken. Det finnes ingen egen Utforsk-liste og ingen egne Graf- eller Geometri-faner.

- **Verktøylinja** (`Verktoykolonne`) er ett kort over hele arbeidsflaten, over CAS-panelet og grafikken. Den har både regnegruppene (Algebra, Løs, Kalkulus og Graf, som delte knapper med meny unntatt Løs) og konstruksjonsgruppene, «Alle verktøy» og en hale med «Grader», Verditabell, Regresjon, Steg for steg og «Vis grafikken». Se komponenten for grupper, kompakt form og valg av rad eller objekt.
- **CAS-panel** (standard 580 px) og **grafikk** (resten). «Vis grafikken» (`aria-pressed`) i verktøylinja viser eller skjuler grafikken. Skjult grafikk gir panelet hele bredden.
- **Panelhodet** (`.panelhode`) vises i CAS-panelet bare når en drill-visning er åpen, med tilbakepilen og vinkelmerket «Grader» (bare når vinkelenheten er grader; et trykk bytter tilbake til radianer).
- **Radene** (`.casrad`) har radnummer og øye til venstre, inndata i `mono` og svaret i `matte` i midten, og Egenskaper og Slett til høyre. En deloppgave vises som et eget merke (`b)`) som overskrift i loggen. Se komponentene CASrad og Deloppgavemerke.
- **Den aktive raden** (også når den er valgt fra grafikken) får neste-steg-knapper som passer raden: for en funksjon i planet Nullpunkt, Ekstremalpunkt, Deriver og Skjæring; for en likning Løs og Faktoriser; ellers Løs = 0, Faktoriser, Integral og Flere ▾. Det er ingen knapp for numerisk løsning; desimaler på en løst likning fås med svarformknappen på raden (`.cas-form`, = → ≈ → ✓).
- **Komponisten** heter «Rad *n*» og har ↑-knappen «Regn ut (Enter)». Til høyre over feltet står «Ny deloppgave *d*)» (Alt+D). Mens en beregning tar tid, står «Avbryt» på samme plass.
- **Drill-visninger:** Verditabell, Regresjon og Steg for steg åpnes inne i CAS-panelet i stedet for loggen. Panelhodet får da en tilbakepil, «Tilbake til CAS». Loggen beholder teksten og valget mens en drill-visning er åpen. Steg for steg gjør panelet bredere (640 px) mens det er åpent.
- **Regresjon** (`Regresjonstabell`) velges fra verktøylinja eller fra «Regresjon …» under et datasett. «Bruk modellen» legger modellen til som en rad i CAS, og en beskjed sier hvilken. Visningen blir stående; tilbakepilen lukker den.
- **Hjelpepillen** (`Hjelpepille`) står øverst og midt i grafikken. Den viser ikonet og navnet til aktivt verktøy, «**Verktøy:** hva du gjør nå» og «Avbryt Esc».
- **«Alle verktøy»** åpner et vindu med søk (som også treffer vanlige skoleord som «vinkelrett», «speil», «glider», «likning», «toppunkt»), «Sist brukt» øverst og navngitte grupper, også regnegruppene. Ingen brukerstyrt festing (pin).
- **Matematisk tastatur** åpnes over grafikken, aldri over panelet.
- **Grafikken** har visningsknappene nederst til høyre (`ui/src/components/view/ViewCorner.tsx`): Innstillinger for grafikken, Akser og rutenett, Startvisning, Vis alt, «1:1», Zoom inn og Zoom ut. «Vis alt» (`graphics.fitAll`, ikonet `fitAll`) legger utsnittet rundt alle objektene med samme regel som figuren i besvarelsen (motoren regner det, `view_fit`), og velger ulik målestokk på aksene når innholdet ellers blir en smal stripe. 3D har den også (`space_fit`): kameraet flyttes til midten av alt som vises, med boksen stor nok til å romme det; rotasjonen beholdes. Første gang 3D åpnes, rammes objektene inn på samme måte, så lenge eleven ikke har flyttet kameraet selv (`orbitMoved` i `space/orbit.ts`). Innstillinger for grafikken åpner innstillingene på fanen Grafikk (3D-kortet har ikke knappen). `Vinduoppsett(x-min, x-maks, y-min, y-maks)` i CAS gir nøyaktig utsnitt når forholdet x:y ikke er låst; med låsen på (standard) er aksene like, så ett av områdene blir større, og en beskjed (`graphics.windowLocked`) sier hva utsnittet ble, med knappen «Innstillinger» til fanen Grafikk (`showWindow` i `state/prefs.ts`). «1:1» (`graphics.equalScale`, tekstknapp; grå når aksene allerede har lik målestokk) setter målestokken tilbake uten å flytte midten. Aksene strekkes hver for seg ved å dra i en akse (markøren blir `ew-resize` eller `ns-resize`) eller med Shift (x) eller Alt (y) og hjulet. Rull med musehjulet eller klyp på styreflaten zoomer rundt pekeren. I 3D gjør hjulet og klypet det samme: stedet under pekeren, i planet gjennom midten av boksen, står i ro (`zoomToward` i `space/camera.ts`); knappene og tastene zoomer om midten. Kortet står loddrett, men vannrett langs bunnen når vinduet er lavere enn 680 px, så det ikke dekker x-aksen og navnet på den i startvisningen.

## 3D

- **CAS-panel** (standard 440 px) og **3D-kort**, med samme **verktøylinje** over begge som i 2D. Loggen eier objektene her også, og romverktøyene gir rader.
- **Verktøylinja i 3D** har ikke Graf, Verditabell og Regresjon. Gruppene er Flytt, Algebra, Løs, Deriver, Integral, Punkt, Linje, Plan, Legeme og Mål (hurtigtast 1–5 for geometrigruppene). Menyen **«Kamera ▾»** (Standard visning, Ovenfra, Forfra, Fra siden) står i halen.
- **Aksenavnene** (`.space-axis`) kan velges med tastatur og endres.
- **Hjelpepillen** brukes også i 3D.
- Se «Grafer og figurer» for hvordan flater og legemer tegnes.

## Regneark

- **Regneark-panel** (standard 680 px) og **grafikk**, med knapp i panelhodet for å vise eller skjule grafikken. Verktøylinja har «Importer CSV / XLSX …», menyknappen «Eksporter data» (CSV og XLSX; orkestratorens og Astras valg 2026-12-16, ikke brukerens) og analysehandlingene. Under 680px vindushøyde (1280 × 800 med 125 % skalering gir 536) krymper verktøylinja, navneboksen og formellinjen (knapper `mal-min`, mindre luft), og radene i rutenettet, kolonneoverskriften og deloppgavemerket går fra 40 til 36 px (`arkrad` i `tokens.css`; forslag fra W41, ikke brukerens valg). Raden er da designsystemets laveste `mal-min`, også mellom 580 og 680 px der knappene har 40. Under 580 px (1280 × 800 og 1360 × 768 med 125 %) står «Importer CSV / XLSX …», «Eksporter CSV …» og «Eksporter XLSX …» bak menyknappen «Fil» (`.sheet-file-menu`), så verktøylinja blir én rad ved standard panelbredde, og luften rundt den og formellinjen er 4 px (forslag fra W41). Med et vannrett rullefelt på 15 px (WebView2) vises sju hele rader ved 1008 × 536, seks ved 1072 × 511 og sju ved 1093 × 614 (målt i headless Chromium med feltet trukket fra).
- **Knappene i hjørnet av grafikken** ligger i en rad når grafikkpanelet er minst 360 px bredt og ellers i en kolonne langs høyre kant, så de ikke klippes av panelet ved siden av (regneark, Besvarelse).
- **Diagram** (`SheetTools`, `SheetChart`): valgene står i en egen rad under verktøylinja: type, tittel, aksenavn hver med et smalt enhetsfelt (`.sheet-unit`), avkrysningen «Vis verdier» (`.avkryss`, av som standard) og for histogram med verdier valget mellom frekvens og frekvenstetthet. Aksenavnene er fylt ut fra kolonneoverskriftene til eleven skriver selv. Tallene (`text.sheet-value` på hvit bunn `.sheet-value-bg`) står inni søylen eller like utenfor, stående i smale søyler, og ved siden av tynne segmenter; sektor har prosenten i forklaringen. Samme SVG brukes i arket og i besvarelsen. Histogram- og linjediagramkortet har en rad nederst (`ChartSend`, `.sheet-chart-send`): for histogram nedtrekkslisten frekvenstetthet eller relativ frekvenstetthet, knappen «Kopier til grafikk» (linjediagram: «Send til grafikk») og en kort tekst som sier om figuren er en kopi eller følger cellene. Aksenavnene og målestokken sendingen setter, hører til figuren (`axesFrom`, E80, sporets valg etter PLs avgjørelse): skjules eller slettes den, eller vises den ikke i deloppgaven, blir aksene x og y med 1:1 og utsnittet tilpasses; Angre gir begge tilbake. En sirkel eller mangekant som kommer til, låser 1:1. Endrer eleven aksenavn eller målestokk selv, gjelder elevens valg.
- **Statistikk** åpnes som dialog (`SheetStatsDialog`). Verdiene står på hver sin rad, aldri med skråstrek mellom (for eksempel «Minste 2» og «Største 9», ikke «2 / 9»). Regresjonsvisningen i CAS-panelet er et eget og annet sted.

## Python

Hver oppgave har ett Python-program uten deloppgave, eller ett per deloppgave (D343). Det finnes ingen filfaner.

- **Deloppgavebaren** (Deloppgavebar) over hele flaten, både kode og resultat: «Gjør til deloppgave» før det første programmet har bokstav, så «Deloppgaver:» med én fane per program og «+».
- **Editor**, **delelinje (12 px)** og **Resultat**. Fordelingen er 50/50 som standard og kan justeres fra 25 til 75 %. Valget huskes, og dobbeltklikk gir resultatet hele bredden. I «Valg for Python» kan plasseringen settes til Automatisk, Side ved side eller Over hverandre.
- **Editorhodet** har først ▶ Kjør og ■ Stopp (kvadratiske ikonknapper), så knappen «Valg for Python» og ⋯-menyen (åpne et program, eksporter som .py, kopier resultatet som bilde, «Slett programmet» nederst).
- **Editoren** er CodeMirror med linjenummer og innrykksguider. Bunnlinjen (`.kodefot`) viser «Esc og så Tab går ut av editoren» (bare når editoren har fokus) og «Linje *n*, kolonne *m*» til høyre.
- **Resultathodet** har statuschip og «Tøm». Ordet «Resultat» er bare synlig for skjermleser.
- **Resultatet** viser utskrift i `mono`, figurkort, feilkort, og input med appens vanlige inntastingsfelt og ↑-knapp.
- **Tom tilstand** (`Tomtilstand`): et grått terminalikon, «Resultatet kommer her» og «Trykk ▶ eller ⌘↩ for å kjøre programmet».

## Sannsynlighet

- **Deloppgavebaren** (`Deloppgavebar`) står over hele flaten (D346): «Gjør til deloppgave», så «Deloppgaver:» med én fane per deloppgave og «+». Bokstavlista bak ▾ har «Slett deloppgaven» nederst, som gir en beskjed med «Angre»; bilder som er satt inn, står. Hver fane har sine egne valg i begge delene, lagret i dokumentet (`Panel { selected, tabs }` i Rust).
- **Venstre panel** (320 px, D340) har det eleven kan endre, fra toppen: fanene Fordelinger / Hypotesetest (`.fane`), Graf / Tabell (`Segment`), fordelingen, Kumulativ og Normaltilnærming (`.avkryss`), parametrene med felt og glider (`.probability-params`, alltid høyden av tre parametre, så utregningen står fast), utregningen P(X ≤ b) / P(a ≤ X ≤ b) / P(X ≥ a) med grensefelt og svarfelt (`.probability-formula`), og «Sett inn i besvarelsen» (`.probability-insert`, `tekstknapp primar`). Svaret vises bare som desimaltall.
- **Grafikkfeltet** har det som utledes: tittelen («Binomisk fordeling, *n* = 10, *p* = 0.5»), boksen øverst til høyre (`.probability-box`) med *E*(*X*), Var(*X*) og *σ* (og normaltilnærmingen når den er valgt), grafen eller tabellen med området merket og en klamme med sannsynligheten over, og kommandoen i CAS med kopieringsknapp nederst til venstre (`.probability-cas`).
- **Hypotesetest** har samme oppsett. Panelet har testen, tallene og α, den alternative hypotesen som segment (*p* ≠ *p*₀, *p* < *p*₀, *p* > *p*₀; kjikvadrattestene har ikke valget), *p*-verdien og «Sett inn i besvarelsen». Testen regnes ut mens eleven skriver. Grafikkfeltet viser fordelingen under H₀ med stolpene eller arealet som gir *p*-verdien fargelagt og klamme over, og boksen med H₀, H₁, α, utvalget, teststatistikken, *p*-verdien og konklusjonen. z-, t- og kjikvadrattestene følger samme mønster.
- **«Sett inn i besvarelsen»** legger grafikkfeltet som et bilde (tittel, boks, graf og kommando, alltid i lyse farger) i deloppgaven fanen hører til (D341 Q26–27), ett bilde per innsetting. Står tabellen, er bildet likevel grafen.

## Kalkulator

Kalkulatoren er ett kort med én kolonne på 900 px midt i (`--kalk-bredde`). Med talltaster på blir kolonnen 1320 px. Fra toppen:

1. **Toppraden** har Radianer / Grader og Eksakt / Desimaltall. Til høyre står bryteren «Talltaster» og «Tøm historikken».
2. **Før første utregning** står en tomtilstand (`.kalk-tom.tomtilstand`) med én setning om hva kalkulatoren er til, og knappen «Åpne CAS» (`.tekstknapp.kant`), som bytter til 2D-fanen (E84 (5), sporets valg 2026-12-17: fanen beholdes, men formålet og veien til CAS skal være tydelige). Den forsvinner med første utregning og kommer tilbake når historikken tømmes.
3. **Historikken** fyller fra bunnen. Hver rad har en ans-pille til venstre, regnestykket i `matte` og svaret til høyre. Eksakte svar har desimaltilnærmingen under. Hele raden er én knapp som setter inn svaret.
4. **Funksjonstastene** er bare det PC-tastaturet mangler: x², xʸ, √x, ⁿ√x, |x|, 1/x (stablet), ×10ⁿ, %, °, π, sin, cos, tan, de omvendte, ln, log, eˣ, e, n!, nCr, nPr, ans, piltaster, parenteser, Forrige og Tøm.
5. **Talltastene** (valgfritt) står til høyre i samme verktøylinje.
6. **Feltet** ligger nederst med ↑-knappen «Regn ut (Enter)», som i resten av appen.

## Besvarelse og levering

- **Besvarelsen** (`Besvarelse`) legger seg over arbeidet når «Besvarelse» er valgt i oppgaveraden (D341): toppteksten, valgene og hva som mangler svar til venstre, og hele besvarelsen som ett langt redigerbart ark til høyre, med radene (●/○), figuren med «Juster», regneark, Python og tekstsvarene. Sidene lages først i PDF-en (`Levering og PDF`).
- **Eksporter PDF …** er hovedknappen i oppgaveraden.

## Dialoger

- **Modale dialoger** har `scrim` bak og `radius-xl`. Tittelen står øverst til venstre. Dialoger som kan lukkes uten følger (Innstillinger, Eksporter), har lukkeknapp til høyre; dialoger som krever et svar («Ble filen lagret?», «Dokumentet er ikke lagret»), har ingen, og Esc gjør det samme som lukkeknappen ville gjort (brukerens valg 2026-12-17, M5 i `beslutninger.md`).
- **Feltene** har etikett over og hjelpetekst under.
- **Knappene** står nederst til høyre, med hovedknappen sist og et verb («Gi nytt navn», «Lagre …»). Et valg som «Ikke lagre» står til venstre.
- **Innstillinger** har navigasjon til venstre (Generelt, Regning, Grafikk, Python, Lesing og syn) og innhold til høyre. Navigasjonen er et eget tilfelle av faner (`role="tab"`) inne i en dialog. Nederst står «Bruk også i nye dokumenter», Avbryt og Bruk.
- **Kommandohjelp** har søk og kategori øverst, treff og beslektede kommandoer til venstre, og skrivemåter og eksempler med «Sett inn» til høyre.
- **Om Setika** (`Om-dialog`) åpnes fra Arkiv-menyen: versjon, opphav, Apache-lisensen og tredjepartslisenser.
- **PDF-forhåndsvisning** er ikke en dialog, men en visning over arbeidet (se «Besvarelse og levering»).
