# Arbeidsområder og layout

Beskrivelsen følger appen slik den er bygget. Koden er fasit: `ui/src/state/layout.ts` (hvilke paneler hver fane viser og standardbredder), `ui/src/components/app/Workspace.tsx` (panelene) og `ui/src/styles/shell.css` (toppfelt og skall). Mål er bare tatt med der de står i koden. Standardbredder kan dras: et panel kan være fra 280 px, og grafikken beholder minst 320 px.

Under toppfeltet (`toppfelt`, 64 px) ligger oppgaveradene (se «Oppgavefaner»), og under dem arbeidsflaten (`.kropp`) med en 1 px skillelinje mellom panelene. Besvarelsen (`.answer-sheet`) legger seg over arbeidsflaten når «Besvarelse» er valgt i oppgaveraden.

## Toppfeltet

Komponent: `Toppfelt`. Toppfeltet bruker `topp` i begge temaer og har tre deler fra venstre til høyre:

- **Venstre:** logomerket og «Setika». Ved siden av står filknappen med dokumentnavn og status («Uten navn», «Ikke lagret»/«Lagret»). Den åpner Arkiv-menyen.
- **Midten:** de seks arbeidsområdene som hovedfaner (`.fane.hovedfane`, `role="tab"`), i fast rekkefølge: 2D, 3D, Regneark, Python, Sannsynlighet, Kalkulator. Fanen «2D» er CAS-arbeidsområdet (`app.cas`); panelet i den heter CAS-panelet. Valgt fane har mintfarget tekst og understreking. Faner som er skjult i Innstillinger, forsvinner herfra, men fanen som er framme, blir stående.
- **Høyre:** Angre, Gjør om og en skillelinje. Så kommer «Visning» med meny og menyknappen ☰ som åpner samme Arkiv-meny som filknappen. «Visning» har Lesemodus for dysleksi, Tekststørrelse, Fargetema, Figurer fra Python, Lineær matematikk, Storskjerm og lenken «Flere innstillinger».
- **Trange vinduer:** toppfeltet velger form etter hva som får plass: normal, smal (uten merkenavnet), kompakt (navnet og «Visning» står bare for skjermleser) og brutt (som kompakt, med arbeidsområdene på en egen linje; telefon).

