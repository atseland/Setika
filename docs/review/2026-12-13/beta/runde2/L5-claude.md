# L5 runde 2: robusthet og data (Claude Opus 5.5)

Grunnlag: `main` på 3022a5ca. Lest: `BRIEF.md`, `../README.md`, `runde1/funn.md`, `runde1/L5-claude.md` og `runde1/L5-gpt.md` (avsnittene «Ikke dekket»), og diffene for R-FIL (8d966304), R-UI (0893249f, PDF-delen) og W1 (`crates/skolecas-web`, `ui/src/web/`). Eksperimentene kjørte med et lite Rust-program i `/tmp/skolecas-beta-r2/L5-claude/probe/` som bruker `skolecas-api` direkte (`rpc::call_file` med en egen `FileChooser`), slik Tauri-skallet gjør.

Kort oppsummert: kjernen i R-FIL holder. Innholdsavtrykket, låsene på sikkerhetskopiene og tmp-ryddingen gjør det de skal i tilfellene jeg prøvde. Funnene ligger rundt rettingene: hva dialogen «Filen er endret» foreslår, hvordan webappen behandler en vanlig Lagre, og hvordan en lærer får åpnet en fil.

### L5-C-1: «Lagre som kopi …» i «Filen er endret» foreslår samme filnavn som fila den advarer mot
- Alvor: viktig
- Hvor: lagring, dialogen «Filen er endret» (R-FIL), Windows og Mac, alle språk
- Gjenskaping: Økt A og økt B har samme `.skcas` åpen (to vinduer, eller hjemme og på skolen via OneDrive). A lagrer. B lagrer og får «Filen er endret». B velger «Lagre som kopi …», som er hovedknappen og har fokus.
- Observert: Lagringsdialogen foreslår nøyaktig samme navn, `Prøve æøå.skcas`. Skallet setter ingen mappe (`set_file_name(suggested)` uten `set_directory`), så Windows og macOS åpner normalt mappen som sist ble brukt, altså den samme. Trykker læreren Enter, spør systemet bare «Vil du erstatte?». Svarer læreren ja, skriver `save_over` over A sin versjon uten ny kontroll. Det var akkurat det dialogen advarte mot.
- Forventet: En «kopi» skal ha et annet navn enn originalen, for eksempel `Prøve æøå (kopi).skcas`. Den skal heller ikke kunne lagres over fila som ble meldt endret uten at sjekken kjøres igjen.
- Bevis: [kjørt] `probe changed`: B får `file.changedOnDisk`, og ved `save {saveAs:true}` foreslår velgeren «Prøve æøå.skcas». [kode] `crates/skolecas-api/src/host.rs:286` (`suggested_file_name` = filstammen), `src-tauri/src/lib.rs:137` (ingen mappe), `crates/skolecas-api/src/files.rs:122–136` (en sti fra velgeren går til `save_over`), `ui/src/files.ts` (`resolveChangedOnDisk`: «copy» → `save(true)`).
- Forslag: Send et eget forslag til velgeren når kopien kommer fra denne dialogen (stamme + « (kopi)»). Velger brukeren likevel den endrede fila, bør `save` kjøre `check_unchanged_on_disk` mot den.
- Sikkerhet: høy for forslaget i velgeren. Middels for at mappen er den samme, fordi det kommer an på operativsystemets minne om sist brukte mappe og ikke er prøvd i den ekte dialogen.

### L5-C-2: Webappen lar fanen lukkes uten varsel etter en vanlig Lagre, selv om nedlastingen ble avbrutt
- Alvor: viktig
- Hvor: webappen (W1), Lagre (Ctrl+S og menyen), alle nettlesere
- Gjenskaping: Lag noe i webappen og trykk Ctrl+S. Avbryt nettleserens lagringsdialog (Chrome og Edge med «Spør hvor hver fil skal lagres», Firefox med spørsmål, eller en blokkert nedlasting). Lukk så fanen.
- Observert: Motoren regner dokumentet som lagret straks nedlastingen er laget (`write_to` → `kept_in`). `beforeunload` ser bare `documentState().dirty`, `webUnsaved()`, utkast og `downloadUnconfirmed`. Det siste settes bare i spørsmålet før Ny/Åpne/lukking (`CloseDialog.tsx:84`), ikke ved en vanlig Lagre. Fanen lukkes derfor uten spørsmål, og webappen husker ingenting etter omlasting (V1). Alt arbeidet er da borte.
- Forventet: Samme regel som i spørsmålet før Ny/Åpne. Siden vet ikke om nedlastingen ble lagret, så dokumentet bør regnes som ulagret til brukeren har bekreftet det, eller i alle fall gi varsel ved lukking.
- Bevis: [kode] `ui/src/files.ts:149` (`save()` uten `setDownloadUnconfirmed`), `ui/src/files.ts:157–160` (`beforeunload`), `ui/src/components/CloseDialog.tsx:84`, `docs/webapp.md` («Siden får ikke vite om nedlastingen ble lagret»). Ikke kjørt i nettleser.
- Forslag: Sett `downloadUnconfirmed` ved hver nedlasting av `.skcas` i webappen, ikke bare i lukkespørsmålet. Fjern det først ved bekreftelse eller ved bytte av dokument.
- Sikkerhet: høy for koden. Middels for hvor ofte det skjer, fordi standardoppsettet i Chrome, Edge og Firefox lagrer rett i Nedlastinger.

