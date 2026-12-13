# Runde 2, L1 (UI/UX for lærere, Windows først, og webappen): Claude

Grunnlag: `main` på 3022a5ca (lik e0e2b101 utenom briefen), diffen `f0595e65^..e0e2b101` for R-UI, R-FIL (dialogen «Filen er endret») og W1, de nye skjermbildene i `/tmp/skolecas-rui-bilder-125/` (1093 × 535) og bildene fra runde 1. Jeg har ikke kjørt appen, webappen eller e2e (briefen). Det jeg har kjørt, er en liten Chromium-prøve med `playwright-core` fra `ui/node_modules` mot en egen side i `/tmp/skolecas-beta-r2/L1-claude/act/`, og en sammenlikning av nøklene i `ui/src/i18n/*.json`.

### L1-C-01: «Lagre som kopi …» foreslår samme filnavn, så den trygge knappen fører rett til overskriving
- Alvor: viktig
- Hvor: dialogen «Filen er endret» (R-FIL), Windows og Mac, alle språk
- Gjenskaping: Åpne `Øving.skcas` på maskin A. Endre og lagre den samme fila fra maskin B (synkronisert mappe). Endre noe på A og trykk Ctrl+S. Velg «Lagre som kopi …» (hovedknappen, har fokus). Trykk Enter i lagringsdialogen.
- Observert [kode]: «Lagre som kopi …» kaller `save(true)` (`ui/src/files.ts:53`). Den foreslår `suggested_file_name()`, som er dokumentets eget navn, `Øving.skcas` (`crates/skolecas-api/src/host.rs:286-289`). Lagringsdialogen får bare `set_file_name(suggested)` og ingen mappe (`src-tauri/src/lib.rs:137`). Da åpner Windows og macOS den vanligvis i mappen appen sist brukte, altså mappen fila ble åpnet fra. Med Enter og «Ja» på operativsystemets «Vil du erstatte?» skrives den nyere versjonen over. Fila valgt i velgeren går gjennom `save_over` uten kontroll (`crates/skolecas-api/src/files.rs`, `ask_disk = false`). Dialogen som skulle hindre overskriving, har altså en hovedvei som ender i nettopp overskriving, med ett ekstra spørsmål som ligner et vanlig «Erstatt?».
- Forventet: en kopi får et annet navn som standard, for eksempel `Øving (kopi).skcas` eller `Øving 2026-12-13.skcas`, i samme mappe som originalen.
- Bevis: [kode] `ui/src/files.ts:50-55`, `crates/skolecas-api/src/host.rs:286-289`, `src-tauri/src/lib.rs:132-139`
- Forslag: Gi «Lagre som kopi» et eget foreslått navn (`… (kopi)`), og start i dokumentets mappe (`set_directory`). Si gjerne i en beskjed etterpå at dokumentet nå er kopien.
- Sikkerhet: høy for navnet, middels for hvilken mappe Windows velger

### L1-C-02: Webappen: Åpne og import henger for godt hvis filvelgeren kommer mer enn ca. 5 s etter klikket
- Alvor: viktig (blir en blokker hvis første innlasting over nett tar så lang tid, se under)
- Hvor: webappen (W1), Chromium/Edge, Åpne, Importer CSV, egne verktøy, Python-fil
- Gjenskaping: I webappen skriver du en CAS-rad som bruker mye av tidsgrensen på 4 s (`crates/skolecas-cas/src/budget.rs:74`), eller flere slike rader som regnes på nytt. Mens den regner, åpner du Arkiv og velger Åpne.
- Observert:
  - [kode] `webCall` kjøres først når køen `posts` er tom (`ui/src/transport.ts:153`). Først da kaller den `pickFile` (`ui/src/web/engine.ts:139`), som gjør `input.click()` og venter på `change` eller `cancel` (`ui/src/web/files.ts:25-38`). Det finnes ingen tidsgrense og ingen sjekk av `navigator.userActivation`.
  - [kjørt] `node /tmp/skolecas-beta-r2/L1-claude/act/run.mjs` (headless Chromium, samme mønster som `pickFile`). Med 100 ms fra klikk til `input.click()` åpnes velgeren. Med 6 s åpnes den ikke: konsollen viser «File chooser dialog can only be shown with a user activation.», og verken `change` eller `cancel` kommer.
  - [kode] Promiset løses aldri. `posts` tar én kommando om gangen, så alle senere kall til motoren venter bak det. CAS, grafikk og lagring slutter å svare, og Avbryt-knappen hjelper ikke, fordi det er grensesnittet og ikke workeren som venter. Bare omlasting hjelper, og da er dokumentet borte (V1).
  - Samme vei rammer første innlasting: det første kallet starter workeren og laster 12 MB wasm. Klikker læreren Åpne før det er ferdig, over et tregt skolenett, kan velgeren komme for sent. Lastetid over nett er ikke målt (`docs/webapp.md`).
