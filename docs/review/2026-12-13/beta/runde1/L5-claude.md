# L5 robusthet og data, runde 1 (Claude Opus)

Reviewer: L5-claude. Kun lesing i repoet. Eksperimentene ligger i `/tmp/skolecas-beta-r1/L5-claude/`:
et lite prøveprogram (`probe/`, avhenger av `skolecas-api` og `skolecas-doc` via sti, bygget mot
repoets `target/`) som åpner filer med `Host::open`, kjører RPC-kommandoer med `rpc::call` og
regner CAS-rader på en tråd med appens stakk (64 MiB). Ingen e2e, ingen app og ingen server er startet.

Kort sagt: filformatet, angre, budsjettene og panikkvernet holdt for alt jeg prøvde (33 skadde eller
ondsinnede filer, se «Dekket»). Det jeg fant, gjelder flere samtidige app-økter, PDF-kanten og noen
mindre ting.

### L5-C-1: To åpne SkoleCAS-vinduer deler én sikkerhetskopi og sletter hverandres
- Alvor: viktig
- Hvor: lagring og gjenoppretting, alle språk. Treffer først og fremst Windows: der starter et nytt
  klikk på snarveien en ny prosess (appen har ingen enkeltinstans-sperre), mens macOS normalt bare
  aktiverer den som kjører.
- Gjenskaping (kjørt med to `Host` på samme datamappe, slik to prosesser ville hatt det):
  1. Vindu A: skriv `a = 1` og ikke lagre. Etter 10 s skrives `autosave.skcas`.
  2. Start SkoleCAS en gang til (vindu B). B tilbyr å gjenopprette «Uten navn», som er A sitt
     ulagrede arbeid, som om appen hadde krasjet.
  3. Avslå i B. Da slettes `autosave.skcas`, og A sin kopi er borte.
  4. B: skriv `b = 2`. B skriver kopien sin til samme fil.
  5. A: lagre til en fil. A sletter `autosave.skcas`, som nå var B sin kopi.
  6. B krasjer eller blir drept. Ved neste start finnes ingen kopi.
- Observert: utskrift fra prøven:
  `B starts, offered recovery of: Some("Uten navn")` → `B declines -> backup exists: false` →
  `A saves its own file -> backup exists: false` → `after B 'crash', restart offers: None`.
- Forventet: hver økt har sin egen kopi, eller appen hindrer en ny økt og fokuserer den som kjører.
  En økt skal aldri tilby eller slette en kopi som en annen levende økt eier.
- Bevis: [kjørt] `l5probe two /tmp/skolecas-beta-r1/L5-claude/two`.
  [kode] `crates/skolecas-doc/src/recovery.rs:23` (fast navn `autosave.skcas`),
  `crates/skolecas-api/src/backup.rs:68` (sletter når `!dirty`), `crates/skolecas-api/src/host.rs:174`
  (`recover(false)` → `discard_autosave`), `src-tauri/Cargo.toml` (ingen `tauri-plugin-single-instance`).
- Forslag: legg inn `tauri-plugin-single-instance` (fokuser vinduet som kjører), eller gi hver prosess
  sin egen kopi med en lås (f.eks. `autosave-<pid>.skcas` pluss en låsfil), og tilby bare kopier uten
  levende eier ved oppstart.
- Sikkerhet: høy for mekanismen, middels for hvor ofte lærere åpner to vinduer.

### L5-C-2: Feiltekster fra PDF-utskriften er hardkodet på bokmål
- Alvor: mindre
- Hvor: PDF-eksport av besvarelsen, nn og en
- Gjenskaping: engelsk språk. Start en PDF-eksport mens en tidligere utskrift henger, eller la
  WebView2 eller WKWebView melde feil.
- Observert: meldingen blir f.eks. «The PDF was not made (en utskrift pågår fortsatt)». Det samme
  gjelder «utskriften ble ikke ferdig», «utskriften stoppet», «utskriften feilet», «ikke på
  hovedtråden», «stien er ikke gyldig tekst» og «PrintToPdf feilet».
- Forventet: hele meldingen er på brukerens språk. Ellers er de tre katalogene komplette:
  1317 og 805 nøkler, like på alle tre språk, og samme plassholdere (kjørt).
- Bevis: [kode] `src-tauri/src/pdf.rs:83`, `:94`, `:97`, `:158`, `:179`, `:182`, `:279`.
  [kjørt] nøkkelsammenligning av `ui/src/i18n/{nb,nn,en}.json` og `errors/*.json`.
- Forslag: egne meldingskoder (`export.pdfBusy`, `export.pdfTimeout` …) i stedet for `text = "…"`.
- Sikkerhet: høy

### L5-C-3: Etter en utskrift som henger, kan ingen PDF lages før appen startes på nytt
- Alvor: mindre
- Hvor: PDF-eksport, Windows og Mac
- Gjenskaping: lest i koden, ikke kjørt. Hvis webviewen aldri kaller tilbake (`PrintToPdf` eller
  `printOperationDidRun`), gir `print` opp etter 120 s, men `BUSY` blir stående til `Job` slippes.
  Det skjer først når tilbakekallet kommer.