### L5-C-3: `.skcas` er ikke knyttet til appen, og appen åpner ikke en fil den får som argument
- Alvor: viktig
- Hvor: skrivebordsappen, Windows først (Utforsker, Teams og OneDrive-vedlegg) og Mac (Finder)
- Gjenskaping: Installer appen og dobbeltklikk en `.skcas` fra en elev.
- Observert: `bundle` i `tauri.conf.json` har ingen `fileAssociations`. `src-tauri/src` leser verken `std::env::args` eller `RunEvent::Opened`. Windows svarer derfor «Hvordan vil du åpne denne filen?», og selv «Åpne med → SkoleCAS» gir et tomt dokument. Læreren må gå via Fil → Åpne. Det finnes heller ingen vakt mot flere instanser, så når tilknytningen kommer, starter hvert dobbeltklikk en ny prosess (sikkerhetskopiene tåler det nå, etter R-FIL).
- Forventet: Lærere får besvarelser som filer og åpner dem med dobbeltklikk. Det er den vanlige måten å åpne et dokument på.
- Bevis: [kode] `src-tauri/tauri.conf.json` (`bundle`: bare `active`, `targets` og `icon`). Søk etter `fileAssociations|std::env::args|RunEvent::Opened|single_instance` i `src-tauri/` gir ingen treff. Runde 1 nevnte det bare i `runde1/kryss-claude-om-gpt.md:288`, og det står ikke i `funn.md` eller `gjenstar.md`.
- Forslag: Legg inn `fileAssociations` for `skcas` og åpne stien fra argv (Windows) og `RunEvent::Opened` (macOS), gjerne sammen med `tauri-plugin-single-instance`, som gir stien videre til vinduet som kjører. Det må prøves i Windows-VM-en.
- Sikkerhet: høy

### L5-C-4: Lagring uten endring skriver nytt tidsstempel, og den andre økten får «Filen er endret» uten at noe er endret
- Alvor: mindre
- Hvor: lagring (R-FIL), Windows og Mac
- Gjenskaping: Åpne samme fil på to maskiner (OneDrive) eller i to vinduer. Trykk Ctrl+S i den ene uten å endre noe. Lagre i den andre.
- Observert: Hver lagring skriver `metadata.modified` på nytt (`model.rs:189`), så bytene endres selv når innholdet er det samme. Den andre økten får `file.changedOnDisk` og teksten «Hvis du skriver over, går de endringene tapt», selv om ingenting går tapt.
- Forventet: Kommentaren i `file.rs` sier at innholdet avgjør, ikke endringstiden. En ren Ctrl+S-vane bør ikke gi en advarsel om tap.
- Bevis: [kjørt] `probe same`: to lagringer av samme uendrede dokument gir `like bytes: false` (904 / 906 byte, forskjellen ligger i `modified`). [kjørt] `probe changed`: B får `file.changedOnDisk` etter at A har lagret uten endring (A sin `cas_eval` feilet i proben, så A lagret et uendret dokument). [kode] `crates/skolecas-doc/src/model.rs:189`.
- Forslag: Ta `metadata.modified` ut av avtrykket (hash av dokumentet uten feltet), eller la være å skrive fila når den ikke er endret og stien er den samme.
- Sikkerhet: høy

### L5-C-5: CSV eller tekst i UTF-16 (Excel «Unicode-tekst») importeres som rot, og appen sier at det gikk bra
- Alvor: mindre
- Hvor: regnearket, Importer CSV (`.csv`, `.tsv` og `.txt` er tillatt), alle språk
- Gjenskaping: Lagre et ark i Excel som «Unicode-tekst (*.txt)» (UTF-16LE med BOM `FF FE`, tabulator mellom feltene) og importer det.
- Observert: Svaret er `{"done": true}` uten melding. Eksportert igjen ser innholdet slik ut: `ÿþx\0,\0y\0\r\n\0,…`. Hver annen byte blir et NUL-tegn, og cellene blir tekst med kontrolltegn.
- Forventet: Les UTF-16 når fila starter med BOM (`FF FE` eller `FE FF`), eller avvis den med en melding.
- Bevis: [kjørt] `probe csv` (`sheet_import_csv` og så `sheet_export_csv`). [kode] `crates/skolecas-api/src/sheet/files.rs:78`: alt som ikke er UTF-8, går til `windows_1252`.
- Forslag: Sjekk BOM for UTF-16 før reserven til Windows-1252, og dekod med `char::decode_utf16`.
- Sikkerhet: høy for feilen. Middels for hvor ofte lærere bruker det formatet.

