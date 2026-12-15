# Webappen (W1, fase 1)

SkoleCAS i nettleseren for lærere i åpen beta: samme grensesnitt, motoren som WebAssembly i en Web
Worker. Siden er statisk og trenger ingen server, og dokumentene blir på maskinen. Fase 1 viser at
hele appen virker fra et statisk bygg i Chromium, lokalt. Hosting og domene er ikke bestemt.
Hvordan den er bygget: «Webappen» i [ARCHITECTURE.md](ARCHITECTURE.md).

## Bygge og kjøre

```sh
pnpm -C ui build:web    # ui/dist-web/: siden, Pyodide og motoren (engine/)
pnpm -C ui serve:web    # http://127.0.0.1:4173 (--port, --dist)
```

- `build:web` kjører de samme sjekkene som `pnpm build`, så `vite build --mode web --outDir dist-web`
  og til slutt `ui/scripts/build-web.mjs`: `cargo build -p skolecas-web --target
  wasm32-unknown-unknown --profile web` og `wasm-bindgen --target web` inn i `dist-web/engine/`.
- Det trengs `rustup target add wasm32-unknown-unknown` og wasm-bindgen 0.2.130, som er festet i
  `mise.toml` i rota (samme versjon som craten; `mise install` henter den).
- `serve:web` er bare til lokal bruk og testene, ikke en del av appen. Den sender headerne siden
  trenger: `Cross-Origin-Opener-Policy: same-origin` og `Cross-Origin-Embedder-Policy:
  require-corp` (delt minne for Python og avbryt) og samme CSP som appen (fra `tauri.conf.json`).
  En host må sende de samme.
- Mappen kan ligge hvor som helst på en server (relative stier, `base: "./"`).

## Tester

- `pnpm -C ui smoke:web`: de elleve elevflytene i `ui/e2e/smoke.mjs` mot webbygget, bare Chromium.
- `pnpm -C ui e2e:ekte <nettleser>` (`safari` eller `firefox`): de elleve flytene (kortform) og fillagring og åpning uten File System Access i ekte Safari og ekte Firefox gjennom WebDriver (`ui/e2e-ekte/`, W25). Ikke i pre-push.
- `pnpm -C ui e2e:web e2e/<fil>.test.mjs …`: vanlige e2e-filer i webmodus (`E2E_WEB=1`), gjennom
  køen som `e2e:files`. `e2e/web.test.mjs` har det bare webappen har (avbryt, ny motor etter stopp,
  spørsmålet ved lukking, bekreftet nedlasting og File System Access) og hoppes over utenfor
  webmodus.
- I webmodus starter `ui/e2e/harness.mjs` `serve-web.mjs` i stedet for testserveren, kaller motoren
  gjennom `window.__skolecasRpc` i siden, gir filen testen har valgt (`test_set_dialog_path`) til
  filvelgeren og lagrer nedlastingene i arbeidsmappen. Playwright kan ikke styre dialogene til File
  System Access, så harnessen tar API-et bort, og testene går reserveveien til Firefox og Safari.
  Testene under «File System Access (B19)» i `web.test.mjs` setter inn velgere og filer i minnet.
- Tester som prøver noe webappen ikke har, er merket med `webSkip(grunn)` eller `NO_RELOAD` fra
  harness. Fem hoppes over: verktøybiblioteket i datamappen, to tester av lagring og ny åpning
  (bildetekst; utsnitt og paneler) som venter på tittelen fra filnavnet nedlastingen ikke gir
  tilbake, og to som laster siden på nytt (språk og skriftstørrelse, dysleksi). Testen av skjulte
  objekter stopper før omlastingen. Lagring og ny åpning av bildetekst, utsnitt og paneler er derfor
  ikke prøvd i webappen.

