# T3: Webappen som prøveversjon (Claude Opus 5.5)

Gjennomgått på `main` ved `a80c35b1`, bare ved lesing. Ingen e2e, ingen server og ingen nettleser er kjørt (briefen). Alt om hvordan nettleseren oppfører seg, er derfor [kode] pluss kjent nettleseratferd, med trinn under «Ikke verifisert».

Flyten jeg fulgte: en lærer åpner webappen, åpner en `.skcas` fra Nedlastinger, arbeider, lagrer med Ctrl+S, lukker fanen, og fortsetter neste dag, enten på samme PC eller hjemme.

To av funnene under berører punkter som alt står i `docs/gjenstar.md` (V1 og V2). Briefen ber meg da si hvorfor jeg likevel tar dem opp. Begrunnelsen står i hvert funn. Kort sagt: V1 og V2 beskriver mangler i webappen («husker ingenting», «ny nedlasting hver gang»). De beskriver ikke hva det betyr for en lærer som fortsetter dagen etter. Der mister læreren arbeid, eller tror at det er tapt.

## Funn

### T3-C-1: Ingen sikkerhetskopi i webappen. Krasj, forkastet fane eller omstart sletter alt siden siste nedlasting
- Alvor: blokker (datatap). Står som V1 i `docs/gjenstar.md`. Jeg mener det blokkerer betaen av webappen, se begrunnelsen under.
- Utløses: kanttilfelle (timing eller oppsett: nettleserkrasj, fanen forkastes, maskinen startes på nytt), men følgen er datatap, og da skal det rettes etter T5. README sier at et funn bare blokkerer i vanlig bruk. Merket «blokker» er derfor mitt forslag til orkestratorens triage: det hviler på at T5 gjør datatap rettbart også i et kanttilfelle. Går det ikke gjennom, er funnet viktig.
- Flyt: læreren lager en prøve i webappen i 30–60 minutter uten å trykke Lagre, og nettleseren eller maskinen stopper.
- Gjenskaping:
  1. Åpne webappen og lag noen CAS-rader og en graf. Ikke lagre.
  2. Drep nettleserprosessen (Oppgavebehandling på Windows), eller la Chrome eller Edge forkaste fanen (`chrome://discards`, «Urgent discard»). Strømbrudd og en tvungen omstart for Windows Update gir det samme.
  3. Åpne webappen igjen, eller gjenopprett fanen.
- Observert [kode]:
  - Motoren lages med `Host::new(None)`, altså uten datamappe (`crates/skolecas-web/src/engine.rs:21`). Da gjør `autosave` ingenting: `let Some(dir) = self.dir.clone() else { return Ok(()) };` (`crates/skolecas-api/src/host.rs:159-160`).
  - Kopien som tas 300 ms etter hver endring, ligger bare i sidens minne: `let latest` (`ui/src/web/engine.ts:56`), satt i `receive` (`:87-93`). Den brukes bare når workeren starter på nytt innenfor samme side.
  - `beforeunload` (`ui/src/files.ts:264-268`) dekker en fane som lukkes eller lastes på nytt med vilje. Den hjelper ikke når nettleseren krasjer, fanen forkastes eller maskinen slås av, får siden ikke spørre (vanlig nettleseratferd, ikke kjørt).
  - Ved neste start finnes det ingen kopi, og `RecoveryDialog` får ingenting å tilby. Dokumentet er borte.
  - Ingen tekst i grensesnittet sier dette. `grep -n -i "webapp\|nettleser\|sikkerhetskopi" ui/src/i18n/nb.json` [kjørt] gir seks treff: de to spørsmålene om nedlasting, `file.pickerExpired`, `recovery.text`, `exam.notSecure` og `python.file.backup`. Ingen av dem sier at webappen mangler sikkerhetskopi (se T3-C-3).
- Forventet: det samme som i skrivebordsappen. Neste start tilbyr «Gjenopprette arbeid?» med det som var der.
- Bevis: [kode] `crates/skolecas-web/src/engine.rs:19-24`, `crates/skolecas-api/src/host.rs:159-160`, `ui/src/web/engine.ts:56` og `:87-93`, `ui/src/files.ts:264-268`. [docs] `docs/webapp.md` («Ingenting huskes etter omlasting … og dokumentet også»), V1 i `docs/gjenstar.md`.
- Fantes før (W1). Ikke en regresjon fra runde 2.
- Hvorfor dette blokkerer betaen, selv om V1 står i gjenstar.md:
  - Webappen er nettopp prøveversjonen lærerne skal bruke uten å installere. Lærere som kjenner skrivebordsappen, regner med en sikkerhetskopi.
  - Antakelse, ikke prøvd: skolemaskiner med 4–8 GB RAM forkaster bakgrunnsfaner, og webappen er tung (12 MB wasm, og Pyodide når Python brukes). Trinn 1 under «Ikke verifisert» avgjør om det skjer.
  - Det meste av rettingen finnes alt. Kopien tas, og workeren kan starte fra den (`restore` i `ToWorker`).