- Forventet: velgeren åpnes, eller læreren får en knapp å trykke på. Køen henger aldri.
- Bevis: [kjørt] `node /tmp/skolecas-beta-r2/L1-claude/act/run.mjs` | [kode] `ui/src/web/files.ts:18-40`, `ui/src/web/engine.ts:126-140`, `ui/src/transport.ts:71,153`
- Forslag: Vis velgeren i selve klikket, før kallet legges i køen. Er det ikke mulig: sjekk `navigator.userActivation.isActive` før `input.click()`, og vis ellers en liten dialog med knappen «Velg fil …». Uansett bør `pickFile` aldri kunne vente for alltid.
- Sikkerhet: høy for nettleseratferden og for at køen henger. Middels for hvor ofte en lærer kommer over 5 s.

### L1-C-03: Webappen: Lagre (Ctrl+S) melder «Lagret» og regner dokumentet som lagret, selv om siden ikke vet om fila kom fram
- Alvor: viktig
- Hvor: webappen, Lagre og Lagre som fra menyen eller Ctrl+S (ikke veien via «Lagre endringene?» før Ny/Åpne, som spør)
- Gjenskaping: Slå på «Spør hvor hver fil skal lagres» i Chrome, eller tilsvarende i Edge. Skriv noe og trykk Ctrl+S. Avbryt nettleserens lagringsdialog. Lukk fanen.
- Observert [kode]:
  - `save()` viser «Lagret «{name}».» når motoren svarer `done` (`ui/src/files.ts:66-68`). I webappen svarer motoren `done` så snart nedlastingen er gitt til nettleseren, og regner dokumentet som lagret.
  - `beforeunload` spør bare når motoren har noe ulagret, et kall er underveis, et utkast ikke er sendt eller en nedlasting er ubekreftet (`ui/src/files.ts:157-158`). Det siste flagget settes bare i `CloseDialog` (Ny/Åpne), ikke ved vanlig Lagre (`docs/webapp.md`, «Virker»).
  - Fanen lukkes derfor uten spørsmål, og webappen husker ingenting (V1). Arbeidet er borte. Det samme skjer hvis nedlastingen blokkeres, for eksempel av en skolepolicy for ukjente filtyper.
  - V2 i `docs/gjenstar.md` handler om navnet og om at hver lagring blir en ny fil, ikke om dette.
- Forventet: Kvitteringen sier hva som faktisk skjedde, for eksempel «Nedlastingen av «X.skcas» er startet. Sjekk at den er lagret.» Lukking spør til læreren har bekreftet, eller i det minste første gang i økten.
- Bevis: [kode] `ui/src/files.ts:58-68`, `ui/src/files.ts:155-160`, `ui/src/components/CloseDialog.tsx` (`setDownloadUnconfirmed` bare der) | [docs] `docs/webapp.md` «Virker», punktet om Lagre
- Forslag: Sett `downloadUnconfirmed` også ved vanlig Lagre i webappen, og bruk en egen kvittering for nedlasting (`inWeb`). Da spør `beforeunload` til læreren har bekreftet, eller har byttet dokument.
- Sikkerhet: høy for koden. Ikke kjørt i nettleser. Hvor vanlig «spør hvor» er på skole-PC-er, er ukjent.

### L1-C-04: Med Storskjerm eller 150 % blir vinduet smalere enn 899 CSS-px, og CAS og grafikk stables så inntastingen havner under kanten
- Alvor: viktig
- Hvor: alle flater med to kort (2D, 3D, regneark), Windows, Storskjerm («for tavle og prosjektor») eller større skrift
- Gjenskaping (regnet, ikke kjørt), med oppgavelinja på Windows 11 på 48 logiske px:
  - 1366 × 768 ved 125 % med Storskjerm på. `fitted_inner_size` gir ca. 1077 × 510 logiske px. Storskjerm zoomer webviewen med 18/14 (`ui/src/prefs.ts:219`, `LARGE_SCREEN_STEP = 4`, `BASE_FONT = 14`). Da blir flaten ca. 837 × 397 CSS-px.
  - 1366 × 768 ved 150 %. Vinduet blir 895 × 424 (testen `hele_vinduet_får_plass_ved_1366_og_150_prosent` i `src-tauri/src/window_fit.rs`).
  - Bærbar med 1024 × 768 speilet til prosjektor, med Storskjerm: ca. 784 × 522.
  - 1920 × 1080 ved 150 % med Storskjerm: ca. 933 × 479. Kortene stables ikke, men flaten ligger på grensen der hele siden ruller.
