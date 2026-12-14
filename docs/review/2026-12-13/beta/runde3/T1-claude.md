# Runde 3, T1: Første møte og filer (Claude)

Reviewer: Claude Opus 5.5. Commit: `a80c35b1` på `main`. Bare lesing. Jeg har kjørt Rust-tester og `gap_runner`, men ikke e2e, ikke appen og ingen servere.

Kort fortalt: Lagre, «Filen er endret», sikkerhetskopier og eldre filer henger sammen i koden, og jeg fant ingen gale svar der. Det største hullet er utenfor koden: ingenting i repoet lager installasjonspakken for Windows, så første ledd i lærerflyten kan ikke prøves (T1-C-1). To funn gjelder dobbeltklikk-flyten fra runde 2. Lagrede filer kan havne i en annen mappe enn læreren venter (T1-C-2). Dobbeltklikker læreren fila etter et krasj, kan arbeidet som nettopp ble gjenopprettet, forkastes med ett «Ikke lagre» (T1-C-6, datatap i et kanttilfelle).

## Blokkere

### T1-C-1: Ingenting i repoet lager installasjonspakken for Windows, så installasjon og dobbeltklikk kan ikke prøves
- Alvor: blokker (for «ferdig når» i T3, ikke en kodefeil i appen)
- Utløses: vanlig bruk
- Flyt: Læreren laster ned SkoleCAS, installerer den på en Windows-PC og dobbeltklikker en elevfil.
- Gjenskaping: Se etter et bygg av en installasjonspakke for Windows i `.github/workflows/` og i dokumentasjonen.
- Observert:
  - Den eneste jobben som bygger for Windows, er `python-selftest.yml`, og den kjører `cargo build -p skolecas-app --features custom-protocol` (debug, uten `--release`). Den laster opp en løs `.exe` (`skolecas-app-windows-debug` og `-e2e`). Det finnes ingen `cargo tauri build` eller `tauri-action` noe sted, og `tauri.conf.json` har ingen `bundle.windows`.
  - Windows-VM-en har altså bare kjørt et debug-program som startes fra Shared (`docs/windows-test.md`, «For hånd»). Et releasebygg er aldri kjørt på Windows. Releasebygget skiller seg fra debug i blant annet `windows_subsystem = "windows"` (`src-tauri/src/main.rs:2`) og optimalisering.
  - Filtilknytningen fra R2-UI skrives bare av installasjonsprogrammet. I tauri-bundler 2.11 er det `APP_ASSOCIATE` i `nsis/installer.nsi:426–428` (og WiX for MSI). Uten en pakke finnes ingen tilknytning å dobbeltklikke.
  - Med standardoppsettet ville pakken blitt slik: NSIS installerer per bruker (`nsis/mod.rs:444–447`, `CurrentUser`, krever ikke administrator), og installasjonsprogrammet er på engelsk (`mod.rs:549–551`, `["English"]`, selv om `Norwegian.nsh` følger med). Med `"targets": "all"` lages også en MSI, som installerer for hele maskinen (`msi/main.wxs:28`, `InstallScope="perMachine"`) og derfor krever administrator.