`e2e/layout-ux.test.mjs` og `e2e/sheet.test.mjs` består i webmodus (E36 (6)). I `layout-ux` er tre ting tilpasset: tittelen etter lagring kommer av at den nedlastede filen åpnes igjen (topplinjen), kvitteringen «Lagret «…».» godtar navnet nedlastingen gir, og arkivmenyen sjekker ikke «Nylige filer» (finnes ikke i webappen); testen av panelbredden etter omlasting hoppes over (`NO_RELOAD`).

Kjørt 2026-12-15 etter W20: nye tester i `web.test.mjs` for `startIn` og forklaringen før PDF.

Kjørt 2026-12-13 (Mac mini M5 Pro, headless Chromium): `smoke:web` 11 av 11 på 20 s;
`e2e:web e2e/web.test.mjs e2e/files.test.mjs e2e/settings.test.mjs` 29 bestått, 6 hoppet over
(de fem over og eksamensmodus, som er slått av også i appen), 0 feil, etter andre rettingsrunde.

## Virker

- CAS, grafikk, 3D, regneark, sannsynlighet, kalkulator og Python (Pyodide), som i appen.
- **Avbryt** av en lang CAS-utregning: svaret `cas.cancelled` kom 2–3 ms etter avbruddet (målt
  med en faktorisering som ellers tok 1,1 s). Krever at siden er cross-origin-isolert. Jobbnummeret
  går gjennom en `Int32Array`, så grensesnittet teller jobbene fra 1 i webappen (i appen starter de
  på klokkeslettet).
- **Lagre og Åpne med File System Access** (Chromium, B19, brukerens valg 2026-12-14): Lagre viser
  nettleserens lagringsdialog med navnet motoren foreslår, og siden skriver selv til filen eleven
  velger (`saveToFile` i `ui/src/web/engine.ts`). Motoren lagrer under filens navn (`save_name` i
  `call_file`), så det blir dokumentets navn og tittel. Senere Lagre og Ctrl+S skriver til samme fil
  uten dialog (også uten endringer: dirty-flagget dekker ikke alt som lagres, se E36 (1) i `gjenstar.md`). Lagre som og «Lagre som kopi …» spør på nytt, og dialogen starter i
  mappen filen dokumentet hører til ligger i (`startIn`; `id` utelates da, så den ikke går foran; forslag fra
  implementereren, ikke prøvd i en ekte nettleser). Åpne bruker `showOpenFilePicker`, og
  Ctrl+S skriver tilbake til den filen; nettleseren spør da først om lov til å skrive. Ny glemmer
  filen. Etter en ny motor (panic) står den bare når kopien den nye motoren starter fra, er tatt
  etter siste Ny eller Åpne; ellers kan motoren ha et annet dokument, og Lagre spør igjen. Lagringen er ferdig først når skrivingen er lukket, så
  «Ble filen lagret?» spørres ikke, og «Lagret «…».» vises. Avbryter eleven dialogen, er ingenting
  lagret. Avviser nettleseren skrivingen eller feiler den, får eleven `file.webWriteDenied` eller
  `file.webWriteFailed`, og dokumentet regnes som ulagret (`documentDirty`) selv om motoren har
  lagret; neste Ctrl+S prøver samme fil igjen. Siden husker `lastModified` og størrelsen etter Åpne
  og hver skriving. Er filen endret siden (f.eks. lagret fra en annen fane), spør Lagre med
  desktop-appens «Filen er endret» før den skriver (kopi, skriv over eller avbryt); Lagre som til en
  ny fil spør ikke. Eksport og import går som før. Prøvd med velgere i
  minnet, ikke med de ekte dialogene.
  **Åpne med ulagrede endringer (E39, W23, brukerens ønske 2026-12-15, løsningen er orkestratorens forslag):**
  lagringsdialogen i «Lagre endringene?» bruker opp brukeraktiveringen fra klikket, så Chromium
  avviste åpne-dialogen etterpå. Derfor viser Åpne filvelgeren først (`openPicked` i
  `ui/src/document/files.ts`, `pickOpenDocument` i `ui/src/web/files.ts`), og først når eleven har
  valgt fil, kommer spørsmålet. Den valgte filen går samme vei som en fil sluppet på siden
  (`openDropped`): Lagre i spørsmålet er et nytt klikk med ny aktivering, filen leses først når den
  åpnes, og Ikke lagre åpner med en gang. Avbryt i velgeren eller i spørsmålet lar dokumentet være.
  Et dokument uten ulagrede endringer går samme vei (velger, så åpning). Viser nettleseren likevel
  ikke velgeren, står `file.pickerExpired` med knappen «Åpne fil» (O1) som starter velgeren på nytt. Uten File System Access og i skrivebordsappen er flyten uendret.
  Testene under «Åpne med ulagrede endringer (E39)» i `web.test.mjs` har velgere i minnet som krever aktivering
  (klikk eller tast gir én, hver velger bruker den opp); de feiler uten endringen. Aktiveringen er en
  modell (ingen tidsgrense på ca. 5 s), ikke Chromiums egen.