**Arkiv-menyen** har disse gruppene:
- Ny, Åpne …, Lagre, Lagre som …
- Nylige filer
- Eksporter …, Eksporter animasjon …, Skriv ut …
- Innstillinger …, Kommandohjelp …, Brukerhjelp, Send tilbakemelding, Om Setika. «Send tilbakemelding» åpner skjemaet på cas.lektorseland.no i nettleseren (en ny fane i webappen) og er borte under eksamen, i eksamensprofilen, i Safe Exam Browser og i en TAO-prøve (`?tao=1`).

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
- **Radmenyen** åpnes med høyreklikk, Shift+F10 eller langt trykk på raden og har bare «Definisjonsmengde …» (funksjonsrader), «Gi nytt navn …» og «Innstillinger …» (D344 K2). Det er ingen knapper under den aktive raden; desimaler fås med svarformknappen på raden (`.cas-form`, = → ≈ → ✓).
- **Komponisten** heter «Rad *n*» og har ↑-knappen «Regn ut (Enter)». Til høyre over feltet står «Ny deloppgave *d*)» (Alt+D). Mens en beregning tar tid, står «Avbryt» på samme plass.
- **Drill-visninger:** Verditabell, Regresjon og Steg for steg åpnes inne i CAS-panelet i stedet for loggen. Panelhodet får da en tilbakepil, «Tilbake til CAS». Loggen beholder teksten og valget mens en drill-visning er åpen. Steg for steg gjør panelet bredere (640 px) mens det er åpent.
- **Regresjon** (`Regresjonstabell`) velges fra verktøylinja (fast plass ved «Vis grafikken», D344). «Velg denne modellen» legger modellen til som en rad i CAS, og en beskjed sier hvilken. Visningen blir stående; tilbakepilen lukker den.
- **Hjelpepillen** (`Hjelpepille`) står øverst og midt i grafikken. Den viser ikonet og navnet til aktivt verktøy, «**Verktøy:** hva du gjør nå» og «Avbryt Esc».
- **Utenforbeskjeden** (`Utenforbeskjed`) står øverst i grafikken når et nytt objekt fra CAS ikke er synlig, med «Vis alt».
- **«Alle verktøy»** åpner et vindu med søk (som også treffer vanlige skoleord som «vinkelrett», «speil», «glider», «likning», «toppunkt»), «Sist brukt» øverst og navngitte grupper, også regnegruppene. Ingen brukerstyrt festing (pin).
- **Matematisk tastatur** åpnes over grafikken, aldri over panelet. På smal skjerm står det under inntastingsfeltet.
- **Smal skjerm** (D405, `stacked` i `ui/src/state/viewport.ts`, klassen `stablet` på `.workspace`): grafikken øverst (45 %), så radene, og komponisten nederst (55 %). Siste rad står rett over feltet, også når tastaturet åpnes og når rader kommer til; har eleven rullet opp, blir lista stående. Med tastaturet åpent krymper grafikken, og i vinduer under 900 px høyde er den skjult til tastaturet lukkes eller et verktøy velges. Liggende vinduer fra 640 px bredde (telefon på tvers) står side om side.
- **Grafikken** har visningsknappene nederst til høyre (`ui/src/components/view/ViewCorner.tsx`): Innstillinger for grafikken, Akser og rutenett, Startvisning, Vis alt, «1:1», Zoom inn og Zoom ut. «Vis alt» (`graphics.fitAll`, ikonet `fitAll`) legger utsnittet rundt alle objektene med samme regel som figuren i besvarelsen (motoren regner det, `view_fit`), og velger ulik målestokk på aksene når innholdet ellers blir en smal stripe. 3D har den også (`space_fit`): kameraet flyttes til midten av alt som vises, med boksen stor nok til å romme det; rotasjonen beholdes. Første gang 3D åpnes, rammes objektene inn på samme måte, så lenge eleven ikke har flyttet kameraet selv (`orbitMoved` i `space/orbit.ts`). Innstillinger for grafikken åpner innstillingene på fanen Grafikk (3D-kortet har ikke knappen). `Vinduoppsett(x-min, x-maks, y-min, y-maks)` i CAS gir nøyaktig utsnitt når forholdet x:y ikke er låst; med låsen på (standard) er aksene like, så ett av områdene blir større, og en beskjed (`graphics.windowLocked`) sier hva utsnittet ble, med knappen «Innstillinger» til fanen Grafikk (`showWindow` i `state/prefs.ts`). «1:1» (`graphics.equalScale`, tekstknapp; grå når aksene allerede har lik målestokk) setter målestokken tilbake uten å flytte midten. Aksene strekkes hver for seg ved å dra i en akse (markøren blir `ew-resize` eller `ns-resize`) eller med Shift (x) eller Alt (y) og hjulet. Rull med musehjulet eller klyp på styreflaten zoomer rundt pekeren. I 3D gjør hjulet og klypet det samme: stedet under pekeren, i planet gjennom midten av boksen, står i ro (`zoomToward` i `space/camera.ts`); knappene og tastene zoomer om midten. Kortet står loddrett, men vannrett langs bunnen når vinduet er lavere enn 680 px, så det ikke dekker x-aksen og navnet på den i startvisningen.

## 3D

- **CAS-panel** (standard 440 px) og **3D-kort**, med samme **verktøylinje** over begge som i 2D. Loggen eier objektene her også, og romverktøyene gir rader.
- **Verktøylinja i 3D** har ikke Graf, Verditabell og Regresjon. Gruppene er Flytt, Algebra, Løs, Deriver, Integral, Punkt, Linje, Plan, Legeme og Mål (hurtigtast 1–5 for geometrigruppene). Menyen **«Kamera ▾»** (Standard visning, Ovenfra, Forfra, Fra siden) står i halen.
- **Aksenavnene** (`.space-axis`) kan velges med tastatur og endres.
- **Hjelpepillen** brukes også i 3D.
- Se «Grafer og figurer» for hvordan flater og legemer tegnes.

## Regneark

