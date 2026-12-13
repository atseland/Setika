# L1 UI/UX for lærere: Claude (Opus 5.5), runde 1

Reviewer: L1-claude. Bare lesing. Grunnlaget er 27 skjermbilder fra den ekte appen (8 i `lys-1366`, 19 i `lys-1366-ekstra`; macOS WKWebView, lyst tema), PDF-en `eksport-test.pdf` gjort om til bilde, og koden i `ui/src` og `src-tauri`.

**Om målene.** Skjermbildene er tatt med innerflate 1366 × 768 (`ui/e2e-app/ui-review.mjs:49-50, 82-86`: beskjæres til `innerWidth × innerHeight`). En lærer-PC med 1366 × 768 på Windows har mindre plass. Når vinduet er maksimert, tar oppgavelinja (ca. 40–48 px) og tittellinja (ca. 31 px) omtrent 80 logiske px. De skaleres med Windows-skaleringen. Arbeidsflaten i CSS-px blir da omtrent:

| Skjerm og skalering | Innerflate (CSS-px) |
|---|---|
| 1366 × 768, 100 % | ca. 1366 × 690 |
| 1366 × 768, 125 % | ca. 1093 × 535 |
| 1366 × 768, 150 % | ca. 911 × 435 |
| 1920 × 1080, 150 % (vanlig standard på 14–15″) | ca. 1280 × 640 |

Høydene under er målt på skjermbildene og regnet om til disse flatene. Ingen av dem er kjørt på Windows.

---

### L1-C-01: Startvinduet (1200 × 780) er høyere enn skjermen på vanlige lærer-PC-er
- Alvor: viktig (blokker hvis Windows lar komponisten havne under oppgavelinja og læreren ikke maksimerer)
- Hvor: hele appen, Windows, første oppstart og hver oppstart etter den
- Gjenskaping: Start appen på en PC med 1366 × 768 og 100 %, eller 1920 × 1080 og 150 %.
- Observert: Vinduet lages med 1200 × 780 logiske px (`tauri.conf.json:14`). `create_main_window` (`src-tauri/src/lib.rs:475-503`) setter verken `center`, `maximized` eller en størrelse som passer skjermen. Appen har heller ingen plugin som husker vindusstørrelsen: bare `dialog` og `opener` er lagt til (`lib.rs:512-516`). 780 px pluss tittellinja er høyere enn arbeidsområdet på begge skjermene, som er ca. 728 px og ca. 688 px. Nederst i vinduet står CAS-komponisten («Rad n», inntastingsfeltet og ↑) og Kalkulatorens felt.
- Forventet: Første vindu skal få plass på skjermen, og inntastingsfeltet skal synes uten at læreren må maksimere.
- Bevis: [kode] `src-tauri/tauri.conf.json:14`, `src-tauri/src/lib.rs:475-503`. [kjørt] skjermbilde `ui/e2e-app/skjermbilder/windows/3d.png` (11.12): innerflate 1200 × 780 i Windows-VM-en, som har skjerm 1280 × 800 (`docs/windows-test.md:28`). Bildet viser at Windows-appen får standardstørrelsen, men kjøringen kan ha satt størrelsen selv, og bildet er beskåret til innerflaten. Det viser derfor ikke om bunnen havnet utenfor skjermen. B5 i `docs/gjenstar.md` sier bare at skalering ikke er prøvd. Dette er en konkret feil som kan rettes uten fysisk PC, derfor står den her.
- Forslag: Les `current_monitor()?.work_area()` i `create_main_window`. Maksimer hvis 1200 × 780 ikke får plass, ellers sentrer. Vurder `tauri-plugin-window-state` så vinduet husker størrelsen.
- Sikkerhet: middels (koden er sikker; hvordan Windows plasserer et for høyt vindu, er ikke kjørt)