- Forslag: lagre `latest` i IndexedDB hver gang en ny kopi kommer, og slett den når dokumentet er lagret og bekreftet eller forkastet. Ved oppstart: finnes en kopi med `dirty`, vis den eksisterende `RecoveryDialog`, og start workeren med `restore: kopien`. Er det for mye til betaen, er T3-C-3 den minste dempingen.
- Sikkerhet: høy for at kopien ikke overlever. Middels for hvor ofte Edge og Chrome faktisk forkaster en slik fane på skolemaskiner (ikke prøvd).

### T3-C-2: Webappen kan ikke gi en fil navn, og lagring gir nummererte kopier, så læreren åpner den gamle neste dag
- Alvor: viktig. Står delvis som V2 i `docs/gjenstar.md`.
- Nytt i forhold til V2: V2 regner med at brukeren velger navnet i nettleserens lagringsdialog, men med standardoppsettet i Chrome og Edge kommer ingen slik dialog. Da kan et nytt dokument aldri få et annet navn enn «Uten navn». Nummererte kopier gjør at læreren åpner den gamle fila neste dag. Ingen av delene står i V2 eller i `docs/webapp.md`.
- Utløses: vanlig bruk.
- Flyt: læreren lager en ny prøve og vil kalle den «1T kap 3 prøve». Hun lagrer flere ganger i løpet av økta og åpner den neste dag.
- Gjenskaping:
  1. Webappen, Ny dokument, skriv noe. Velg Arkiv > «Lagre som …».
  2. Observer: ingen dialog for navn. Nedlastingen heter «Uten navn.skcas», og spørsmålet «Ble filen lagret?» kommer. Svar ja.
  3. Endre noe og trykk Ctrl+S to ganger til, med ja hver gang.
  4. Se i Nedlastinger: «Uten navn.skcas», «Uten navn (1).skcas», «Uten navn (2).skcas». Det samme skjer med en åpnet fil, for eksempel «prøve.skcas» blir til «prøve (1).skcas».
  5. Neste dag: Arkiv > Åpne … og velg «prøve.skcas» (navnet læreren kjenner). Den inneholder ingenting av gårsdagens endringer.
- Observert [kode]:
  - `Chooser::save_path` gir alltid navnet motoren foreslår (`crates/skolecas-web/src/engine.rs:35-37`).
  - Det foreslåtte navnet er stammen til fila dokumentet kom fra, ellers «Uten navn» (`suggested_file_name`, `crates/skolecas-api/src/host.rs:286-289`).
  - Ingen kommando lar brukeren sette dokumentnavnet. `metadata.title` settes bare fra filnavnet ved lagring (`host.rs:341`) og fra `document_state().name` (`tasks.rs:477`). `RenameDialog` gir bare objekter nytt navn.
  - «Lagre som …» gjør derfor det samme som «Lagre» i webappen, selv om ellipsen lover en dialog.
  - Ved navnekollisjon legger nettleseren selv til « (1)». Spørsmålet og kvitteringen viser likevel dokumentnavnet, ikke fila som ble skrevet: «Nettleseren har startet nedlastingen av «prøve»» og «Lagret «prøve».» (`ui/src/files.ts:144-151`, `nb.json:79`, `:950`).
  - Åpnes «prøve (1).skcas», blir dokumentnavnet «prøve (1)», fordi navnet er filstammen (`host.rs:145-148`). Neste lagring gir derfor «prøve (1) (1).skcas».
  - De to testene i `ui/e2e/settings.test.mjs:107` og `:287` hoppes over i webmodus med begrunnelsen «navnet brukeren velger der, når ikke dokumentet».
  - Antakelse, ikke kjørt: filene havner i Nedlastinger. Den mappen synkroniseres ikke med OneDrive som standard, så en lærer som fortsetter hjemme, finner ikke fila der.