- Observert: hver ny eksport svarer straks «en utskrift pågår fortsatt» (på bokmål, se L5-C-2), helt
  til appen startes på nytt. Brukeren får ikke vite at det er en omstart som skal til.
- Forventet: at en utskrift som henger, ikke låser funksjonen for resten av økten, eller at
  meldingen sier hva brukeren skal gjøre.
- Bevis: [kode] `src-tauri/src/pdf.rs:24`, `:82-98`, `Drop for Job` på `:71`.
- Forslag: la `BUSY` holde et tidsstempel og godta en ny utskrift når den gamle er eldre enn
  tidsgrensen. Alternativt: si i meldingen at appen må startes på nytt.
- Sikkerhet: middels. Om en webview faktisk kan la være å kalle tilbake, er ikke prøvd.

### L5-C-4: Lange avhengighetskjeder gjør åpning og hvert øyeblikksbilde kvadratisk, og åpning kan ikke avbrytes
- Alvor: mindre (krever en fil med tusenvis av objekter i kjede, ikke vanlig bruk)
- Hvor: Åpne, alle flater som bruker `objects` eller `ui_snapshot`
- Gjenskaping: en fil med `a0 = 1` og `a{i} = a{i-1} + 1` for i = 1 … n (laget med Python).
- Observert (debug-bygg):

  | n | åpne totalt | `objects` | `ui_snapshot` |
  |---|---|---|---|
  | 1000 | 0,75 s | 0,21 s | 0,25 s |
  | 3000 | 4,4 s | 1,7 s | 1,8 s |
  | 6000 | 16,7 s | 7,2 s | 7,7 s |

  Til sammenligning: 6000 uavhengige objekter åpnes på 1,8 s og gir `ui_snapshot` på 0,19 s. Mens
  åpningen pågår, holder motoren låsen. Lukking går gjennom `after_queued` og venter på den, så en fil
  med n ≈ 20 000 (over 60 s i prøven) kan bare avsluttes ved å tvinge appen ned.
- Forventet: lineær tid i kjedelengden, eller at åpning har budsjett og avbrudd som CAS-radene
  (10 tunge CAS-rader deler ett budsjett på ca. 4 s; det er bra).
- Bevis: [kjørt] `l5probe open chain1000.skcas chain3000.skcas chain6000.skcas flat6000.skcas`.
- Forslag: profiler `objects`. Mistanken er at beskrivelse eller avhengigheter regnes transitivt per
  objekt. Mulig del av E10 i `docs/gjenstar.md`, men det punktet nevner bare `sync_where`.
- Sikkerhet: høy for målingene (debug-bygg), lav for hvor kostnaden ligger.

### L5-C-5: Etterlatte midlertidige filer i brukerens mappe ryddes aldri
- Alvor: mindre
- Hvor: Lagre, Windows først
- Gjenskaping: lest i koden. Krasj eller strømbrudd midt i en lagring, mellom `create_temp` og
  `rename`.
- Observert: `.skcas-<pid>-<n>.tmp` blir liggende ved siden av dokumentet. `remove_stale_temp_files`
  kalles bare for appens datamappe. På Windows og i OneDrive skjuler ikke punktum filen, så læreren
  ser en ukjent fil som også synkes.
- Forventet: filen ryddes, eller den er skjult.
- Bevis: [kode] `crates/skolecas-doc/src/file.rs:288` (bare datamappen),
  `crates/skolecas-api/src/host.rs:68`.
- Forslag: rydd egne, gamle `.skcas-*.tmp` i mappen når et dokument lagres eller åpnes der, eller sett
  skjult-attributtet på Windows.
- Sikkerhet: høy for koden, lav for hvor ofte det skjer.

### L5-C-6: CSV fra norsk Excel blir lest som Latin-1, ikke Windows-1252
- Alvor: mindre
- Hvor: regneark, Importer CSV, Windows
- Gjenskaping: lest i koden. En CSV lagret som «CSV (semikolondelt)» i norsk Excel er ANSI
  (Windows-1252) og inneholder f.eks. «€», «–» eller typografiske anførselstegn.
- Observert: `read_csv` faller tilbake til `char::from(byte)`, altså Latin-1. Bytene 0x80–0x9F blir
  usynlige kontrolltegn (U+0080–U+009F) i stedet for € – “ ” ‰ og lignende. Æ, ø og å (0xC0–0xFF) blir
  riktige.
- Forventet: Windows-1252 som reserve. Det er det Excel på Windows skriver.
- Bevis: [kode] `crates/skolecas-api/src/sheet/files.rs:53-64`.
- Forslag: dekod med en tabell for 0x80–0x9F (eller `encoding_rs::WINDOWS_1252`), og bruk Latin-1 for resten.
- Sikkerhet: høy for koden, middels for hvor ofte det skjer (nyere Excel tilbyr også «CSV UTF-8»).

## Dekket