### L1-C-02: Kalkulatorens historikk forsvinner ved vanlige Windows-høyder
- Alvor: viktig
- Hvor: Kalkulator, alle språk
- Gjenskaping: Åpne Kalkulator, regn ut 3–4 stykker, og gjør vinduet ca. 690 px høyt (eller 535 px ved 125 %).
- Observert: På `15-kalkulator.png` (768 px) tar valglinja 82 px, tastaturet 218 px og komponisten 127 px. Det er 427 px faste deler, og 220 px er igjen til historikken. Det øverste svaret («≈ 0.5833333333») er allerede kuttet under valglinja, uten noe som viser at listen kan rulles.
  - Ved 1366 × 690 (100 %) er det ca. 140 px igjen, nok til ett svar.
  - Ved 1280 × 640 (1920 × 1080 og 150 %) er det ca. 90 px, mindre enn ett svar.
  - Ved 1093 × 535 (125 %) blir historikken null eller negativ.
  - Tastene er faste 56 px (`components.css:380`, som overstyrer 76 px på linje 362; tokenet er `--kalkulatortast: 56px`).
  - Ingen regel gjør kalkulatoren lavere i et lavt vindu. Den eneste media-regelen i `calculator.css` (`max-width: 1100px`, linje 175) legger talltastene under funksjonstastene når Talltaster er på. Da blir tastaturet høyere, nettopp ved 125 %. På bildet er Talltaster av, så tallene over gjelder uten talltaster.
  - Regelen `max-height: 760px` i `layout-ux.css:3-22` krymper bare matte-tastaturet (`.key`), ikke `.kalk-tast`.
- Forventet: Minst 2–3 svar skal synes, og feltet skal alltid synes helt.
- Bevis: [kjørt] skjermbilde `lys-1366/15-kalkulator.png` (målt). [kode] `ui/src/design/components.css:362, 380`, `ui/src/styles/calculator.css:110-180`, `ui/src/styles/layout-ux.css:3-22`.
- Forslag: Legg til `@media (max-height: 720px)` for Kalkulator med lavere taster (ca. 40 px), mindre luft i `.kalk-topp` og `.kalk-tastatur` og høyde på feltet ned til 44 px. Under ca. 600 px: skjul funksjonstastene bak en bryter, slik Talltaster allerede gjør.
- Sikkerhet: høy for 768-bildet, middels for tallene ved skalering (regnet, ikke kjørt)

### L1-C-03: CAS-loggen får 0–2 rader ved 125 %, og ved 150 % ruller hele siden
- Alvor: viktig
- Hvor: 2D og 3D (CAS-panelet), Windows-skalering
- Gjenskaping: Vindu på ca. 1093 × 535 (1366 × 768, 125 %). Skriv `Løs(x^2 =` og trykk Enter.
- Observert: Over arbeidsflaten tar toppfeltet, oppgaveraden og verktøylinja til sammen 175 px (målt på `02-cas.png`). Komponisten tar 110 px.
  - Ved 535 px er det ca. 237 px igjen til loggen, altså 2–3 rader.
  - Feilkortet med neste-steg-knappene (`30-cas-feil.png`) tar ca. 195 px. Da er det ca. 40 px igjen, ingen hele rader. Læreren ser ikke raden som feilen gjelder.
  - Ved 150 % (ca. 911 × 435) slår `max-height: 480px` inn (`a11y.css:169-190`, `layout-ux.css:50`). Hele siden ruller da, også toppfeltet og verktøylinja. Det er reserven for 200 % forstørring, men blir standardoppsettet på disse PC-ene.
  - Verktøylinja går over i kompakt form etter bredden (`ToolColumn.tsx:116-121`, 1040/1020 px) og er ikke laget for lav høyde.
