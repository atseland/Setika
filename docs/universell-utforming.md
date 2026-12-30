# Universell utforming

Mål: WCAG 2.1 nivå A og AA, som norsk lov krever for programvare i skolen. Dokumentet sier hva som
støttes, hvordan det brukes, hva som mangler, og hvordan det prøves for hånd.

**Status for etterprøving:** det automatiske settet (`ui/e2e/a11y-axe.test.mjs`, `ui/e2e/a11y.test.mjs` og,
for webappen, `ui/e2e/a11y-web.test.mjs`) kjører i hodeløs Chromium. Appen bruker WKWebView på macOS. Den
automatiske VoiceOver-testen (`pnpm -C ui a11y:voiceover`) ga 12 av 12 2026-12-19, og NVDA er prøvd mot
webappen samme dag (under), men sjekklisten nederst er ikke gjennomført av et menneske, og det må gjøres
før appen kan sies å virke med skjermleser (T5). Automatisk testing finner bare en del av WCAG-kravene og
er ingen samsvarserklæring.

## Bruddliste (KR7, sporet `uu` 2026-12-19)

Kartlagt med axe (`a11y-axe`, også i webmodus), tastatur- og visningstestene (`a11y`), den nye
`a11y-web.test.mjs` (eksamensprofilen og gjenopprettingen i webappen), en gjennomgang av koden og NVDA
i Windows-VM-en mot den utrullede webappen. Kriteriet står først. Agentens vurdering, ikke brukerens.

| # | Kriterium | Sted | Brudd | Status |
|---|---|---|---|---|
| B1 | 4.1.2 Navn, rolle, verdi | `CasRow.tsx`, rader som vises som tekst | Fokuserbart element med `aria-label`, men uten rolle (axe: «incomplete») | Rettet: `role="textbox"`. Test: `a11y` «gir hvert element med aria-label en rolle» |
| B2 | 4.1.2 / 1.3.1 | `ui/src/cas/mathlive.ts` (MathLive) | Navnet til CAS-feltet hadde SSML-merker (`<mark name="…"/>`), som NVDA fikk med | Rettet: Speech Rule Engine gir ren tekst (`markup: "none"`, `ui/src/cas/speech.ts`); lastes den ikke, gir `textToSpeechMarkup = "ssml_step"` det samme med MathLives regler. Test: samme som B1 og `a11y:voiceover` «leser navnet på CAS-feltet …» |
| B3 | 2.4.3 Fokusrekkefølge | `ExamBanner.tsx`, «Lukk» på eksamensvarselet | Fokus falt til starten av siden | Rettet: fokus til inntastingen, ellers til banneret. Test: `a11y` «flytter fokus fra «Lukk» (ikke til body) …». I testen tar inntastingen ikke fokus etter et syntetisk fokustap (MathLive tror feltet har det), så banneret får det; om det samme skjer etter et ekte vindusbytte, er ikke prøvd |
| B4 | 2.4.3 | `TabRecoveryDialog.tsx`, «Forkast …» og «Behold» (webappen) | Knappen byttes ut, og fokus falt til `body` (`autofocus` virker bare når dialogen åpnes) | Rettet: etter «Forkast …» får «Behold» fokus, ikke bekreftelsen, så et gjentatt Enter ikke forkaster (review F1); etter «Behold» får «Forkast …» fokus igjen, og «Ikke nå» når én av flere kopier forkastes. Tester: `a11y-web` «gjenopprettingen består axe, og gjentatt Enter forkaster ikke …» og «holder fokus i gjenopprettingen når én av to kopier forkastes» |
| B5 | Alle (dekning) | Eksamensprofilen i webappen: kandidatnummer, toppfeltet, «profilen virker ikke», gjenoppretting med profil | Var ikke prøvd med axe | Ingen brudd i lyst og mørkt tema, også i gjenopprettingen og bekreftelsen av forkasting, og ingen vannrett rulling ved 320 px (`a11y-web`). Andre tilstander i dialogene er ikke dekket |
| B6 | 4.1.3 Statusmeldinger | `role="status"` som monteres sammen med teksten: `ExamDialogs`, `TabRecoveryDialog`, `SettingsExport`, `CustomToolDialogs`, `AnimationExportDialog`, `AnswerSheet`, `Workspace`, `ProbabilityDistribution` | Rollen var der, men regionen ble satt inn med teksten, og da kunngjør ikke alle skjermlesere den | Rettet (review): regionen står fast og bare teksten kommer og går; `[role="status"]:empty` er visuelt skjult (`styles.css`). Gjelder alle unntatt `AnswerSheet` (lastemelding ved åpning) og CAS-raden (kunngjøres fra før). Test: `a11y-web` (statusområdet står før teksten). Ikke prøvd med skjermleser |
| B7 | ARIA-praksis (ikke et WCAG-brudd) | Fanene i arbeidsområdet | NVDA: hver fane er et eget tabstopp, «tab 1 of 6» | Rettet (E133): den valgte fanen er eneste tabstopp, piltastene, Home og End flytter mellom fanene (`Header.tsx`), som i `TaskTabs.tsx` |
| B8 | 1.4.10 Reflow | Regnearkets rutenett, grafikk og 3D | Todimensjonalt innhold, unntatt i kriteriet | Siden ruller ikke sidelengs ved 320 px i 2D, Sannsynlighet, Kalkulator, 3D, Regneark og Python, og i Innstillinger og eksamensprofilen (`a11y`, `a11y-web`). Besvarelsen er ikke målt |
| B9 | 1.4.3 / 1.4.11 | Egne objekt- og bakgrunnsfarger | Paletten holder 4.5:1 mot flaten og panelet i begge temaer (7:1 med høy kontrast), sjekket av `a11y.test.mjs`; fritt valgte farger kontrolleres ikke | Avklart (E134, brukerens valg D358 Q3): WCAG krever ikke kontrast på farger brukeren velger selv, så de får ingen advarsel |
| B10 | 1.4.12 Tekstavstand | Hele appen | Prøvd med verdiene i kriteriet i alle seks visninger | Ingen brudd (`a11y`, «kutter ikke tekst med økt tekstavstand»). Dialogene er ikke prøvd |
| B11 | 2.5.3 Etikett i navn | Formknappene i CAS (`=`, `≈`), aksenavnene i 2D | axe: «incomplete» | Ikke brudd: knappene viser symboler, og aksenavnets navn inneholder den synlige teksten |