- Observert [kode]:
  - Under 900 px bredde stables kortene (`ui/src/styles/shell.css:364-381`), og hvert kort blir `max(420px, 80vh)` høyt. Ved 397–522 px vindushøyde, minus toppfelt, faner og verktøylinje, er det 270–380 px igjen til arbeidsflaten. CAS-kortet er 420 px, så inntastingsfeltet nederst i det ligger under kanten, og grafen ligger under det igjen. Læreren må rulle for å skrive og rulle tilbake for å se grafen.
  - Ved ≤ 480 px høyde ruller i tillegg hele siden (`ui/src/styles/a11y.css:169-181`), så det blir rulling i to nivåer.
  - R-UI løste at vinduet får plass. Det som står inne i vinduet, er ikke vurdert for Storskjerm.
- Forventet: På en lærer-PC med Storskjerm, som er laget for tavla, står inntastingen og grafen synlig samtidig uten rulling, eller i det minste inntastingen.
- Bevis: [kode] `ui/src/styles/shell.css:364-381`, `ui/src/styles/a11y.css:169-181`, `src-tauri/src/window_fit.rs` (testen over), `ui/src/prefs.ts:216-221`
- Forslag: Senk grensen for stabling til der to kort faktisk ikke får plass, rundt 700 px, eller stable bare når høyden også er stor. Gi de stablede kortene en høyde ut fra flaten, ikke minst 420 px. Lag skjermbilder med Storskjerm ved 125 % (`UI_REVIEW_SIZE`).
- Sikkerhet: middels (tallene er regnet ut fra CSS og zoom, ikke sett i WebView2)

### L1-C-05: Zoomstripen i 2D dekker x-aksens navn ved lav flate
- Alvor: mindre
- Hvor: 2D (grafikkortet), 1093 × 535, også i Regneark med graf
- Gjenskaping: Nytt dokument, 2D, standard utsnitt, ved 125 % på 1366 × 768.
- Observert: Navneboksen for x-aksen står ved høyre kant på x-aksens høyde (`ui/src/components/AxisNames.tsx:72-78`). Ved lav flate står zoomstripen (`ViewCorner`) midt over x-aksen. På `01-cas-tom.png`, `02-cas.png` og `12-regneark.png` stikker bare kanten av navneboksen fram bak stripen. Ved 1366 × 768 (runde 1) sto stripen lavere, og «x» var synlig. Navnet kan da verken leses eller trykkes på for å endres (aksenavn).
- Forventet: Aksenavnet er synlig og kan trykkes på.
- Bevis: skjermbilder fra den ekte appen, tatt av orkestratoren (`/tmp/skolecas-rui-bilder-125/01-cas-tom.png`, høyre kant ved y ≈ 320) | [kode] `ui/src/components/AxisNames.tsx:72-78`
- Forslag: Flytt x-navnet til venstre for stripen når de overlapper, eller legg stripen nederst i hjørnet også ved lav flate.
- Sikkerhet: høy (synlig på bildene)

### L1-C-06: Webappen viser Ctrl+N for «Ny», men i Chrome og Edge åpner Ctrl+N et nytt nettleservindu
- Alvor: mindre
- Hvor: webappen, Arkiv-menyen og hjelpen, Windows og Chromebook
- Gjenskaping: Åpne webappen i Chrome eller Edge og trykk Ctrl+N.
- Observert [kode]: Menyen viser `shortcut("new")`, som er «Ctrl+N» (`ui/src/shortcuts.ts:30`, `ui/src/components/FileMenu.tsx:49,57`). Det finnes ingen egen variant for webappen. Chromium gir ikke Ctrl+N, Ctrl+T og Ctrl+W til siden, så `preventDefault` i `App.tsx` når aldri fram. Læreren får et nytt, tomt nettleservindu.
- Forventet: Snarveien virker, eller den vises ikke i webappen.
- Bevis: [kode] `ui/src/shortcuts.ts:30`, `ui/src/App.tsx` (`others.n`) | Chromiums reserverte snarveier, ikke kjørt her
- Forslag: Skjul snarveien for Ny i webappen (`inWeb`), eller bruk en annen tast der.
- Sikkerhet: høy