- Forventet: Minst 4–5 rader skal synes ved 535 px. Feilmeldingen skal ikke dytte all historikk ut.
- Bevis: [kjørt] skjermbilde `lys-1366/02-cas.png`, `lys-1366-ekstra/30-cas-feil.png` (målt). [kode] `ui/src/styles/a11y.css:169`, `ui/src/styles/layout-ux.css:3, 50`, `ui/src/components/ToolColumn.tsx:116-121`.
- Forslag:
  - Legg til `@media (max-height: 620px)` med lavere høyder: toppfelt, oppgaverad og verktøylinje (for eksempel 48, 36 og 48 px) og mindre luft i komponisten.
  - Gi feilkortet `max-height` med egen rulling.
  - Senk grensen for full siderulling fra 480 til ca. 400 px.
- Sikkerhet: middels (regnet ut fra mål og CSS, ikke kjørt på disse flatene)

### L1-C-04: Oppgavetekst går bare som en rad i anførselstegn, og `a) Løs likningen` gir en villedende feil (krever produktvalg)
- Alvor: viktig (blokker hvis «lage et dokument med oppgaver» i README-en betyr at læreren skriver oppgaveteksten selv; jeg leser det som å lage oppgaver og deloppgaver og regne i dem)
- Hvor: CAS (2D og 3D), Besvarelse, PDF, bokmål
- Gjenskaping: Kjør radene `"Løs likningen"`, `Tekst("Løs likningen")` og `a) Løs likningen` gjennom motoren.
- Observert:
  - `"Løs likningen"` (tekst i anførselstegn) blir en rad der svaret gjentar teksten (`result: = Løs likningen`). Læreren kan altså skrive oppgavetekst, men den står to ganger, og i appen står det ingen steder at det går.
  - `Tekst("Løs likningen")` lager et tekstobjekt i grafikken (`figure: true`), ikke tekst i loggen.
  - `a) Løs likningen` er det en lærer skriver naturlig. Det gir parsefeilen «»)» har ingen tilhørende start.». Det er sant for motoren, men forklarer ikke at et deloppgavemerke må stå alene på raden (`docs/besvarelse.md`, K2).
  - Utenom rader har oppgaven bare et navn (fanen), deloppgavemerker og et svarfelt per deloppgave. Toppteksten i PDF-en har bare eksamensfelt (Kandidatnummer, Fag, Dato). Det er brukerens valg 2026-12-10 (K11): besvarelsen er laget for eleven på eksamen.
- Forventet: Enten en tydelig måte å skrive oppgavetekst på, eller at `a) tekst` godtas eller forklares («Skriv a) alene på raden, og teksten på neste rad i anførselstegn»).
- Bevis: [kjørt] `cargo run -q -p skolecas-api --example gap_runner < /tmp/skolecas-beta-r1/L1-claude/tekst.jsonl`. [kjørt] skjermbilde `lys-1366-ekstra/23-eksport.png`. [kode] `crates/skolecas-expr/src/commands.rs:988`. [docs] `docs/besvarelse.md` (K2, K11).
- Forslag:
  - Det minste: en egen feilkode når en rad starter med `a)` fulgt av tekst, med forslaget over.
  - Om `a) tekst` skal godtas som merke med overskrift, og om en tekstrad skal vises uten å gjenta seg selv, er brukerens valg.
- Sikkerhet: høy for motorsvarene. Middels for hvordan raden i anførselstegn ser ut i appen og i PDF-en (ikke sett).