- Forventet: En installasjonspakke for Windows kan bygges og legges i VM-en. Den er prøvd som en vanlig bruker uten administratorrettigheter, og `.skcas` er knyttet til appen etterpå.
- Bevis: [kjørt] `grep -rnE "tauri build|tauri-cli|tauri-action|--bundles"` i hele repoet (utenom `target`, `node_modules` og `.git`) treffer bare `README.md:11,19`, vakta og dokumenter, ingen jobb eller skript. [kode] `.github/workflows/python-selftest.yml:62` og `:105` (`cargo build`, ingen pakke), `src-tauri/tauri.conf.json:25–45` (ingen `bundle.windows`), `~/.cargo/registry/.../tauri-bundler-2.11.0/src/bundle/windows/nsis/mod.rs:444–447,549–551`, `.../nsis/installer.nsi:426–428`. [docs] `docs/windows-test.md` (VM-en kjører artefakten fra `python-selftest.yml`), `README.md:19` (`cargo tauri build` er bare nevnt).
- Fantes før. R2-UI gjør hullet større, fordi dobbeltklikk bare kan prøves med en installert pakke. Dette overlapper P5 og B5 i `docs/gjenstar.md`. Jeg melder det likevel som blokker fordi P5 sier at ingen pakke *er* bygget, ikke at repoet mangler en vei til å bygge den. T3 krever at installasjon og åpning av `.skcas` er prøvd i VM-en, og macen kan ikke lage en NSIS-pakke for Windows (`cargo check --target x86_64-pc-windows-msvc` stopper i tauri-build, ifølge loggen 2026-12-14 i `../README.md`).
- Forslag: Legg til en jobb med `workflow_dispatch` på `windows-latest`: `pnpm -C ui build`, `cargo install tauri-cli --locked`, `cargo tauri build --bundles nsis`, og last opp `*-setup.exe`. Sett eventuelt `bundle.windows.nsis.languages` til `["Norwegian", "English"]` samtidig. Det krever en push, og push krever brukerens ja.
- Sikkerhet: høy for at veien mangler. Hva pakken gjør på en lærer-PC, er ukjent til den er prøvd.

## Viktige