### L5-C-6: Webappen bygger ny motor fra kopien uten melding når gjenopprettingen feiler, og den tomme motoren overskriver kopien
- Alvor: mindre
- Hvor: webappen (W1), etter et motorstopp
- Gjenskaping: Det krever at `restore` gir `{error}` (ikke panic) for en kopi motoren selv har laget. Jeg har ikke funnet et slikt dokument, og stien er bare lest i koden.
- Observert: `start()` i workeren logger bare `console.error("kunne ikke gjenopprette dokumentet", …)` og går videre med en tom motor. Neste endring tar en ny kopi (300 ms) som erstatter `latest`. Grensesnittet henter oppgavene på nytt og viser et tomt dokument. `dirty` er usann, så `beforeunload` spør ikke. Det eneste som fantes av arbeidet, er da borte uten at eleven fikk vite noe.
- Forventet: Eleven får beskjed, og den gamle kopien beholdes, eller tilbys som nedlasting, til eleven har tatt stilling til den.
- Bevis: [kode] `ui/src/web/engine.worker.ts:107–114`, `ui/src/web/engine.ts` (`receive`: `latest = message.snapshot`).
- Forslag: Meld feilen til siden (`type: "restoreFailed"`), behold `latest`, og la grensesnittet tilby nedlasting av kopien.
- Sikkerhet: lav (ingen kjent utløser)

## Dekket

- R-FIL, lest og delvis kjørt:
  - Innholdsavtrykk og `CHANGED_ON_DISK`: varianter med stier med æøå, uendret lagring og «Lagre som kopi».
  - Alle stedene `save` brukes: `files.ts`, `CloseDialog.tsx` og `prepare_close` (også Cmd+Q på macOS).
  - `ChangedDialog` (fokus og Escape via `Dialog.tsx`, tekster i nb, nn og en).
  - Sikkerhetskopi per økt (`recovery.rs`, `backup.rs`): eierskap, overtakelse, avslag, `Drop` og rydding av låsfiler etter avslutning uten `Drop`.
  - Tmp-ryddingen (streng navnematch, bare vanlige filer).
  - CSV i Windows-1252: BOM håndteres, UTF-16 håndteres ikke (L5-C-5).
- R-UI: overtakelse av hengt utskrift i `pdf.rs`, med jobbnummer og frigjøring bare for sin egen jobb, og feilkoder i stedet for bokmålstekst.
- W1, lest:
  - filvelger og nedlasting
  - `call_file` med virtuelle stier
  - `disk_stamp` i wasm
  - avbryt med `Int32Array` (sammenligningen er likhet, så gamle id-er treffer ikke)
  - generasjoner og kopi og gjenoppretting
  - `beforeunload`
- i18n: nøklene i `nb`, `nn` og `en` (grensesnitt og feilkoder) er like, og ingen norske tekster med æøå står uoversatt på engelsk.
- Sikkerhet: `innerHTML` brukes bare for KaTeX og for SVG fra motoren (`svg.rs` escaper tekst). Grensene for filstørrelse ved import av `.skverktøy` og `.skcas` finnes.
- Python-panelet: utkast sendes forsinket og meldes via `onPendingEdits` og `onUnsentEdits` («Ikke dekket» i runde 1).

## Ikke dekket

- Ytelsen til sikkerhetskopien i store dokumenter (E10) og animasjonseksport (GIF) som filformat.
- Skjermleser (P1) og full tastaturgjennomgang av de nye dialogene. `ChangedDialog` har ingen `aria-describedby`, så forklaringen leses kanskje ikke opp. Det er ikke prøvd.
- Webappen i Firefox og Safari (P4), og `cancel`-hendelsen på filvelgeren der.
- Ugyldige tegn i Windows-filnavn når tittelen kommer fra en fil laget på Mac.

## Ikke verifisert

- Alt på Windows er lest i koden, ikke kjørt. Det gjelder:
  - mappen lagringsdialogen åpner i (L5-C-1)
  - `fs::rename` over en fil som OneDrive eller antivirus holder åpen (`write_atomic` prøver ikke på nytt)
  - `LockFileEx` på låsfilene i `%APPDATA%`
  - overtakelse av en hengt utskrift i WebView2, der det er uklart om `PrintToPdf` godtar en ny utskrift mens den forrige henger
- macOS: om `NSPrintOperation` godtar en ny utskrift mens den forrige henger. Er svaret nei, hjelper overtakelsen etter 120 s ikke på Mac, men den er heller ikke verre enn før.
- L5-C-2 er ikke kjørt i nettleser.
- L5-C-6 har ingen kjent utløser.
- Ingen e2e eller utviklingsserver er startet (etter `BRIEF.md`).