### L1-C-05: PDF-forhåndsvisningen viser til «Rader merket ○», men merkene vises bare i et panel som er lukket
- Alvor: viktig
- Hvor: Forhåndsvis PDF og Besvarelse
- Gjenskaping: Lag noen CAS-rader, og trykk «Forhåndsvis PDF».
- Observert: Venstre kolonne sier «Rader merket ○ og rader med feil er ikke med.» CAS-radene har ingen ○ eller ●, bare øyet for grafikk. Merkene finnes bare i Besvarelse-panelet, som er av som standard (`choices.ts:93`). `docs/besvarelse.md` (K10) beskriver «Arbeid» som CAS og besvarelsen side om side. Det åpnes fra knappen «Besvarelse» i toppfeltet, uten at teksten viser dit. Læreren finner ikke ut hvordan en rad tas ut av PDF-en.
- Forventet: Teksten skal vise hvor valget gjøres, eller gjøre det mulig der.
- Bevis: [kjørt] skjermbilde `lys-1366-ekstra/23-eksport.png`. [kode] `ui/src/i18n/nb.json:1283`, `ui/src/choices.ts:93`.
- Forslag: Legg til knappen «Velg rader …» under teksten. Den går tilbake til Arbeid med Besvarelse åpen. Eller: vis ●/○ på radene i forhåndsvisningen og la dem kunne klikkes.
- Sikkerhet: høy

### L1-C-06: Grader/Radianer i Kalkulator endrer hele dokumentet, men Eksakt/Desimaltall gjør det ikke
- Alvor: viktig
- Hvor: Kalkulator, CAS, 2D-grafikk
- Gjenskaping: Ha `g(x) = sin(x)` i 2D. Gå til Kalkulator og trykk «Grader» for å regne `sin(30)`. Gå tilbake til 2D.
- Observert:
  - Vinkelbryteren kaller `setDegrees`, som skriver dokumentets `angleUnit` (`prefs.ts:181-186`). Det gjelder CAS, grafikk og 3D.
  - Bryteren ved siden av, «Eksakt/Desimaltall», gjelder bare Kalkulatoren (`CalculatorPanel.tsx:443-446`, lokal `setDecimal`).
  - På Kalkulator-flaten står det ingen steder at vinkelvalget gjelder hele dokumentet. Det står bare i Innstillinger → Regning.
  - To brytere som ser like ut, virker altså ulikt.
- Forventet: Like kontroller skal ha samme rekkevidde, eller det skal stå hva vinkelvalget gjelder.
- Bevis: [kjørt] skjermbilde `lys-1366/15-kalkulator.png`. [kode] `ui/src/components/CalculatorPanel.tsx:439-446`, `ui/src/prefs.ts:179-186`.
- Forslag: Gi vinkelsegmentet etiketten «Vinkelmål (hele dokumentet)», og vis en kort melding ved bytte. Eller gjør det lokalt for Kalkulatoren. Det er et produktvalg.
- Sikkerhet: høy for koden. Hva grafikken gjør med `sin(x)` i grader, er ikke prøvd (L3).

### L1-C-07: Verditabell, Regresjon, Steg for steg og Vis grafikken er bare ikoner
- Alvor: mindre
- Hvor: 2D, verktøylinja til høyre
- Gjenskaping: Se på verktøylinja i 2D ved 1366 px.
- Observert:
  - Verktøygruppene til venstre har tekst (Algebra, Løs, Graf …).
  - De fire knappene i halen er bare ikoner, med `title` som eneste tekst (`Workspace.tsx:165-192`). Tooltip vises bare ved hover, ikke på berøringsskjerm.
  - Ved 1366 px er det ca. 360 px ledig mellom «Mål» og «Alle verktøy», så det er plass til tekst. Ved 125 % (ca. 1069 px verktøylinje) er det bare ca. 100 px ledig.
  - Visningsknappene i grafikken og i 3D (hjem, roter, spill av, +, −) er også uten tekst. Det er vanligere og mindre viktig.
- Forventet: En lærer som leter etter verditabell eller regresjon, skal finne dem uten å holde musa over ikoner.
- Bevis: [kjørt] skjermbilde `lys-1366/02-cas.png`, `lys-1366/11-3d.png`. [kode] `ui/src/components/Workspace.tsx:165-192`.
- Forslag: Vis korte tekster under ikonene (som i verktøygruppene) når verktøylinja er minst ca. 1300 px bred. Ellers blir det bare ikoner, som i dag.
- Sikkerhet: høy