- Forventet: «Lagre som …» lar læreren velge navn. Lagre etter Åpne erstatter fila, eller sier tydelig hvor og under hvilket navn den ble lagret.
- Bevis: [kode] filene og linjene over. [docs] V2 i `docs/gjenstar.md` og «Virker ikke» i `docs/webapp.md`. Navnet « (1)» er vanlig nettleseratferd i Chrome, Edge og Firefox, ikke kjørt her.
- Fantes før (W1). Runde 2 la til «Ble filen lagret?», som gjør problemet synligere, men ikke løser det.
- Forslag: den minste rettingen er at «Lagre som …» og første Lagre av et dokument uten navn i webappen viser et felt for filnavn (forhåndsutfylt) før nedlastingen. Motoren bruker allerede navnet den får. I tillegg bør spørsmålet si «Sjekk Nedlastinger. Finnes fila fra før, kan nettleseren ha kalt den «navn (1).skcas»». Den fulle løsningen er File System Access (`showSaveFilePicker`) i Chrome og Edge, som gir lagring til samme fil.
- Sikkerhet: høy (kode og kjent nettleseratferd).

### T3-C-3: Webappen sier ikke noe sted hva den ikke gjør
- Alvor: viktig.
- Utløses: vanlig bruk.
- Flyt: en lærer som har brukt skrivebordsappen, eller som får lenken fra en kollega, prøver webappen.
- Gjenskaping: åpne webappen og se gjennom startflaten, Arkiv-menyen, «Om SkoleCAS» og innstillingene.
- Observert [kode]:
  - Webappen ser ut som skrivebordsappen. Det eneste som er skjult, er hurtigtasten for Ny (`FileMenu.tsx:59`) og nylige filer.
  - Ingen tekst sier at det ikke finnes sikkerhetskopi (T3-C-1), at Lagre er en nedlasting til Nedlastinger (T3-C-2), eller at skriftstørrelse, perspektiver og innstillingene under «Lesing og syn» glemmes når siden lastes på nytt (V1).
  - `grep -rn "inWeb" ui/src` og `grep -rn "MODE" ui/src` [kjørt] viser ingen melding, ingen merkelapp og ingen hjelpetekst for webappen. `inWeb` finnes bare i `files.ts`, `state.ts`, `transport.ts`, `CasController.ts` og `FileMenu.tsx`, og `import.meta.env.MODE` bare i `transport.ts`. `AboutDialog.tsx` nevner ikke webappen.
- Forventet: én fast, kort linje, for eksempel i toppfeltet eller i Arkiv-menyen: «Prøveversjon i nettleseren: ingen sikkerhetskopi. Lagre ofte; filene havner i Nedlastinger.»
- Bevis: [kjørt] de to grep-kommandoene over. [kode] `ui/src/i18n/nb.json`.
- Fantes før (W1).
- Forslag: én i18n-nøkkel på nb, nn og en, vist bare når `inWeb`, ved filknappen eller øverst i Arkiv-menyen. Det er den minste dempingen av T3-C-1 og T3-C-2 hvis de ikke rettes før betaen.
- Sikkerhet: høy.

### Mindre (én linje hver)
- T3-C-4 (mindre, vanlig bruk, fantes før): å dra en `.skcas` inn i webappen åpner den ikke. Den eneste `drop`-handleren er eksamensvakta, og den returnerer uten å gjøre noe utenfor eksamen (`ui/src/exam.ts:124-128`, `if (!guarded() || dragging) return;`). Da gjør nettleseren sitt eget: den navigerer bort, eller laster ned en kopi til («prøve (1).skcas»). [kode], nettleseratferden er ikke prøvd.
- T3-C-5 (mindre, vanlig bruk, fantes før): «Eksporter PDF …» åpner i webappen nettleserens utskriftsdialog uten noen forklaring. Målet kan stå på lærerens skriver, og etterpå kommer ingen kvittering, fordi `export_pdf` svarer `done: false` (`ui/src/web/engine.ts:132-135`). En linje «Velg «Lagre som PDF» i utskriftsdialogen» før `window.print()` ville holdt.
- T3-C-6 (mindre, kanttilfelle, fantes før): hvis motoren ikke lar seg laste (wasm blokkert av skolens filter, gammel nettleser, eller en host med en CSP som stopper wasm), får læreren «Noe gikk galt … Du kan arbeide videre» ved hvert kall. Hvert kall starter en ny worker som feiler igjen (`engine.worker.ts:124` `start(...).catch(crashed)`, `engine.ts:96-122`, `state.ts:449-452`). Meldingen leder feil vei. Det burde stå at webappen ikke kan kjøre i denne nettleseren.