## Sjekket uten funn

- **«Filen er endret» ved lukking og ved Ny/Åpne** [kode]: dialogen legger seg over «Lagre endringene?». Avbryt i lagringsdialogen lar lukkespørsmålet stå, Esc betyr avbryt, og tekstene finnes på nb, nn og en. Gjenoppretting fra sikkerhetskopi gir dokumentet uten fil (`host.rs:203`), så det kan ikke skrive over en nyere fil uten velgerens «Erstatt?». Webappen spør aldri, fordi `disk_stamp` gir `None` i wasm.
- **PDF** [kode]: «Lager PDF …» og `aria-busy` under eksport, hintet «Velg rader i Besvarelse», teksten om vedlagt logg, «Henter forhåndsvisningen …», feilkoder i stedet for bokmålstekst, og overtakelse etter en hengt utskrift (`pdf.rs`). WebView2 setter A4, marger 0 og bakgrunner (`pdf.rs` `print_to_pdf`). Sidepanelet i forhåndsvisningen ruller ved lav høyde.
- **Webappens «Ble filen lagret?»** [kode]: Nei og Esc beholder dokumentet som ulagret, og Ja fortsetter med Ny/Åpne.
- **Innstillinger ved 535 px** [kode]: innholdet blir ca. 315 px høyt (`dialog.css`, `calc(100vh - 220px)`), og hele dialogen får plass.
- **i18n**: nb, nn og en har de samme nøklene. Eneste avvik i plassholdere er `python.example`, som er et kodeeksempel.
- **AltGr** (`{ [ ] } @ $ €` på norsk tastatur) [kode]: snarveiene sjekker `altKey` eller bestemte taster (Enter, mellomrom, S, punktum). Jeg fant ingen snarvei som AltGr utløser.
- **Python** viser ⌘↩ bare på Mac. `shortcuts.ts` velger etter plattform.

**Dekket:** R-UI-diffen: lav flate (`tokens.css`, `calculator.css`, `cas.css`, `components.css`), startvinduet (`window_fit.rs`, `lib.rs`), PDF-flyten (`delivery.ts`, `DeliveryPreview.tsx`, `TaskTabs.tsx`, `pdf.rs`) og kalkulatorens vinkelhint. Fra R-FIL: `ChangedDialog`, `CloseDialog`, `files.ts`, `host.rs` (avtrykk og gjenoppretting) og veien gjennom `prepare_close`. Fra W1: `web/files.ts`, `web/engine.ts`, `skolecas-web/src/engine.rs`, `docs/webapp.md`, `beforeunload` og nedlastingsdialogen. Alle åtte bildene ved 1093 × 535, sammenliknet med runde 1. Fra «Ikke dekket» i runde 1: lukkedialogen, gjenopprettingsdialogen, AltGr og nn/en (nøklene).

**Ikke dekket:** Mørkt tema. Besvarelse-panelet ved 1093 px bredde (det tar `min(400px, 42%)`, så hvert av de to kortene blir ca. 340 px). Statistikkdialogen i regnearket og «Juster figur». Første innlasting av Python i webappen. Firefox og Safari i webappen, blant annet om `window.print()` venter der, ellers fjernes utskriftsoppsettet før utskriften.

**Ikke verifisert:**
- Ekte Windows og WebView2, og alle tallene for skalering.
- `window_fit.rs` og testen for 1920 × 1080 ved 150 % regner med en oppgavelinje på 48 fysiske px (688 px arbeidsområde). I Windows 11 skaleres oppgavelinja, så det er ca. 672. Ved 125 % på 1366 × 768 blir innerflaten da ca. 510 px, ikke de 535 px bildene er tatt med. Loggen får omtrent en halv rad mindre enn på bildene. Margen i `CHROME` gjør at vinduet fortsatt får plass.
- Bildene i `/tmp/skolecas-rui-bilder-125/` er tatt 22:21, før R-UI rettingsrunde 1 (c0fed47d, 22:26). De viser ikke de endelige segmentknappene i kalkulatoren.
- Hvor Windows åpner lagringsdialogen uten `set_directory` (L1-C-01).
- Om Edge eller Chrome på skole-PC-er spør hvor nedlastinger skal lagres (L1-C-03).
- Hvor lang tid første innlasting av motoren tar over nett (L1-C-02).
- Om hele-siden-rulling ved ≤ 480 px lar CAS-loggen vokse til hele innholdet sitt (L1-C-04).