### L1-C-08: «Visning» betyr tre forskjellige ting
- Alvor: mindre
- Hvor: toppfeltet, 3D-verktøylinja, Innstillinger → Grafikk
- Gjenskaping: Åpne 3D, og åpne Innstillinger → Grafikk.
- Observert:
  - I 3D står «Visning ▾» både i toppfeltet (tema, tekststørrelse, dysleksi) og i verktøylinja (kameravinkler).
  - I Innstillinger → Grafikk er «Visning: Grafikk» et valg av hvilket grafikkvindu innstillingene gjelder.
- Forventet: Ett ord, én betydning.
- Bevis: [kjørt] skjermbilde `lys-1366/11-3d.png`, `lys-1366-ekstra/20c-innstillinger-grafikk.png`. [kode] `ui/src/i18n/nb.json:520, 624, 1154`.
- Forslag: Bruk «Kamera» eller «Synsvinkel» i 3D (`space.viewButton`), og «Gjelder» eller «Grafikkvindu» i Innstillinger (`prefs.view`).
- Sikkerhet: høy

### L1-C-09: To kontroller for samme tekststørrelse i Innstillinger
- Alvor: mindre
- Hvor: Innstillinger → Lesing og syn
- Gjenskaping: Åpne Lesing og syn.
- Observert: «Tekststørrelse» (Normal/Stor/Størst) og «Skriftstørrelse» (14 px …) står rett under hverandre. Begge kaller `setChosenFont` (`SettingsPreferences.tsx:439-454`). Læreren tror det er to forskjellige ting.
- Forventet: Én kontroll.
- Bevis: [kjørt] skjermbilde `lys-1366-ekstra/20e-innstillinger-lesing-og-syn.png`. [kode] `ui/src/components/SettingsPreferences.tsx:439-454`.
- Forslag: Behold segmentet, og flytt px-listen bak «Egendefinert …», eller fjern den.
- Sikkerhet: høy

### L1-C-10: I PDF-en blandes sans-kursiv for bokstaver med seriff for tall og funksjoner
- Alvor: mindre
- Hvor: PDF-eksport
- Gjenskaping: Eksporter PDF med `f(x) = x^2 - 2` og `g(x) = sin(x)`.
- Observert:
  - I PDF-en står `f`, `x` og `g` i Atkinson Hyperlegible Next Italic (sans). Tall, `sin`, parenteser og «Derivert» står i STIX (seriff). Det synes tydelig i samme formel, og det er ulikt skjermen, der alt er STIX.
  - Årsaken er en bevisst omvei, så teksten i PDF-en beholder vanlige bokstaver (`delivery.css:154-159`).
  - Grafen i PDF-en bruker systemskriften (`.SFNS` på Mac, ifølge `pdffonts`). Den blir altså en annen på Windows.
- Forventet: Én matteskrift i formlene, som på skjermen.
- Bevis: [kjørt] `mise x poppler@26.11.0 -- pdftoppm -r 110 -png …/eksport-test.pdf` og `pdffonts` på samme fil. [kode] `ui/src/styles/delivery.css:154-159`.
- Forslag: Bruk `"STIX Two Text"` i kursiv for `mi.d-variable`. Den følger allerede med appen (`design/fonts.ts`, `stix-two-text/latin-400-italic.css`). Det må prøves om bokstavene fortsatt blir vanlig tekst i PDF-en, slik omveien skal sikre. Gi grafetikettene i PDF-en en skrift som følger med appen.
- Sikkerhet: høy for Mac. Utskriften fra WebView2 er ikke sett.

### L1-C-11: Valgt radioknapp ser ut som et kulepunkt
- Alvor: mindre
- Hvor: Innstillinger → Python («Plassering»), andre steder med native radioknapper
- Gjenskaping: Åpne Innstillinger → Python.
- Observert:
  - Valgt «Automatisk» vises som en liten prikk uten ring. De andre valgene har ring.
  - Valgte avkrysningsbokser i Grafikk og Generelt er lysegrå uten kant, mens tomme har kant. Kontrasten mellom på og av er svak.
  - Radioknappene er native med `accent-color` (`a11y.css:152-161`). WebView2 tegner dem annerledes, så Windows kan se ulikt ut.