| B12 | 3.3.1 / 3.3.2 | Kandidatnummer (`ExamProfile.tsx`, `ExamDialogs.tsx`) | Enter i et tomt felt gjør ingenting og sier ingenting (knappen er av); feilmeldingen fra motoren er ikke knyttet til feltet med `aria-describedby` (den har `role="alert"`) | Rettet: feilen er knyttet til feltet med `aria-describedby` og `aria-invalid` (`ExamProfile.tsx`). Tomt felt: knappen er av og feltet er merket «påkrevd» og leses slik (NVDA). Test: `a11y-web` |
| B13 | 3.1.2 Språk på deler | `math-field` (MathLive 0.111) | MathLive la formelen på engelsk i feltnavnet («x squared») og i sin egen `aria-live`-tekst når markøren flyttes, uten `lang`. MathLive har bare engelske taleregler | Rettet i koden 2026-12-20 (eierens ja til SRE): `ui/src/cas/speech.ts` laster Speech Rule Engine 4.1.6 (Apache-2.0) et sekund etter oppstarten når nettleseren er ledig, med reglene for nb, nn og en fra eget bygg (ingen CDN). Formelen leses på appens språk og følger et språkbytte uten omlasting; `<html lang>` er samme språk. MathLives faste ord i `aria-live` («start of», «deleted:») byttes med appens ord (`liveSpeech.ts`), og delen markøren går inn i eller ut av får navnet fra formelen («slutt på rotuttrykket», «ut av tallverdien»), fordi MathLive kaller de fleste «first» eller «parent» (#36), og kjente kommandonavn leses som ett ord («Løs av …», ikke «L ø s ganger …»). Tvetydighetsvern (`ui/src/cas/speechMathml.ts`, review 2026-12-20): opplesningen følger tolkningen i CAS, ikke MathLives visning. Funksjoner i dokumentet og kommandoer leses som kall («h av 2»); et annet navn foran `(` er ingen funksjon og gir en feil i CAS (G4, D357), så det står som MathLive gir det. `2\frac{1}{3}` leses «2 ganger en tredje», ikke som blandet tall. Rot, brøk og absoluttverdi har et hørbart slutt (ClearSpeak `Roots_RootEnd`, `Fraction_EndFrac`, `AbsoluteValue_AbsEnd`: «kvadratroten av x slutt rot pluss 1»), en sammensatt eksponent står i parentes på nb og nn, der potensen ikke har noe slutt, og en sammensatt indeks (`x_{n+1}`) står i parentes på alle språk; grensene i sum og integral avslutter SRE selv («fra … til … over»). Par som CAS regner ulikt, gir ulik tekst på nb, nn og en (`ui/unit/speech-mathml.test.ts`, mot ekte SRE). Til SRE er klar, er verdien tom og navnet Setikas («CAS-inntasting for rad 1»); formelen står i verdien, ikke i navnet (B15). Bakgrunnslastingen (KR13) øker med 1,2 MB (186 kB gzip: skriptet 90, `base` 23, `en` 42, ett språk 30); `nn` hentes bare på nynorsk. `e2e:ytelse` (3 runder) mot samme kode uten SRE: oppstart til første skjerm er ikke tregere, med samme 9 kall og 7,7 kB før første skjerm (uten utsettelsen hentet kommandonavnene 3 kall og 107 kB før første skjerm, median 93 mot 76 ms); ny CAS-rad median 29,9 mot 29,4 ms, p95 44 mot 31 ms (42 mot 32 i en tidligere måling). **[kjørt]** `e2e/a11y.test.mjs` «leser formelen i CAS-feltet på appens språk» (nb, nn, en, aria-live, kommandonavn, ingen forespørsel ut av domenet) i Chromium og i webmodus; `e2e-app/opplesning.test.mjs` i WKWebView (macOS) og WebKitGTK (hermes); VoiceOver sa «CAS-inntasting for rad 1: kvadratroten av x slutt rot pluss 1» (`a11y:voiceover` 14/14; før vernet uten «slutt rot»). Windows (WebView2, debug-bygget fra `python-selftest.yml` på grenen): `e2e-app/opplesning.test.mjs` og `smoke` 9/9 (`ui/e2e-app/windows/kjor.sh`), og NVDA 2026.3.2 i VM-en på bokmål (QEMU-tastetrykk og klikk, talen fra NVDAs logg, skriptene i `seb/windows-prove/`): etter `2+x` sa NVDA «pluss» og «2» ved to trykk på venstre pil (`aria-live`, ingen engelske ord) og «CAS-inntasting for rad 1: 2 pluss x» da feltet ble klikket. NVDA meldte språket som «Norwegian Bokmål», men VM-en har ingen norsk stemme. Med skjermleser er bare bokmål prøvd; nynorsk og engelsk er sjekket i feltets tekst i Chromium. VoiceOver-testen sjekker formelen i feltet (navnet fram til B15, nå verdien), ikke `aria-live`. NVDA er ikke prøvd i webappen etter rettingen, fordi den utrullede webappen ikke har den ennå. Kjente rester i [#36](https://github.com/atseland/Setika/issues/36) |
| B14 | 1.4.13 Innhold ved pekerfokus | Verktøytipsene (`ui/src/shared/tips.ts`) | Tipset forsvant når pekeren ble flyttet ned på det (`pointer-events: none`), og Escape lukket det bare når fokus var i samme flate | Rettet: `.tips::before` dekker mellomrommet, tipset blir stående når pekeren går over på det, og Escape lyttes på `document`. Test: `cas-tools` |
| B15 | 4.1.2 Navn, rolle, verdi | CAS-feltet (MathLive 0.111) og `<output>` i CAS-raden og kalkulatoren | NVDA i Edge (2026-12-26): feltet ble lest «blank» ved pil opp og NVDA+pil opp, og ved venstre og høyre pil i slutten av teksten (#116), fordi MathLive bare la formelen i navnet og lot verdien (teksten i tastemottakeren) stå tom; etter `2/` leste NVDA `\placeholder{} selected` og nettleserens XML-feilside (#117), fordi verdien var LaTeX og MathLive skriver en tom plass som `?` og mellomrom som `&nbsp;` i MathML; svaret ble lest to ganger (#118), fordi `<output>` er en live-region (`role=status`) i tillegg til kunngjøringen | Rettet (agentens valg 2026-12-26): formelen er verdien, slik SRE leser den, og navnet er Setikas alene («CAS-inntasting for rad 1»; `ui/src/cas/fieldValue.ts` skriver teksten etter hver endring og kaster MathLives «line»-navn). Et utvalg er merket i verdien; går det ut av en brøk eller rot, leses hele formelen umerket (MathLive gir da leddene uten brøken, `\frac{2}{3}` som `23`). En tom plass leses «tom plass» (`a11y.field.empty`), navnene MathLive skriver fra HTML (`&nbsp;`, `&ne;`) byttes, og fasaden i `speech.ts` er det ene stedet all tale fra feltet går gjennom: dokumentet som sjekkes, er det som leses, og er det ikke XML, blir teksten tom i stedet for feilsiden. Statusfeltet tømmes når feltet får nytt innhold eller det ikke er noe å si, så gammel tekst ikke står igjen (#156). `:=` fra skjermtastaturet (`\coloneqq`) og `\overline` gir ingen MathML i MathLive, og et `≠` alene gir ingen tekst; de leses gjennom `spokenLatex` og `fillLive` i `liveSpeech.ts` (#215). Uten utvalg står et nullbreddes mellomrom (U+200B) sist i verdien og markøren foran det, så NVDA leser et tegn som ikke uttales, ikke «blank». Skriver eleven før talereglene er lastet, skrives verdien når de blir klare (`refreshFieldValue`). `<output>` har `aria-live="off"`; kunngjøringen «Rad N: …» er eneste opplesning av svaret. **D381:** ved pil opp og ned leser feltet inntastingen, og kunngjøringen sier bare radnummeret og svaret («Rad 2: er lik 7»), ingenting når svaret gjentar inntastingen; der en rad leses uten at feltet får fokus (avrundingsbytte, #146), er inntastingen med. **D381:** en rad som får nytt svar uten Enter i feltet (svarform, en annen rad endres, angre, gjør om), leses av kunngjøringen som «Rad N: er lik …», etter raden Enter regnet ut; flere enn tre rader gir «4 rader fikk nytt svar» (`a11y.rowsChanged`, orkestratorens valg 2026-12-26). Fikk raden ny inntasting uten Enter i feltet («Sjekk i stedet», angre og gjør om av en redigering), leses inntastingen med, og slike rader leses ved navn også når de andre telles (agentens valg 2026-12-26, K1). En rad med et utkast eleven ikke har sendt, viser ikke svaret og leses ikke (K2). Feilen i raden står ikke i en live-region; kunngjøringen leser den (K3). Byttes avrundingen, svarformen eller vinkelenheten for dokumentet, leses bare raden som sist ble lest (#146); Angre og Gjør om som ikke endrer valgene, er ikke et bytte. Radnummeret er det raden har når kunngjøringen leses, også når rader er slettet eller satt inn imens; svaret til en slettet rad faller bort (#214). En glider som flyttes, gir én kunngjøring når den står stille (main endret live-`<output>` for hvert steg); mens noe dras med pekeren, lages ingen tekst før det slippes; raden glideren står i, leses ikke, for glideren sier verdien selv. Under en animasjon sies ingenting. Å åpne en fil er et nytt dokument og leser ingen rader. **[kjørt]** NVDA 2026.3.2 i Edge mot et upushet bygg (logger i sporet S40): pil opp og NVDA+pil opp leser formelen én gang og kunngjøringen svaret, venstre og høyre pil gir ikke «blank», `2/` gir «markert: tom plass», svarform-knappen og en endret rad leses med radnummeret. VoiceOver: `pnpm -C ui a11y:voiceover` «flytter mellom radene …» sjekker at inntastingen og svaret høres én gang hver. `e2e/a11y.test.mjs` («leser verdien i CAS-feltet …», «gir feltet verdien …», «leser svaret når piltastene …», «leser svar som endres uten Enter …», «leser raden som følger en glider …», «leser raden som skrives om uten Enter …», «leser ikke svaret til en rad med et utkast …», «leser feilen i en annen rad én gang») og `ui/unit/speech-mathml.test.ts` |

### Status per WCAG 2.1-kriterium (A og AA)

«Test» betyr en automatisk test i `ui/e2e/a11y*.test.mjs` eller `a11y:voiceover`; «kode» betyr lest i
koden; «–» betyr ikke relevant for Setika. Agentens vurdering 2026-12-19.

| Kriterium | Status |
|---|---|
| 1.1.1 Ikke-tekstlig innhold | Oppfylt med merknad: formler, grafikk og objekter har tekst (test); utskriftsbildet har kort tekst |
| 1.2.1–1.2.5 Tidsbasert media | – (ingen lyd eller video) |
| 1.3.1 Informasjon og relasjoner | Oppfylt (axe, test av rader og formler) |
| 1.3.2 Meningsfylt rekkefølge | Oppfylt (axe, tastaturtesten) |
| 1.3.3 Sensoriske egenskaper | Oppfylt (kode: instruksjonene viser til navn, ikke farge eller plass) |
| 1.3.4 Visningsretning | Oppfylt (kode: ingen låsing) |
| 1.3.5 Identifiser formål med inndata | – (ingen felt om brukeren selv; kandidatnummeret har `autocomplete="off"`) |
| 1.4.1 Bruk av farge | Oppfylt (mønstre og merker, test) |
| 1.4.2 Styring av lyd | – |
| 1.4.3 Kontrast (minimum) | Oppfylt for appens farger (axe, test av fargevariablene); fritt valgte farger: B9 |
| 1.4.4 Endring av tekststørrelse | Oppfylt (test ved 640 × 400 og tekst til 28 px) |
| 1.4.5 Bilder av tekst | Oppfylt (kode) |
| 1.4.10 Dynamisk tilpasning | Oppfylt med unntak for todimensjonalt innhold (B8) |
| 1.4.11 Kontrast for ikke-tekstlig innhold | Oppfylt for fokusring og objektfarger (test); fritt valgte farger: B9 |
| 1.4.12 Tekstavstand | Oppfylt i visningene (B10); dialogene ikke prøvd |
| 1.4.13 Innhold ved pekerfokus | Oppfylt etter B14 (test: `cas-tools`) |
| 2.1.1 Tastatur | Oppfylt (tastaturtestene, objektlisten, Ctrl+D/R i regnearket) |
| 2.1.2 Ingen tastaturfelle | Oppfylt (test i fire visninger og dialogene) |
| 2.1.4 Hurtigtaster med tegn | Oppfylt (kode: N, +, − virker bare når grafikkfeltet har fokus) |
| 2.2.1 Justerbar hastighet | Oppfylt (meldinger forsvinner ikke mens de har fokus; eksamenstid settes av vakten, ikke appen) |
| 2.2.2 Pause, stopp, skjul | Oppfylt (ingenting beveger seg av seg selv, test) |
| 2.3.1 Tre glimt | Oppfylt (kode) |
| 2.4.1 Hoppe over blokker | Oppfylt (hopplenken, test; NVDA) |
| 2.4.2 Sidetitler | Oppfylt (kode: `<title>` følger dokumentet) |
| 2.4.3 Fokusrekkefølge | Oppfylt etter B3 og B4 (test) |
| 2.4.4 Formål med lenker | Oppfylt (axe) |
| 2.4.5 Flere måter | – (én side) |
| 2.4.6 Overskrifter og ledetekster | Oppfylt (axe, strukturreglene) |
| 2.4.7 Synlig fokus | Oppfylt (test) |
| 2.5.1–2.5.4 Pekerbevegelser, avbryt, etikett i navn, bevegelse | Oppfylt (kode: dra har knapper og tastatur som alternativ; B11) |
| 3.1.1 Språk på siden | Oppfylt (kode: `lang` følger språkvalget, `App.tsx`) |
| 3.1.2 Språk på deler | Oppfylt (B13 rettet 2026-12-20; prøvd med VoiceOver og NVDA, i Chromium, WKWebView, WebKitGTK og WebView2). Rester som ikke gjelder språket, i [#36](https://github.com/atseland/Setika/issues/36) |
| 3.2.1–3.2.4 Forutsigbarhet | Oppfylt (kode) |
| 3.3.1–3.3.4 Inndatahjelp | Oppfylt (B12 rettet) |
| 4.1.1 Parsing | Oppfylt (axe: like id-er) |
| 4.1.2 Navn, rolle, verdi | Oppfylt etter B1 og B2 (axe, test) |
| 4.1.3 Statusmeldinger | Oppfylt etter B6 (test); ikke prøvd med skjermleser |

axe sitt «incomplete» for `color-contrast` gjelder elementer over lerret og overlappende flater; testen
måler kontrasten på fargevariablene selv («har nok kontrast …» i `a11y`).

## Hva som støttes

### Tastatur
- Hopplenken «Hopp til inntastingen» er første stopp med Tab.
- Synlig fokusring overalt; egen lys ring i den mørke topplinjen.
- Dialoger holder fokus inne, lukkes med Escape (unntatt gjenoppretting, som må besvares) og gir
  fokus tilbake dit det var.
- **Objektliste** i Grafikk og 3D: velg og flytt objekter, juster glidere og bruk
  verktøy uten pekeren, også ved å skrive koordinater.

### Skjermleser
- Hvert objekt beskrives i vanlig språk på bokmål, nynorsk og engelsk, f.eks. «Funksjonen f av x er
  lik x i andre minus 3; nullpunkter ved x lik minus 1,73 og 1,73; bunnpunkt i (0, minus 3)».
- Kjeglesnitt beskrives med undertype, plassering og likning, f.eks. «Ellipsen c med sentrum (0, 0)
  og halvakser 3 og 2; likning …».
- Grafikkfeltet har en oppsummering: utsnittet, antall objekter og navnene.
- Formler (KaTeX) har en etikett lest fra uttrykkstreet («brøk: teller …, nevner …»,
  «kvadratroten av …»). MathML følger fortsatt med. To uttrykk CAS regner ulikt, skal høres ulikt
  også uten pausene (kommaene), som i inntastingsfeltet (B13, #115): en rot, eksponent eller
  absoluttverdi med sammensatt innhold sier slutt («slutt rot», «slutt eksponent», «slutt
  absoluttverdi») også sist i raden; brøk, liste og matrise sier slutt når noe følger; et
  sammensatt argument i et annet kall står i parentes («sinus av parentes x pluss 1 parentes
  slutt», «Løs av parentes … parentes slutt»), også et kall med flere argumenter inne i et
  kall; et kall som opphøyes, og `n over k` inntil noe annet, står i parentes. Parene står i
  `slutten_hores_ogsa_sist_i_raden` i `a11y/speech.rs`.
- Resultater leses opp rolig: nye objekter, CAS-rader, kalkulatorsvar, verktøy og flytting.
- Skjermleseren sier «omtrent lik» (nn «om lag lik», en «approximately») der `≈` vises, også når
  `≈` står i svaret (`a ≈ 1.235`), og «er lik» der `=` vises (D374).
  Meldinger samles i 0,4 sekunder. Feil meldes som varsler.
- Hver glider (CAS-raden, objektlisten, sannsynlighet, egenskaper) har `aria-valuetext` med tallet
  slik eleven ser det, uten dokumentets avrunding og uten avrunding til gliderens steg (#128). Chromium lagrer `valuenow` som 32-bits flyttall, så treet har
  `1.100000023841858` for 1.1 (#157); teksten er det plattformene og skjermleserne får i stedet.
- Landemerker (topptekst, navigasjon, hovedinnhold, navngitte paneler), overskrifter og
  rutenettroller i regnearket.

Beskrivelsene lages i `crates/setika-api/src/a11y.rs` og `a11y/speech.rs` (kommandoene `a11y_*`).

### Syn
- Standardpaletten for objekter er valgt for fargeblinde (simulert protanopi, deuteranopi og
  tritanopi) og har minst 4,5 : 1 mot flatene i begge temaer. Egne farger fra egenskapsdialogen
  kontrolleres ikke.
- **Innstillinger → Generelt → Skill objekter med mønster og form**: kurver og linjer får strek etter
  fargen, punktene får hvert sitt merke etter tur (punkter har ingen palettfarge), i 2D og 3D.
  Merket står i venstre kant av CAS-raden (D404). Mønsteret erstatter motorens egen strek på kurver; en strek
  valgt i egenskapene på andre objekter står. Eier: `patternOf` i `ui/src/shared/a11y.ts`.
- Utvalgte stolper og areal i sannsynlighetsvisningen har skravur (og stolpene kontur).
- «Mer kontrast» i systemet gir et høykontrasttema.
- Tekststørrelse opp til 28 px (200 %). I smale vinduer legges grafikken over panelet
  (D405), og blir det for lavt til begge, kan siden rulles, ned til 320 piksler bredde. Rekkefølgen for
  tastatur og skjermleser er den samme som i brede vinduer: CAS før grafikken.
- Trykkflater er minst 24 × 24 piksler.

### Bevegelse
«Reduser bevegelse» i systemet slår av overganger. Ingenting animeres av seg selv. Starter brukeren
en glider eller rotasjon i 3D, går den i hopp, ett i sekundet. Zoom skjer alltid uten glidning.

## Hurtigtaster

| Hvor | Tast | Gjør |
|---|---|---|
| Overalt | Tab / Skift+Tab | Neste / forrige |
| Overalt | Escape | Lukk, avbryt verktøy, gå til «Flytt» |
| Overalt | ⌘/Ctrl + S, O, N, P, komma | Lagre, åpne, ny, skriv ut, innstillinger |
| Overalt | ⌘/Ctrl + Z, Skift+⌘/Ctrl+Z, ⌘/Ctrl+Y | Angre, gjør om |
| Overalt | F1 | Kommandohjelp |
| Dialogene for egne verktøy | Tab, Mellomrom, piltaster (ikonvalg) | Velg utdata, inndata og ikon; ↑/↓-knappene endrer rekkefølgen |
| Verktøylinjer, faner | Piltaster, Home, End | Flytt mellom knappene |
| Panelskille | Piltast venstre/høyre | Endre bredden |
| CAS-rad | Enter / Ctrl/⌘+Enter / Alt+Enter | Regn ut / gi desimaltall / regn ut og behold inntastingen |
| CAS-rad | Pil opp/ned | Bytt rad |
| CAS-rad | Skift+Enter, bare når raden spør med «Lag glidere» | Lag glidere (det samme som knappen); ellers vanlig Enter |
| CAS-rad med objekt, uten ulagret endring | F2 / ⌘/Ctrl + D | Gi nytt navn / dupliser |
| CAS-rad med objekt | ⌘/Ctrl + Skift + Mellomrom | Merk eller avmerk (merk flere) |
| Grafikkfeltet | Piltaster | Flytt utsnittet |
| Grafikkfeltet | + / − / Home | Zoom inn / ut / hjem |
| Grafikkfeltet | N | Velg neste punkt, gliderfelt eller flyttbare tekst |
| Grafikkfeltet | Skift + piltast | Flytt valgt punkt, gliderfelt eller tekst litt |
| Grafikkfeltet | Enter | Åpne objektlisten, eller gi verktøyet det valgte punktet |
| Grafikkfeltet | Shift+F10 | Egenskaper for det valgte |
| Objektliste | Tab eller piltaster | Neste objekt |
| Objektliste | Enter / Mellomrom | Velg objektet, eller gi det til verktøyet |
| Objektliste, valgt objekt | Piltaster / Skift + piltaster | Flytt ett rutesteg / en tidel |
| Objektliste, valgt punkt i 3D | Page Up / Page Down | Opp / ned |
| Objektliste, glider | Piltaster, Page Up/Down, Home, End | Ett steg, ti steg, minst, størst |
| Objektliste | Shift+F10 | Egenskaper |
| Objektliste | Escape | Slipp objektet; deretter lukk listen |
| 3D-feltet | Piltaster | Roter |
| 3D-feltet | N, Skift+piltaster, Page Up/Down | Velg punkt, flytt det, flytt i høyden |
| CAS | Enter / ⌘/Ctrl+Enter / Alt+Enter | Regn ut / desimaltall / behold |
| CAS | Pil opp/ned | Mellom radene |
| Konstruksjonsforklaring (tabellen) | Pil opp/ned, Home, End | Forrige / neste steg, start, slutt |
| Kalkulator | Pil opp/ned | Tidligere regnestykker |
| Aksenavn i 2D-grafikken | Tab, Enter, Escape | Boksen nås med Tab; Enter redigerer og lagrer, Escape avbryter |
| Regneark | Piltaster, Home, End, Page Up/Down (Skift merker) | Flytt i rutenettet |
| Regneark | F2 / Enter / Tab | Rediger / ned / til høyre |
| Regneark | Alt + piltast venstre/høyre | Kolonnebredde |
| Regneark | ⌘/Ctrl+D | Fyll nedover |
| Regneark | ⌘/Ctrl+R | Fyll mot høyre fra venstre kolonne i merkingen |
| Regneark | Shift+F10 | Meny |
| Sannsynlighetsgraf | Piltaster (Skift: nedre grense) | Flytt grensene |

## Bildeeksport

SVG har en beskrivelse i `desc`, PNG i `iTXt` (Description) og GIF i en kommentar.
Animasjoner oppgir objekt og intervall. PNG-serier oppgir også bildenummer.
Visningsprogrammet avgjør om teksten leses opp. Feilmeldinger for animasjoner og egne
verktøy finnes i språkfilene for bokmål, nynorsk og engelsk.

## Kjente mangler

- VoiceOver i WKWebView er prøvd automatisk, ikke av et menneske (se under). NVDA er prøvd automatisk
  mot webappen i Edge (2026-12-19, se «NVDA»); JAWS og NVDA mot Windows-appen er ikke prøvd.
- Mønstervalget gjelder ikke 3D eller
  eksporterte bilder.
- Utskriftsvisningens bilde har bare
  en kort alternativ tekst, men objektene står som tekst under.
- Egne objektfarger og bakgrunnsfarger brukeren velger fritt, kontrolleres ikke for kontrast (brukerens valg D358 Q3); fargene i paletten gjør det.
- Rutenettlinjer er med vilje svake (bortsett fra med «mer kontrast»); akser og tall holder kravene.
- Navnet på en CAS-rad er den skrevne formen; den opplest formen ligger som beskrivelse på raden og
  som etikett på formelen. Hva VoiceOver faktisk leser først, må sjekkes.
- Regnearkets celler leses uten kolonnenavn i overskriften for raden; cellens adresse står i
  redigeringsfeltets navn.
- Opplest matematikk dekker vanlige uttrykk; sjeldne kommandoer leses som «navn av argumenter».
- Feilmeldinger fra motoren uten egen kode finnes bare på bokmål.

## Automatisk testing

```
pnpm -C ui e2e                      # hele settet
pnpm -C ui e2e:files e2e/a11y-axe.test.mjs e2e/a11y.test.mjs   # bare universell utforming
pnpm -C ui e2e:web e2e/a11y-web.test.mjs e2e/a11y-axe.test.mjs    # webappen og eksamensprofilen
A11Y_RECORD=funn.json pnpm -C ui e2e:files e2e/a11y-axe.test.mjs e2e/a11y.test.mjs   # skriv ned funn uten å feile
```

`a11y-axe` kjører axe på alle visninger og dialoger i begge temaer; `a11y` har tastatur, skjermleser
og visning. Med `A11Y_RECORD=funn.json` skriver hver fil sin egen: `funn.a11y-axe.json` og
`funn.a11y.json` (agentens valg ved delingen 2026-12-08, så filene ikke skriver over hverandre).

Testen kjører axe-core (`wcag2a`, `wcag2aa`, `wcag21a`, `wcag21aa`, pluss regler for landemerker og
overskrifter) på alle delapper, regnearket, verditabellen, menyene og dialogene i lyst og mørkt
tema, og krever null brudd. I tillegg prøves tastaturbruk, fargekontrast, trykkflater, forstørring,
mønstre og redusert bevegelse. axe kan ikke måle kontrast på lerretene; det gjør testen selv på
fargevariablene.

## Sjekkliste for VoiceOver (macOS, manuelt)

Start appen (`cargo tauri dev` eller den bygde appen) og VoiceOver med ⌘+F5. VO = Ctrl+Option.

Punktene krysset av under er kjørt automatisk, ikke av et menneske; et menneske må fortsatt gå gjennom
hele lista (T5). `pnpm -C ui a11y:voiceover` (se [TESTING.md](TESTING.md) «Skjermleser») ga 12 av 12
2026-12-19 mot den ekte appen (WKWebView) og dekker også CAS-feltets navn uten SSML-merker, svar, brøk,
omtrentlig svar, piltaster mellom rader, hint, glidere, deloppgave og fullføring. 2026-12-20: 14 av 14, også formelen i feltnavnet på bokmål (B13). 2026-12-23: 15 av 16, også svaret på en ny funksjon, teller og nevner, og ingen LaTeX. 2026-12-25: 18 av 19, også at radsvaret for `h(x) = sqrt(x + 1)` sier «… kvadratroten av x pluss 1, slutt rot» (#115); den som feilet, var deloppgave-testen (#170, kjent ustabil). 2026-12-26, med én vedvarende leser i stedet for et nytt `osascript` per lesing (#170): fire av fem kjøringer 19 av 19; den femte feilet i «leser en brøk» da et annet vindu kom fram («system has new window»). Etter det teller ikke testen VoiceOvers systemmeldinger, og tar et annet vindu VoiceOver (systemmeldingen, eller appen er ikke fremst), gjøres handlingen om fra samme rad med appen fremst, høyst to ganger: seks kjøringer på rad 19 av 19, uten at omgjøringen trengtes. NVDA-prøven står under.

- [ ] Første Tab leser «Hopp til inntastingen», og Enter flytter til inntastingsfeltet. (Delvis: NVDA i
      Edge 2026-12-19 leste lenken og Enter ga fokus i feltet, men siden starter med fokus i feltet, så
      lenken ble nådd med Skift+Tab. Ikke VoiceOver: WebDriver gir ikke ekte Tab.)
- [ ] VO+U (rotoren) viser landemerker for navigasjon, hovedinnhold og panelene, og overskriftene.
- [ ] Skriv `f(x) = x^2 - 3`: raden leses én gang («Rad 1: f av x er lik …»). (`a11y:voiceover` sjekker at svaret
      leses, ikke at det leses bare én gang; det må et menneske høre.)
- [ ] Flytt VO-markøren til raden: formelen leses forståelig, ikke tegn for tegn og ikke to ganger.
- [ ] Skriv `g(x) = (x+1)/(x-2)` og `h(x) = sqrt(x+1)`: teller, nevner og rot er til å skille.
- [x] Skriv noe feil: feilmeldingen leses. (`a11y:voiceover`, 2026-12-19)
- [ ] Tab til koordinatsystemet: navn, hjelp og oppsummering leses.
- [ ] Enter: objektlisten åpnes og første objekt leses. Pilene går mellom objektene.
- [ ] Skriv `A = (1, 2)`, velg A i listen og flytt med pilene: ny posisjon leses, uten opphopning.
      (Pilene må nå appen; slå eventuelt av Hurtignavigering i VoiceOver.)
- [ ] Skriv `a = 2`: glideren i listen leses som glider og justeres med pilene.
- [ ] Planverktøy: velg «Linjestykke», velg to punkter i listen; fremdrift og «Laget: …» leses.
- [ ] 3D: skriv `P = (1, 2, 3)`, flytt det fra listen med piler og Page Up.
- [x] CAS: regn ut `x^2 = 4` med «Løs»: svaret leses. (`a11y:voiceover`, 2026-12-19)
- [ ] Kalkulator: regn ut `sqrt(8)`: svaret leses.
- [ ] Regneark: celleadresse og innhold leses når du går i rutenettet.
- [ ] Sannsynlighet: endre grensen: sannsynligheten leses.
- [ ] Åpne Innstillinger og Egenskaper: tittelen leses, VoiceOver holder seg i dialogen, Escape gir
      fokus tilbake. (Delvis: Innstillinger med `a11y:voiceover` 2026-12-19: dialogen åpnes med fokus i seg, tittelen leses, og Escape gir fokus til menyknappen eller inntastingen;
      Egenskaper og at VoiceOver holder seg i dialogen er ikke kjørt.)
- [ ] Bytt til nynorsk og engelsk og gjenta noen av punktene med passende VoiceOver-stemme.
- [ ] Slå på «Mer kontrast» og «Reduser bevegelse» i Systeminnstillinger → Tilgjengelighet og se at
      appen følger etter.
- [ ] Sett tekststørrelsen til 28 px og se at ingenting blir utilgjengelig.

## NVDA (Windows, automatisk prøve)

2026-12-19, sporet `uu`: NVDA 2026.3.2 (flyttbar kopi, `-m -l 12`) i Windows-VM-en på hermes, Edge mot
`https://cas.lektorseland.no/app/` og `?profil=matematikk` (den utrullede `main`, før rettingene i
bruddlista). Tastetrykkene var ekte (QEMU), og talen ble lest fra NVDAs logg. VM-en har ingen lyd, og
NVDA hadde bare engelsk stemme, så uttalen er ikke prøvd.

- [x] Siden starter med fokus i CAS-feltet; landemerkene «main», «CAS» og skjemaet leses.
- [x] Hopplenken er første stopp i tabrekkefølgen, og Enter gir fokus i feltet.
- [x] `1+1` og Enter: «Rad 1: 2» leses.
- [x] Kandidatnummerdialogen: tittel, forklaring og feltet («required») leses; etter nummeret leses
      toppfeltet «Eksamensprofil: Matematikk, Kandidatnr. 1001», og fokus går til CAS-feltet.
- Funn: SSML-merker i feltnavnet (B2, rettet), fanene som egne tabstopp (B7, rettet med E133).
- 2026-12-26 (S40, upushet bygg servert fra hermes): «blank» i CAS-feltet, LaTeX og XML-feilside etter
  `2/`, og svaret lest to ganger (B15, #116–#118, rettet). Andre runde samme dag: «blank» ved venstre
  og høyre pil, piltastene mellom radene (V5), svarform og rader som får nytt svar (V6), rettet.
- [ ] Grafikk, objektlisten, regneark, sannsynlighet, Python og dialogene med NVDA.
- [ ] NVDA mot Windows-appen (WebView2): krever et Windows-bygg fra en pushet gren.