## Dekket
- `docs/webapp.md`, `ui/src/web/` (alle fire filene), `crates/skolecas-web/` (begge filene), `ui/src/files.ts`, `ui/src/transport.ts`, `ui/src/components/CloseDialog.tsx`, `FileMenu.tsx`, lagre- og åpnestien i `crates/skolecas-api/src/files.rs` og `host.rs`, wasm-grenene i `skolecas-doc/src/file.rs` og `skolecas-cas/src/budget.rs`, og listen over testene i `ui/e2e/web.test.mjs`.
- Rettingen av R2-WEB B1 virker i koden [kode] (sluttilstanden er lest, ikke diffen linje for linje):
  - Ctrl+S, Lagre og Lagre før Ny/Åpne setter `downloadUnconfirmed` før nedlastingen.
  - Ja (fokus som standard, så Enter gir ja) fjerner den.
  - Nei og Esc (`onCancel`) beholder dokumentet som ulagret.
  - `beforeunload` leser `documentDirty`.
  - En ny Ctrl+S mens spørsmålet står, får samme svar (`asking`).
  - Etter Åpne går en vanlig Lagre til `/valgt/<navn>`. Den gir ikke «Filen er endret», fordi `disk_stamp` alltid gir `None` i wasm (`skolecas-doc/src/file.rs:253-258`).
- Lange utregninger henger ikke uten avbryt: tidsbudsjettet på 4 s bruker `web_time::Instant` (`skolecas-cas/src/budget.rs:308`), så de stopper også når siden ikke er cross-origin-isolert. Alle `Instant::now` og `SystemTime::now` i `crates/` utenom tester og eksempler bruker `web_time` (`cas_points.rs`, `locus.rs`, `defer.rs`, `animate/job.rs`, `exam/record.rs`, `model.rs`). De to unntakene er testkode: `host.rs:488` og `compute/curves.rs:168`. [kjørt] `grep -rn "Instant::now\|SystemTime::now" crates/`, [kode]
- Ny motor etter stopp (`followNewEngine`) og svarutkast er lest. Ingen nye funn utover P4.

## Ikke dekket
- Python i webappen (Pyodide-lasting, filer inn og ut), import av CSV og egne verktøy, og GIF-eksport. De står i P4.
- Ytelse og lastetid over nett (P4) og hosting (V3).
- Firefox og Safari. Her er bare koden lest.
- Varslene om en celle eller topptekst som ikke er sendt (R2-WEB L5-G-2 og L1-G-2): jeg så bare at `hasUnsentEdits` spør de registrerte kildene (`answers.ts`, `delivery.ts`, `sheetEditing.ts`, `PythonPanel.tsx`), ikke hver kilde i detalj.

## Ikke verifisert (trinn for orkestratoren, i Edge på Windows-VM-en og i Chrome på Mac)
1. **T3-C-1, forkastet fane:** åpne webappen og lag tre CAS-rader uten å lagre. Åpne `edge://discards` (Chrome: `chrome://discards`) i en annen fane og velg «Urgent discard» på SkoleCAS-fanen. Gå tilbake til fanen. Forventet funn: siden lastes på nytt med et tomt dokument, og ingen spørsmål om lagring har kommet. Se også om fanen står som «Auto Discardable» i den listen. Hvis den ikke gjør det, er risikoen mindre i vanlig bruk.
2. **T3-C-1, krasj:** som over, men avslutt `msedge.exe` i Oppgavebehandling og start Edge igjen med «Gjenopprett». Forventet: tomt dokument.
3. **T3-C-2:** standardoppsett i Edge (ikke «Spør hvor hver fil skal lagres»). Lag et nytt dokument, velg «Lagre som …» og så Ctrl+S to ganger til, med ja hver gang. Se i Nedlastinger etter «Uten navn.skcas», «Uten navn (1).skcas» og «Uten navn (2).skcas». Åpne deretter «prøve.skcas» fra Nedlastinger, endre den, trykk Ctrl+S og se om fila heter «prøve (1).skcas», mens kvitteringen sier «Lagret «prøve».».
4. **T3-C-4:** dra en `.skcas` fra Utforsker inn i webappen, både med ulagrede endringer og uten. Noter om siden navigerer bort, om det kommer en ny nedlasting, og om spørsmålet ved lukking kommer.
5. **T3-C-5:** trykk «Eksporter PDF …» i webappen. Noter hvilket mål utskriftsdialogen foreslår, og om PDF-en med «Lagre som PDF» har samme sider som i skrivebordsappen. Prøv også i Firefox, om `window.print()` blokkerer der. Gjør den ikke det, fjernes utskriftsmodusen før utskriften, og hele appflaten blir skrevet ut (`ui/src/delivery.ts:158-166`).
6. **«Ble filen lagret?» med en treg nedlasting:** i Edge med «Spør hvor hver fil skal lagres» på, la lagringsdialogen stå i over 60 s før du trykker Lagre. Se om nedlastingen fortsatt virker, fordi blob-adressen trekkes tilbake etter 60 s (`ui/src/web/files.ts:77`).