### T1-C-2: Lagre som, PDF og «Lagre som kopi» starter ikke i dokumentets mappe, så etter dobbeltklikk havner filene et annet sted
- Alvor: viktig
- Utløses: vanlig bruk
- Flyt: Læreren dobbeltklikker `Ola.skcas` i `Nedlastinger\Prøve R1\`, retter, og lagrer en kommentert kopi med Lagre som eller eksporterer PDF.
- Gjenskaping:
  1. Lagre et dokument i `Dokumenter\SkoleCAS\` med Fil > Lagre som.
  2. Lukk appen. Dobbeltklikk `Nedlastinger\Prøve R1\Ola.skcas` i Utforsker.
  3. Velg Fil > Lagre som, eller Eksporter PDF, og trykk Enter i velgeren.
- Observert [kode]: `pick_save` gir dialogen bare filtypen og navnet (`set_file_name`), aldri en mappe. Da bruker Windows (og macOS) normalt mappen appen sist valgte en fil i. Når fila ble åpnet med Fil > Åpne, var det som regel mappen fila kom fra. Et dobbeltklikk går utenom velgeren, så dialogen åpner i `Dokumenter\SkoleCAS\` fra trinn 1. PDF-en og kopien havner der. Kvitteringen sier ikke hvor (L1-C-14, PDF). Det samme gjelder «Lagre som kopi …» i «Filen er endret» (E36 (3)), og Eksporter PDF for en fil åpnet fra Nylig brukte.
- Forventet: Lagre som, Lagre som kopi og PDF starter i mappen dokumentet ligger i, slik Word og de fleste skrivebordsprogrammer gjør.
- Bevis: [kode] `src-tauri/src/lib.rs:134–141` (`pick_save`: `add_filter` og `set_file_name`, ingen `set_directory`), `crates/skolecas-api/src/files.rs:130` (Lagre som) og `:208` (PDF) gir bare et filnavn til velgeren, `src-tauri/src/launch.rs:97–102` (dobbeltklikk går forbi velgeren gjennom `Chosen`). Hvilken mappe Windows velger, er ikke kjørt (se «Ikke verifisert», punkt 3).
- Fantes før (også for filer åpnet fra Nylig brukte), og dobbeltklikk fra runde 2 (R2-UI) gjør det vanligere. Runde 2 antok at velgeren åpner i fila sin egen mappe (L1-C-01, L5-C-1). Etter et dobbeltklikk holder ikke den antakelsen.
- Forslag: La `FileChooser::save_path` få mappen til `Host::path()` med seg, og kall `set_directory` i `pick_save` når den finnes. Det er én parameter og én linje i skallet, og det retter også E36 (3).
- Sikkerhet: middels. Koden er sikker. At Windows faller tilbake til sist brukte mappe, er kjent oppførsel for velgeren, men ikke prøvd i VM-en.

### T1-C-6: Gjenopprettet arbeid forkastes når læreren dobbeltklikker fila si etter et krasj og svarer «Ikke lagre»
- Alvor: viktig (følgen er datatap)
- Utløses: kanttilfelle (krever krasj, tvungen omstart eller tomt batteri), men dobbeltklikk på fila er den naturlige veien tilbake etterpå
- Flyt: Læreren jobbet i `Prøve R1.skcas`, og PC-en startet på nytt uten lagring. Læreren dobbeltklikker `Prøve R1.skcas` for å fortsette.
- Gjenskaping:
  1. Åpne `Prøve R1.skcas`, gjør en endring, vent 10 s og drep prosessen.
  2. Dobbeltklikk `Prøve R1.skcas` med appen lukket.
  3. Svar «Gjenopprett» på «Gjenopprette arbeid? SkoleCAS har en sikkerhetskopi av «Prøve R1» …».
  4. Svar «Ikke lagre» på det neste spørsmålet: «Prøve R1» har endringer som ikke er lagret. Vil du lagre før du fortsetter?
- Observert [kode]:
  - `restore` merker innholdet som ulagret (`host.rs:203–205`), og `restored()` setter `found = None`.
  - `answer` i `RecoveryDialog.tsx:39` slipper holdet, og `openLaunched` kjører `replacing(openLaunchedFile)` (`files.ts:241`). Det spør, fordi det gjenopprettede dokumentet er ulagret.
  - Spørsmålet viser samme navn som fila som ble dobbeltklikket, så «Ikke lagre» ser ut som det trygge valget: læreren har jo nettopp gjenopprettet.
  - «Ikke lagre» åpner fila fra disk. `Host::open` kaller `discard_autosave` (`host.rs:375`). Siden `found` er `None`, sletter `Backup::remove` øktens kopi, som er den overtatte kopien (`backup.rs` `remove`/`discard`). Det gjenopprettede arbeidet er da borte både fra minnet og fra disken.
- Forventet: Etter «Gjenopprett» blir det gjenopprettede dokumentet stående, og fila som ble dobbeltklikket, åpnes ikke automatisk.
- Bevis: [kode] `ui/src/components/RecoveryDialog.tsx:28–39`, `ui/src/files.ts:235–248`, `crates/skolecas-api/src/host.rs:196–213,351–376`, `crates/skolecas-api/src/backup.rs` (`restored`, `remove`). Ikke kjørt i appen (se «Ikke verifisert», punkt 2d).
- Regresjon fra runde 2 (R2-UI). Før dobbeltklikk fantes ingen automatisk åpning rett etter gjenopprettingen.
- Forslag: Kast fila som venter (`Launched::take`, f.eks. med et `forget_launched`-kall), når læreren velger Gjenopprett, i stedet for å åpne den. Ved Forkast åpnes den som nå.
- Sikkerhet: middels-høy. Kjeden er lest i koden steg for steg, men ikke kjørt.

## Mindre (føres i `docs/gjenstar.md`)

- **T1-C-3** (kanttilfelle): Etter «Gjenopprett» er koblingen til fila borte (`host.rs:203`; `Metadata` har ingen sti, `skolecas-doc/src/model.rs:214`), så Ctrl+S kan lage en ny fil i en annen mappe ved siden av den gamle.
- **T1-C-4** (vanlig bruk): «Kunne ikke lagre: filen er skrivebeskyttet» (`file.readOnly`, `skolecas-doc/src/file.rs:305`) sier ikke at Lagre som er veien videre. At vedlegg åpnet fra Outlook er skrivebeskyttet, er ikke prøvd (punkt 8).
- **T1-C-5** (vanlig bruk): `changed.text` nevner «i et annet vindu», men på Windows kan det ikke lenger være to vinduer (én kopi, R2-UI).
- **T1-C-7** (vanlig bruk, henger sammen med T1-C-1): `"targets": "all"` lager også en MSI som krever administrator (`InstallScope="perMachine"`), og installasjonsprogrammet og «Open with SkoleCAS» er på engelsk. [forslag] Del ut bare NSIS-pakken og sett `nsis.languages`.

## Dekket

- **Dobbeltklikk (R2-UI)** [kode]:
  - `src-tauri/src/launch.rs`: `from_args`, `arrived`, `second_instance` og `open` gjennom `Chosen`, så stien aldri går gjennom grensesnittet.
  - `lib.rs` `run`: pluginen registreres først, og den slås av i selvtest.
  - `ui/src/files.ts` `openLaunched`/`releaseLaunched`: holdene for «recovery» og «preferences» slippes på alle veier, også ved feil (`RecoveryDialog.tsx`, `App.tsx` `.finally`). `loadView`, `followTasks` og `showAppNotices` fanger sine egne feil, så et hold kan ikke bli hengende.
  - Ved Avbryt i lagrespørsmålet blir stien liggende i skallet til neste dobbeltklikk, som avtalt.
  - `tauri-plugin-single-instance` 2.5.5 på Windows sender cwd og argumenter med `WM_COPYDATA`, kaller `AllowSetForegroundWindow` for den som kjører, og avslutter den nye kopien før appens oppsett. Fokus bør derfor virke. Sett i pluginens kilde, ikke kjørt.
  - Kommandoene `launched_file` og `open_launched` trenger ingen tillatelse, fordi `build.rs` ikke har noen `AppManifest`.
- **Lagre, Lagre som og «Filen er endret»** [kode]:
  - `crates/skolecas-api/src/files.rs` `save` (kopi, overskriving og at originalen kontrolleres igjen) og `host.rs` (`save_to`, `save_over`, `check_unchanged_on_disk`).
  - `skolecas-doc/src/file.rs`: avtrykk av innholdet, atomisk skriving og kontroll av skrivebeskyttelse.
  - `ui/src/files.ts` `saveDocument`/`runSave` etter R2-WEB. Skrivebordsveien er uendret i praksis: `asking` og bekreftelsen gjelder bare webappen.
  - `CloseDialog.tsx` for både lukking og bytte. [kjørt] `cargo nextest run -p skolecas-api host::` ga 6/6 bestått.
- **Sikkerhetskopier** [kode]:
  - `backup.rs`: én kopi per økt. En kopi læreren ikke har tatt stilling til, overskrives ikke. `skip` etter «Ikke lagre», så `last_backup` ved `RunEvent::Exit` ikke skriver kopien igjen.
  - `lib.rs`: `AUTOSAVE_EVERY` er 10 s, og `closing` fjerner en utdatert kopi.
  - `rpc.rs` `prepare_close`.
- **Eldre filer** [kode, kjørt]:
  - `legacy_exponents.rs` og `tasks.rs` `sessions_of`: alle oppgavene i en 3.3-fil skrives om ved åpning, ikke bare den aktive.
  - Format 2.0 avvises med `file.formatTooOld`, og det åpne dokumentet står urørt.
  - [kjørt] `cargo nextest run -p skolecas-api --test legacy_exponents --test files` ga 29/29, og `legacy` ga 3/3.
  - Det finnes ingen utgitte eldre filer (E19 og B18 i `gjenstar.md`), så en lærer i betaen møter bare 3.4.
- **Språk** [kode, kjørt]:
  - Én kilde for språket. `startPreferences` sender språket som bare er husket i grensesnittet, til motoren. `menu.rs` følger språket på macOS. Typene i `i18n/index.ts` krever alle nøkler på alle tre språk.
  - [kjørt] `gap_runner` med `Solve(x^2=4)` og `Factor(x^2-1)` i en bokmålsøkt ga riktige svar, så engelske kommandonavn virker uansett språk.
  - En merknad til E35 (5), ikke et nytt funn: på nynorsk viser grensesnittet «Løys» på knappen og i hjelpeteksten (`nn.json:151,966,1201`). `Løys(x^2=4)` gir likevel `cas.notRelation`, «Forventet et uttrykk, ikke en likning eller ulikhet» [kjørt]. Knappen setter ikke inn teksten `Løys(`. Den regner raden i løsemodus (`CasTools.ts` `operate`), så en nynorsklærer kommer videre med knappen. Jeg regner det derfor ikke som blokker. Orkestratoren bør likevel vurdere om E35 (5) skal opp til viktig.

## Ikke dekket

- Startvinduet ved 1366 × 768 og 125–150 %: `window_fit.rs` er lest og rettet i R-UI. At CAS og grafikk stables under 899 px (L1-C-04), er brukerens valg «ikke viktig». Skjermbildet hører til den ekte appen.
- Signering og SmartScreen er utenfor omfanget (brukerens valg). Én opplysning til brukeren, ikke sjekket her: med Smart App Control slått på i Windows 11 stoppes usignerte programmer helt, ikke bare med en advarsel.
- PDF-innholdet (T2), webappen (T3) og regresjoner i matematikken (T4).
- OneDrive, nettverksstasjoner og skriving over en fil som er åpen i et annet program på Windows (E26 (3)–(4)).

## Ikke verifisert (trinn for orkestratoren, i VM-en med pakken fra T1-C-1)

1. **Installasjon som vanlig bruker:** Kjør `SkoleCAS_0.1.0_x64-setup.exe` som en bruker uten administratorrettigheter. Forventet: den installerer under `%LOCALAPPDATA%`, lager en snarvei i Start, og appen starter uten konsollvindu. Se på startvinduet ved 1366 × 768 med 125 % og 150 % skalering, og at inntastingsfeltet i CAS synes.
2. **Dobbeltklikk i fire tilstander:**
   - (a) Appen er lukket: fila åpnes etter oppstart.
   - (b) Appen er åpen uten endringer: fila åpnes i vinduet, og vinduet kommer fram foran Utforsker.
   - (c) Appen er åpen med ulagrede endringer: «Lagre endringene?» står synlig foran, ikke bak et annet vindu.
   - (d) En sikkerhetskopi venter (gjør en endring, vent 10 s og drep prosessen i Oppgavebehandling), og læreren dobbeltklikker *samme* fil. Svar Gjenopprett og deretter «Ikke lagre». Med feilen er endringen borte, og kopien i datamappen er slettet (T1-C-6).
   - Sjekk også at Egenskaper for en `.skcas` viser SkoleCAS som programmet fila åpnes med.
3. **T1-C-2:**
   - Lagre et dokument i `Dokumenter\A\`. Lukk appen, og dobbeltklikk `Nedlastinger\B\Ola.skcas`.
   - Velg Lagre som. Noter hvilken mappe dialogen åpner i. Gjør det samme med Eksporter PDF.
   - Forventet med feilen: `A`. Forventet etter rettingen: `B`.
4. **Flere filer samtidig:** Merk tre `.skcas` i Utforsker og trykk Enter. Utforsker starter trolig én prosess per fil. `Launched` beholder den siste, og de andre forsvinner uten melding. Se hva som skjer.
5. **Åpne og lukke uten endring:** Dobbeltklikk en elevfil, rull og zoom i grafikken, og lukk. Forventet: ingen «Lagre endringene?». Gjør det samme med en fil som er lagret i et større vindu (1920 × 1080) og åpnet ved 1366 × 768.
6. **Gjenoppretting og lagring:** Gjør en endring, drep prosessen og start appen igjen. Velg Gjenopprett og trykk Ctrl+S. Se hvilken mappe og hvilket navn som foreslås, og om læreren skjønner at dette er den samme fila (T1-C-3).
7. **OneDrive:** Lagre to ganger raskt etter hverandre (Ctrl+S, endring, Ctrl+S innen 2 s) i en mappe som synkroniseres med OneDrive. Forventet: begge lagres uten «Kunne ikke lagre» og uten falsk «Filen er endret».
8. **Skrivebeskyttet fil:** Åpne et `.skcas`-vedlegg direkte fra Outlook, endre det og trykk Ctrl+S. Se meldingen (T1-C-4), og at «Lagre …» i lukkedialogen fører videre.
9. **Språk:** Bytt til nynorsk og engelsk i Innstillinger, start appen på nytt, og se at menyen, filvelgerens filtyper og «Uten navn» følger språket.