- Forventet: En valgt radioknapp skal se valgt ut, som segmentene ellers i appen.
- Bevis: [kjørt] skjermbilde `lys-1366-ekstra/20d-innstillinger-python.png`, `20c-innstillinger-grafikk.png`. [kode] `ui/src/styles/a11y.css:152-161`.
- Forslag: Bruk segmentet her også (som «Figurer fra Python» rett over), eller gi radio og avkrysning egen stil.
- Sikkerhet: middels (WebView2 ikke sett)

### L1-C-12: Tomme tilstander er ulike fra flate til flate
- Alvor: mindre
- Hvor: Hypotesetest, Sannsynlighet (normal), Python
- Gjenskaping: Åpne Hypotesetest. Velg Normalfordeling.
- Observert:
  - Python har en tom tilstand med ikon, tittel og hint (`13-python.png`).
  - Hypotesetest har bare en liten grå linje, «Fyll ut skjemaet og utfør testen.», i et stort tomt kort (`27-hypotesetest.png`).
  - Ved normalfordeling er «Tabell» grå, og «Normaltilnærming» forsvinner, så knappene flytter seg (`26-sannsynlighet-normal.png`). Forklaringen på den grå «Tabell» finnes, men bare som tooltip (`ProbabilityDistribution.tsx:550`).
- Forventet: Samme mønster for tom tilstand (`Tomtilstand` i designsystemet).
- Bevis: [kjørt] skjermbilde `lys-1366/13-python.png`, `lys-1366-ekstra/26-sannsynlighet-normal.png`, `27-hypotesetest.png`. [kode] `ui/src/components/ProbabilityDistribution.tsx:549-564`.
- Forslag: Bruk `Tomtilstand` i hypotesetestens resultat. La «Normaltilnærming» stå grå i stedet for å forsvinne.
- Sikkerhet: høy

### L1-C-13: «rate» er engelsk på bokmål og nynorsk
- Alvor: mindre
- Hvor: Sannsynlighet, Poisson- og eksponentialfordeling (`skolecas-api/src/probability.rs:358, 370`), nb og nn
- Gjenskaping: Velg Poisson-fordeling.
- Observert: Teksten under λ er «rate». Under n står for eksempel «antall forsøk» på norsk.
- Forventet: Et norsk ord, for eksempel «intensitet» eller «gjennomsnitt per intervall».
- Bevis: [kode] `ui/src/i18n/nb.json:344`, `ui/src/i18n/nn.json:344`. Samme verdi i nb og en, funnet ved å sammenligne språkfilene (`python3 -I …/i18n.py`).
- Forslag: Bytt til et norsk ord i nb og nn.
- Sikkerhet: høy (ikke sett på bilde)

### L1-C-14: Meldingen etter PDF-eksport sier ikke hvor filen ble lagret
- Alvor: mindre
- Hvor: Eksporter PDF
- Gjenskaping: Eksporter PDF.
- Observert: Beskjeden er bare «PDF-en er lagret» (`delivery.ts:153`), uten filnavn, mappe eller «Åpne». Lagring av dokument gir «Lagret «navn».» (`nb.json:931`).
- Forventet: Filnavnet og gjerne en handling «Vis i mappe» eller «Åpne».
- Bevis: [kjørt] skjermbilde `lys-1366-ekstra/23b-eksport-ferdig.png`. [kode] `ui/src/delivery.ts:153`, `ui/src/i18n/nb.json:1275`.
- Forslag: Ta med filnavnet i beskjeden, og legg til en handling som åpner mappen (opener-pluginen finnes allerede).
- Sikkerhet: høy