- **Regneark-panel** (standard 750 px) og **grafikk**. Panelet har ikke noe synlig hode (overskriften er bare for skjermleser); vinkelmerket (bare i grader) og knappen for å vise eller skjule grafikken står helt til høyre i verktøylinja (`.sheet-view`). Verktøylinja (`SheetTools`, D339) er én rad i Excel-stil med grupper (`.sheet-group`, skilt av en strek): «Fil ▾» (importer og eksporter CSV/XLSX); fet og venstre-, midt- og høyrejustering (trykk på valgt justering gir «Automatisk» igjen); prosent, færre og flere desimaler (`.0←`, `.00→`, ett steg fra det lagrede desimalformatet, eller fra det cellen viser når den er «Automatisk», så «Automatisk» gjelder til eleven trykker), tusenskille og «Automatisk antall desimaler» (`Auto`, som «Generelt» i Excel; grå når cellen alt er automatisk; agentens valg i rettingsrunden: egen knapp i tallgruppa, ikke en meny); kantlinjer (av/på) og «Bakgrunnsfarge ▾» med seks lyse farger og «Fjern fyll» (`.sheet-fill-menu`); «Vis formler» (`fx`); «Diagram ▾» og «Statistikk», som er tekstknapper (`.sheet-text`). Ikonknappene er `.ikonknapp.sheet-tool`, 32 px brede, ikke 44 px, så linja får plass på én rad ved 750 px; 32 px er over minstemålet i WCAG 2.5.8 (24 px) (høyden følger `mal-min`), med navnet som `aria-label` og verktøytips. Tegnene står i `data-glyph` og tegnes med CSS, så knappens navn er bare `aria-label`. Linja brytes aldri (brukerens valg, D339): den får plass i 750 px, og i et smalere panel legges gruppene i «⋯» (`.sheet-more-menu`, «Flere verktøy»), formateringen først og «Diagram ▾» og «Statistikk» sist (`FOLD_ORDER` og `fitTools` i `SheetPanel.tsx`). «Fil ▾» og grafikknappen blir alltid stående. Menyen i cellene og på overskriftene åpnes med høyreklikk, Shift+F10 og langt trykk (`ui/src/shared/longPress.ts`); et langt trykk inne i et merket område beholder markeringen. Navneboksen (`.sheet-address`) markerer alt ved første klikk. Er adressen ugyldig, står det eleven skrev med `aria-invalid`, og en feillinje (`.error`, `role="alert"`) under formellinjen sier det, til eleven retter det, trykker Esc eller velger en annen celle (forslag, #62). Tab-rekka (`sheetEditing.ts`) følger Excel: Enter går til kolonnen rekka startet i, på neste rad. Under 680 px vindushøyde (1280 × 800 med 125 % skalering gir 536) krymper verktøylinja, navneboksen og formellinjen (knapper `mal-min`, mindre luft), og radene i rutenettet, kolonneoverskriften og deloppgavemerket går fra 40 til 36 px (`arkrad` i `tokens.css`; forslag fra W41, ikke brukerens valg). Under 580 px er luften rundt verktøylinja og formellinjen 4 px (forslag fra W41).
- **Skille og deloppgaver:** brukeren har valgt et skille over en rad fra radmenyen. Skillet har ingen adresse og påvirker ingen cellereferanser. «Endre navn» på skillet gjelder både arket og CAS-loggene. To deloppgaver kan slås sammen hvis høyst én har tekstsvar.
- **Formler og format:** F4 veksler mellom de fire låsingene av en cellereferanse. «Flere desimaler» og «Færre desimaler» går ett trinn fra antallet cellen eller utvalget viser nå, mellom 0 og 15, og «Færre» er av ved 0.
- **XLSX** (agentens forslag): importen leser det første arket fra markert celle, med innhold og støttede formler; andre formler blir synlig tekst med varsel. Eksporten tar også med formatering og diagrammer. Brukeren har valgt redigerbare Excel-diagrammer, med bilde som reserve for histogram med negative eller ikke-heltallige grenser.
- **Diagramdata:** første kolonne gir etiketter, de øvrige gir tallserier. Histogram bruker intervaller og frekvens, med klassebredde på x-aksen og frekvenstetthet på y-aksen.
- **Knappene i hjørnet av grafikken** ligger i en rad når grafikkpanelet er minst 360 px bredt og ellers i en kolonne langs høyre kant, så de ikke klippes av panelet ved siden av (regneark, Besvarelse).
- **Diagram** (`ChartGallery`, `ChartFrame`, `SheetChart`; D339): «Diagram ▾» åpner galleriet (`.sheet-gallery`), fire kort per rad (`.sheet-gallery-card`) med forhåndsvisning av de markerte dataene i fast rekkefølge: stolpe, linje, sektor, gruppert stolpe, stablet stolpe, histogram. Motoren avgjør hvilke typer som passer (`fit` i `panels/sheet/charts.rs`); de som ikke passer, er grå med grunnen under navnet (`.sheet-gallery-why`, f.eks. «trenger to tallkolonner»). Har første kolonne bare tall, kan stolpe og sektor fortsatt velges, men kortet får en linje i samme stil: «Første kolonne blir navn på x-aksen.» og for sektor «… navn på sektorene.» (`ChartCard.note`; eierens valg O1, #55; sektorteksten er agentens forslag). Klikk setter inn diagrammet med aksenavn fra kolonneoverskriftene og markerer det. Diagrammet står 480 px bredt ved cellen sin. Ligger cellen i den synlige delen av arket, går diagrammet aldri ut over høyre kant av panelet, heller ikke når vinduet blir smalere eller arket rulles: mangler det plass, krymper hele tegningen ned mot 400 px, så det ikke dekker dataene til venstre, og holder ikke det, flyttes det mot venstre; er panelet smalere enn 400 px, blir diagrammet like bredt som panelet. Ligger cellen utenfor synet, står diagrammet ved den. Bare et drag (mer enn 3 px) flytter diagrammet til en ny celle; et klikk gjør det ikke. Under draget regnes bredden fra der pekeren foreslår, så diagrammet kan dras dit det får plass når det krymper (`ChartFrame.tsx`, #186; agentens valg 2026-12-26). Et markert diagram (`.sheet-chart.er-valgt`) får ny type når eleven velger et annet kort. Tittel og aksenavn skrives rett på diagrammet (`.sheet-chart-text`, stiplet når diagrammet er markert); enheten skrives i aksenavnet, f.eks. «Høyde (cm)». Teksten lagres når feltet forlates eller ved Enter, og Esc angrer. Menyen ⋯ (`.sheet-chart-menu`, også høyreklikk og langt trykk) har tallene på diagrammet (ingen, «Vis verdier»; for histogram frekvens eller frekvenstetthet), «Send til grafikk» (linjediagram, koblet til cellene; histogram som kopi, med frekvenstetthet eller relativ frekvenstetthet) og «Fjern diagram»; Delete fjerner et markert diagram. Tallene (`text.sheet-value` på hvit bunn `.sheet-value-bg`) står inni søylen eller like utenfor, stående i smale søyler, og ved siden av tynne segmenter; sektor har prosenten i forklaringen. Samme SVG brukes i arket og i besvarelsen. Den loddrette aksen har runde steg (1, 2 eller 5 ganger en tierpotens, fire til seks steg, med 0; `sheet/chartAxis.ts`), og venstremargen følger det bredeste aksetallet i skriftstørrelsen det vises med, så ingen tall klippes (#78, #93). Navnet på y-aksen, og feltet for det i arket, begynner rett til høyre for aksetallene (`axisNameX`), så det aldri står oppå et bredt aksetall (#109). Aksenavnene og målestokken sendingen setter, hører til figuren (`axesFrom`, E80, sporets valg etter PLs avgjørelse): skjules eller slettes den, eller vises den ikke i deloppgaven, blir aksene x og y med 1:1 og utsnittet tilpasses; Angre gir begge tilbake. En sirkel eller mangekant som kommer til, låser 1:1. Endrer eleven aksenavn eller målestokk selv, gjelder elevens valg.
- **Statistikk** åpnes som dialog (`SheetStatsDialog`): nøkkeltall, histogram og boksplott for én variabel, med «Data» for å velge kolonne når flere er merket. Verdiene står på hver sin rad, aldri med skråstrek mellom (for eksempel «Minste 2» og «Største 9», ikke «2 / 9»). Dialogen har ingen egen regresjon (D348): med to kolonner merket åpner den på y-kolonnen og har «Regresjon …», som sender tallparene til regresjonsvisningen i CAS-panelet som et øyeblikksbilde.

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
- **Hypotesetest** har samme oppsett. Panelet har testen, tallene og α, den alternative hypotesen som segment (*p* ≠ *p*₀, *p* < *p*₀, *p* > *p*₀; kjikvadrattestene har ikke valget), *p*-verdien og «Sett inn i besvarelsen». Testen regnes ut mens eleven skriver. Uten resultat sier grafikkfeltet hva eleven skal gjøre, og feil vises først når eleven har skrevet noe. Grafikkfeltet viser fordelingen under H₀ med stolpene eller arealet som gir *p*-verdien fargelagt og klamme over, og boksen med H₀, H₁, α, utvalget, teststatistikken, *p*-verdien og konklusjonen. z-, t- og kjikvadrattestene følger samme mønster.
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
- **Innstillinger** har navigasjon til venstre (Generelt, Regning, Grafikk, Python, Lesing og syn) og innhold til høyre. Navigasjonen er et eget tilfelle av faner (`role="tab"`) inne i en dialog. Nederst står «Bruk også i nye dokumenter», Avbryt og Bruk. Under Generelt står gruppen «Oppdatering» (en `Check`) bare i appbygg med automatisk oppdatering (KR16, [utrulling.md](../../utrulling.md)); når skolen har bestemt, er den låst (`aria-disabled`) og hjelpeteksten sier det.
- **Kommandohjelp** har søk og kategori øverst, treff og beslektede kommandoer til venstre, og skrivemåter og eksempler med «Sett inn» til høyre.
- **Om Setika** (`Om-dialog`) åpnes fra Arkiv-menyen: versjon, opphav, Apache-lisensen og tredjepartslisenser.
- **PDF-forhåndsvisning** er ikke en dialog, men en visning over arbeidet (se «Besvarelse og levering»).