- **Åpne** uten File System Access (Firefox, Safari) og **import**: `.skcas` med nettleserens
  filvelger (`<input type=file>`), også en fil i et format
  appen avviser (meldingen som i appen). Import av CSV, egne verktøy og Python-filer går samme vei,
  men er ikke prøvd. Nettleseren viser velgeren bare like etter et klikk (ca. 5 s i Chromium); er
  den tiden gått før kallet kommer fram i køen (`navigator.userActivation`), vises velgeren ikke,
  kallet svarer som ved avbrutt velger, og brukeren får beskjed om å prøve igjen (R2-WEB L1-C-02).
  Av en valgt fil leses høyst `MAX_FILE_BYTES` + 1 byte (40 MiB, den største grensen en
  filkommando har), så motoren avviser en for stor fil uten at hele er lest inn (L5-G-4).
- **Slipp av en `.skcas` på siden** (T3-C-4, forslag fra implementereren): åpner den som Fil > Åpne,
  med samme eksamensregel og spørsmål om ulagrede endringer (`openDropped` i `ui/src/document/files.ts`).
  Flere filer gir den første `.skcas`; en annen filtype gir «Bare SkoleCAS-dokumenter … kan slippes her»
  (slippet stoppes alltid, ellers forlater nettleseren siden). Mens et spørsmål står, ignoreres slippet.
  Med File System Access gir slippet også håndtaket (`getAsFileSystemHandle`), så Ctrl+S skriver
  tilbake til filen som etter Åpne; uten det spør Lagre hvor. Prøvd med slipp bygd i testen
  (`DataTransfer`) og håndtak i minnet, ikke med en ekte fil dratt fra Finder.
- **Motoren lastes ikke** (T3-C-6): lastes ikke motoren (nettet falt ut, wasm-filen mangler), sies
  det én gang («SkoleCAS-motoren ble ikke lastet … last siden på nytt») og alle senere kall svarer
  med samme feil uten å starte nye workere; `engine.crashed` («Du kan arbeide videre») brukes bare
  når en motor som virket, stopper (`unavailable` i `ui/src/web/engine.ts`).
- **Lagre og Lagre som uten File System Access, og all eksport** (prøvd: `.skcas`, SVG, PNG, grafikk
  som PDF, Markdown og CSV): nedlasting under navnet motoren foreslår. GIF og `.skverktøy` går samme vei, men er ikke prøvd.
  Siden får ikke vite om nedlastingen ble lagret. Etter hver lagring av dokumentet (Lagre, Lagre
  som, Ctrl+S og Lagre i spørsmålet før Ny eller Åpne) spør siden derfor «Ble filen lagret?», og
  «Lagret «…».» vises først etter ja (R2-WEB, L1-G-1). Fra nedlastingen starter, regnes dokumentet
  som ulagret: lukkes fanen mens spørsmålet står, spør nettleseren først. Nei eller Esc beholder
  dokumentet, og det regnes fortsatt som ulagret (filknappen viser «Ikke lagret», tittelen har •,
  Ny og Åpne spør om lagring, og nettleseren spør ved lukking; én kilde: `documentDirty` i
  `ui/src/document/files.ts`). Bare ja i dette spørsmålet, eller at dokumentet faktisk byttes ut, fjerner det; et
  oppgavebytte eller en ny motor gjør det ikke. En ny Ctrl+S mens spørsmålet står, starter ingen ny
  nedlasting. I testene svarer `harness.mjs` ja selv, med mindre testen svarer (`answerDownloads`).