### L1-C-15: Et svar i 3D brytes slik at «− 2» står alene på en linje
- Alvor: mindre
- Hvor: 3D, CAS-panelet (standardbredde 440 px)
- Gjenskaping: Skriv `f(x,y) = (x^2 - y^2)/8 - 2` i 3D.
- Observert: Svaret «→ f(x, y) = x²/8 − y²/8» brytes, og «− 2» står alene på neste linje, selv om det er plass hvis brøkene står tettere.
- Forventet: Brudd etter et likhetstegn eller foran et helt ledd med en tydelig fortsettelse. Ikke et ledd alene.
- Bevis: [kjørt] skjermbilde `lys-1366/11-3d.png`.
- Forslag: La `mathBreak.ts` bryte etter «=» før den bryter mellom ledd, eller la svaret rulle vannrett som inntastingen gjør.
- Sikkerhet: middels

---

**Dekket:**
- Alle 8 bildene i `lys-1366` og alle 19 i `lys-1366-ekstra`, også PDF-en gjort om til bilde.
- Startvinduet i `src-tauri`.
- Media-reglene for lav og smal flate (`a11y.css`, `layout-ux.css`, `shell.css`, `calculator.css`) og kompakt verktøylinje.
- Hurtigtaster per plattform (`shortcuts.ts`: Windows får Ctrl).
- AltGr på norsk tastatur, bare i `App.tsx` og `CasController.ts:105`: de globale hurtigtastene hopper over `altKey` (`App.tsx:103, 132, 166`), så `{ [ ] }` stoppes ikke der.
- Filstatusen og tekstene i Arkiv-menyen, lukkedialogen og gjenopprettingen (i18n og `FileMenu.tsx:105-124`).
- Desimalkomma i tallfelt: det forklares, ikke godtas i stillhet, og det er et bevisst valg.
- Språkfilene: like mange nøkler i nb, nn og en.
- Funnene er sjekket mot `docs/gjenstar.md`, `docs/besvarelse.md` og `docs/review/2026-12-08/laererinnspill-backlog.md`. Ingen av dem står der som kjent eller valgt, utenom de brukervalgene som er nevnt i L1-C-04 og L1-C-05.

**Ikke dekket:**
- Flater som ikke har skjermbilde: Arkiv-menyen, Besvarelse-panelet, Visning-menyen, hjelp og hurtigtaster, lukkedialogen, gjenopprettingsdialogen, 2D med bare grafikk, statistikkdialogen i regnearket og «Juster figur».
- Lagre og åpne som flyt: `files.ts`, `CloseDialog.tsx` og `RecoveryDialog.tsx` er ikke lest (Ctrl+S på et dokument uten navn, lagring som feiler, åpne over ulagrede endringer). L5 dekker dette.
- AltGr i MathField, regnearket og Python-editoren.
- Innlasting ved oppstart (før `surfaceReady`) og første innlasting av Python («Laster … »). Bare tekstene er sett.
- Mørkt tema og nynorsk/engelsk på bildene.

**Ikke verifisert:**
- Alt som gjelder Windows. Ingen bilder fra WebView2 er sett i denne runden (det eneste Windows-bildet er fra 11.12 og har et eldre oppsett). Det gjelder:
  - Hvor Windows legger et vindu som er høyere enn arbeidsområdet (L1-C-01).
  - Høydene ved 125 % og 150 % (L1-C-02, L1-C-03). De er regnet ut fra målte px på Mac-bildene og CSS-en, ikke kjørt.
  - Rullefelt i WebView2. Klassisk Windows-rullefelt tar bredde som macOS ikke tar, og `scrollbar-gutter` brukes ingen steder.
  - Hvordan radio og avkrysning tegnes, og skriftene i PDF fra WebView2.
- Hva grafikken gjør med `sin(x)` når dokumentet står i grader (L1-C-06).
- Hvordan en rad i anførselstegn ser ut i CAS-loggen, Besvarelse og PDF-en (L1-C-04).