- **Filformat (kjørt):** 33 laget filer gjennom `Host::open`, `objects`, `cas_rows` og
  `ui_snapshot`: avkortet (halv og minus 10 byte), tom, tilfeldige byte, dobbelt `document.json`,
  dyp JSON (200 000 nivåer, og 5000 nivåer inni et objekt), uttrykk med 100 000 parenteser,
  200 000 minustegn og potenstårn på 50 000, `10^10^10`, sykliske og selvrefererende definisjoner,
  like navn, ukjent og feil `kind`, manglende format, null oppgaver, ukjent språk, for stor
  skriftstørrelse og antall siffer, oppgavenavn på 100 000 tegn, Python-oppføring som ikke er UTF-8,
  CAS-rad på 600 kB, celler med sirkelreferanse, `-1e309` i utsnittet, utsnitt med null bredde,
  HTML og skript i tittel, svar og kandidatnummer, og en «bombe» på 31 og 40 MB mellomrom. Alle ga en
  ryddig feilmelding eller åpnet trygt. Ingen panikk og ingen heng, bortsett fra L5-C-4.
  Omdefinering til et senere objekt (`a = b + 1`, `A = B + (1,0)`, `f` før `g`) overlever lagre og åpne.
- **Atomisk skriving [kode]:** midlertidig fil i samme mappe, `sync_all`, `rename`, mappe-fsync på
  Unix, symbolske lenker følges, skrivebeskyttede filer avvises, og gammel fil står urørt ved feil.
  Testene `appdata_is_written_atomically` og `exports_are_written_atomically` finnes.
- **Angre og gjør om (kjørt):** algebra, CAS-definisjon, regnearkformel som avhenger av begge, og ny
  definisjon. Seks steg tilbake og fram ga riktig A2 (192 → 48 → 18 → tom) og hele tilstanden igjen.
  Historikken er per oppgave, og «ny oppgave» angres ikke. Det ser bevisst ut (`task_restore`).
- **Avbryt og budsjett (kjørt):** tunge CAS-rader ca. 4 s og deretter `cas.tooLarge`, og tunge
  algebra- og regnearkinndata avvises straks. 10 ulike tunge CAS-rader i en fil deler ett budsjett
  (4,2 s totalt). Rekursivt sammensatte funksjoner `f39 = f38∘f38` gir `?` på 0,6 s, ikke heng.
- **Panikk [kode]:** alle kommandoer går gjennom `rpc::guarded` eller `catching`, økten ryddes, og
  motortråden fortsetter. `unwrap_used` og `expect_used` er `warn` med `-D warnings` i alle crates.
  De eneste `expect` i skallet gjelder oppstart. Det som kan ta ned appen, er stakkoverflyt, og
  parsergrensen (nesting 100) stoppet alle dype tilfeller jeg prøvde før regningen.
- **Sikkerhet [kode]:** capabilities er bare `core:default`, og dialog og opener har ingen
  JS-tillatelser. CSP er uten `unsafe-eval` og legges også på workeren. `connect-src` er self og ipc.
  Stier kommer bare fra filvelgeren eller nylig brukte (`recent_path`). Lenker går bare til adresser
  i NOTICE. Python kjører bare når brukeren trykker Kjør, og sandkassen fjerner nett og lagring.
  KaTeX har `trust` av, og SVG-en til besvarelsen escapes i Rust.
- **i18n (kjørt):** nøkler og plassholdere er like på nb, nn og en. Ingen hardkodet tekst i TSX funnet
  med grep. Rust-tekster bruker `pick` med tre språk, unntatt PDF (L5-C-2).
- **Windows [kode]:** rfd 0.18 setter standard filendelse i lagredialogen (`SetDefaultExtension`).
  PDF-stien får `.pdf` og avvises over det åpne dokumentet. HSTRING-sti til `PrintToPdf` (æøå er greit).
  CSV håndterer CRLF og BOM.
- **Lukk med ulagrede endringer [kode]:** `replacing` og `CloseDialog` sender halvskrevet tekst først.
  «Ikke lagre» sletter ikke sikkerhetskopien før filvelgeren er besvart.

## Ikke dekket

- Tilgjengelighet utover stikkprøver (`Dialog.tsx` med `<dialog>` og fokus tilbake, `TaskTabs` med
  `tablist`, `aria-label` på CAS-feltene). Skjermlesere er ikke prøvd (P1 i `gjenstar.md`).
- Python-arbeidets lagring ved krasj (utkast i panelet som ikke er sendt til motoren).
- Ytelsen til sikkerhetskopien hvert 10. sekund i store dokumenter (E10).
- Egne verktøy (`.skverktøy`) og animasjonseksport som filformat.

## Ikke verifisert

- Alt på Windows er lest i koden, ikke kjørt: `rename` over en fil som OneDrive eller antivirus holder
  åpen (gir en OS-feil, men ikke datatap), stier med æøå og mellomrom, og WebView2-utskrift.
- L5-C-3 forutsetter at webviewen kan la være å kalle tilbake. Det er ikke observert.
- At Python i workeren ikke når Tauri-IPC (`ipc://`) på andre måter enn `fetch` og XHR, som er sperret.
- Tidene i L5-C-4 er fra et debug-bygg. Et release-bygg er raskere, men veksten er den samme.