- **PDF av besvarelsen:** nettleserens utskrift («Lagre som PDF»), med samme sideoppsett som appen
  skriver ut (`delivery.css`). «Eksporter PDF …» spør først med en dialog («Lagre som PDF») som sier at
  eleven skal velge «Lagre som PDF» som skriver; Avbryt og Esc gjør ingenting, «Åpne utskriftsdialogen»
  fortsetter (`pdfHint` i `ui/src/answers/delivery.ts`, T3-C-5, W20, forslag fra implementereren). Siden får ikke vite om brukeren lagret, så den melder ikke
  «eksportert». Prøvd: når utskriften starter, står siden i utskriftsmodus med besvarelsens sider.
  Ikke prøvd: PDF-en dialogen lager.
- **Dype uttrykk:** motoren har 64 MB stakk (`.cargo/config.toml`). En sum med 559 ledd (dybde nær
  `MAX_DEPTH`) ble regnet ut; parseren avviser over 100 nivåer med parenteser som før.
- Siden spør før den lukkes (`beforeunload`, `ui/src/document/files.ts`) når noe kan gå tapt. Det leses med
  en gang: motoren melder «ulagret» med hvert svar, og kall eller utsatte sendinger underveis,
  svarutkast og Python-tekst som ikke er sendt, og en nedlasting brukeren ikke har bekreftet, teller
  også. Et kall som er underveis gir derfor et spørsmål selv om det bare leser.

## Virker ikke (fase 1)

- **Ingenting huskes etter omlasting:** ingen datamappe, så appvalg (språk, tema, skriftstørrelse),
  perspektiver, verktøybibliotek, nylige filer og sikkerhetskopi er borte når siden lastes på nytt,
  og dokumentet også. Språket som er husket i nettleseren (`localStorage`) virker.
- **Uten File System Access (Firefox, Safari) gir Lagre alltid en ny nedlasting.** Navnet brukeren
  gir i nettleserens lagringsdialog, når ikke appen, så tittelen blir «Uten navn» etter første
  lagring. I Chromium lagres det til filen eleven velger (over).
- **Nylige filer** vises ikke.
- **Etter en panic** starter motoren på nytt fra en kopi tatt 300 ms etter siste endring av
  innholdet, «ulagret», valgt oppgave eller appvalgene. Angrehistorikken og endringer i de siste
  300 ms er borte. Oppgaven som var valgt, velges igjen. Den nye motoren gir oppgavene id-er videre
  fra der den forrige slapp (`continue_task_ids`, også når det ikke finnes noen kopi), så ingen
  gammel id treffer en ny oppgave. Grensesnittet henter oppgavene og innholdet på nytt etter hver ny
  motor (`followNewEngine` i `state/recovery.ts`). Svarutkast som ikke var bekreftet, flyttes til de nye
  id-ene og sendes på nytt (`moveDrafts` i `answers/answers.ts`), til oppgaven den nye motoren har valgt:
  den tar bare imot svar til den. Det er oppgaven eleven så før stoppet, unntatt når kopien var
  eldre enn siste fanebytte; da havner teksten i oppgaven kopien hadde valgt, synlig i feltet, og
  erstatter et svar som stod der på samme bokstav. To utkast til samme felt slås sammen med
  linjeskift. Python-kode som var på vei da
  motoren stoppet, er ikke fulgt opp på samme måte og ikke prøvd: den kan mangle i den nye motoren
  selv om den står i panelet (P4 i `gjenstar.md`). Stopper motoren under selve hentingen, prøves det én gang til, og så ikke mer (ellers
  kunne det gått i ring). Kall med oppgave-id er merket med oppgavelisten grensesnittet hadde da de
  ble lagt i kø; hører den til en tidligere motor, avvises kallet med «Oppgaven ble byttet».
  `web.test.mjs` prøver omstarten ved å la workeren melde `crashed`, både uten kall underveis og
  midt i et kall (to ganger innen to sekunder); en ekte panic er ikke prøvd: release-bygget har
  ingen kommando som gir panic, og ingen inntasting som ga stack overflow ble funnet.
- **Kopien kan ikke bygges opp igjen (E36 (2), R2-WEB L5-C-6):** kan den nye motoren ikke bygge dokumentet fra kopien, starter den tom, og kopien den ikke fikk bygget opp, beholdes for seg (`rescued` i `ui/src/web/engine.ts`; den tomme motorens egne kopier erstatter `latest`, ikke denne). Eleven får dialogen «Dokumentet kunne ikke hentes tilbake» (`RescueDialog`) med «Last ned kopien» (en `.skcas`-fil, `SkoleCAS-kopi.skcas`) og «Forkast kopien». Dialogen kan ikke lukkes med Esc; etter «Last ned kopien» spør dialogen «Ble filen lagret?», for siden får ikke vite om nettleserens lagring ble avbrutt. Bare «Ja, filen er lagret» og «Forkast kopien» forkaster kopien; «Nei» og Esc beholder den. Filen er det motoren ikke fikk lest, så dialogen lover ikke at den kan åpnes igjen. Er det innstillingene som er ødelagt og dokumentet gyldig, åpnes filen (prøvd i `web.test.mjs`). Til eleven har valgt, spør nettleseren ved lukking (`webDirty`). Er det alt en kopi som ventet, står den eldste. Kopien forsvinner fortsatt ved omlasting (V1, ingen lagring per fane). Prøvd i `web.test.mjs` med en ødelagt kopi og med en gyldig kopi med ødelagte innstillinger, begge lagt inn av testen; ikke med en ekte kopi motoren selv har laget (ingen kjent utløser).
- **Kopien kan mangle:** lar dokumentet seg ikke lagre (f.eks. over filgrensen på 32 MiB), regner
  motoren videre, og eleven får én melding om at kopien ikke kan tas, med motorens grunn. Den forrige
  kopien står til en ny lykkes. Ikke prøvd i e2e (krever et dokument over grensen).
- Eksamensmodus (slått av også i appen) og Python-selvtesten finnes bare i appen.
- **Chromium og Firefox er prøvd, Safari ikke ennå.** Firefox 162 (ekte Firefox.app, headless, gjennom geckodriver): `e2e:ekte firefox` 15 av 15 bestått 2026-12-15, med de elleve elevflytene (kortform), nedlasting med «Ble filen lagret?» og åpning gjennom `<input type=file>`; ingen feil som bare skjer i Firefox ble funnet. Safari: testene er skrevet, men ikke kjørt, fordi Safari kjørte på maskinen og safaridriver bare styrer en Safari den selv starter (se «Ekte Safari og Firefox» i [TESTING.md](TESTING.md)). Nettleserens egne dialoger er ikke prøvd i noen av dem.

## Målinger (2026-12-13)

| | |
|---|---|
| `engine/skolecas_web_bg.wasm` | 12,1 MB (4,3 MB med gzip -9) |
| `engine/skolecas_web.js` (lim fra wasm-bindgen) | 16 kB |
| Hele `dist-web/` | 85 MB, av det Pyodide 58 MB (lastes bare når Python åpnes) |
| Bygging av motoren (`--profile web`, LTO, varm cache) | ca. 35–50 s |
| Første CAS-svar (`Løs(x^2-2=0)`) fra siden åpnes | 139–164 ms (lokal server, headless Chromium, ny nettleser hver gang) |
| Vanlig CAS-rad etterpå | 1–15 ms |

Over nett kommer nedlastingen av wasm-fila i tillegg; den er ikke målt.
