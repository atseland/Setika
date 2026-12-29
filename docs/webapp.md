# Webappen

Setika i nettleseren for lærere i åpen beta: samme grensesnitt, motoren som WebAssembly i en Web
Worker. Siden er statisk og trenger ingen server, og dokumentene blir på maskinen. Den ligger på
https://cas.lektorseland.no/app/.
Hvordan den er bygget: «Webappen» i [ARCHITECTURE.md](ARCHITECTURE.md).

## Bygge og kjøre

```sh
pnpm -C ui build:web    # ui/dist-web/: siden, Pyodide og motoren (engine/)
pnpm -C ui serve:web    # http://127.0.0.1:4173 (--port, --dist)
```

- `build:web` kjører de samme sjekkene som `pnpm build`, så `vite build --mode web --outDir dist-web`
  og til slutt `ui/scripts/build-web.mjs`: `cargo build -p setika-web --target
  wasm32-unknown-unknown --profile web` og `wasm-bindgen --target web` inn i `dist-web/engine/`.
- Det trengs `rustup target add wasm32-unknown-unknown` og wasm-bindgen 0.2.130, som er festet i
  `mise.toml` i rota (samme versjon som craten; `mise install` henter den).
- `serve:web` er bare til lokal bruk og testene, ikke en del av appen. Den sender headerne siden
  trenger: `Cross-Origin-Opener-Policy: same-origin` og `Cross-Origin-Embedder-Policy:
  require-corp` (delt minne for Python og avbryt) og samme CSP som appen (fra `tauri.conf.json`).
  En host må sende de samme.
- Mappen kan ligge hvor som helst på en server (relative stier, `base: "./"`).
- **Pyodide ligger under en fast adresse per innhold:** `pyodide/<nøkkel>/<fil>`, der nøkkelen er
  16 heksadesimale tegn (de første i en sha256 av `pyodide-lock.json` og kjernefilene, laget av
  `ui/scripts/fetch-pyodide.mjs`; låsefila har sjekksummen til hvert hjul). Appen bygges med nøkkelen
  (`define` i `ui/vite.config.ts`, brukt i `ui/src/python/pyodideUrl.ts`). Samme innhold gir samme
  adresse, så en server kan sende `Cache-Control: public, max-age=31536000, immutable` for alt under
  `pyodide/`, og en ny utrulling laster ikke de ca. 45 MB på nytt. Nytt innhold (ny Pyodide, nye
  pakker, ny py-compile) gir ny nøkkel. Bygget har bare den gjeldende nøkkelen: en fane som var åpen
  fra før en utrulling som byttet nøkkel, får 404 på Pyodide til siden lastes på nytt (som de andre
  filene i `assets/`). `serve:web` sender den samme headeren for Pyodide-filene, og webappen henter
  dem på forhånd etter oppstart (se python.md, `e2e/web-pyodide.test.mjs`).

## Når en del ikke lar seg laste

3D, Python, «Om Setika» og MathLive lastes når de trengs. Faller nettet ut, eller er fila borte etter
en utrulling, feiler lastingen. I Solid 2 stopper en feil som ingen fanger, hele grensesnittet, så hver
`lazy`-del står i en `LoadGuard`: beskjeden står der delen skulle vært, med «Prøv igjen».

- **Et nytt forsøk hjelper ikke alltid.** Chromium og WebKit henter en modul på nytt når `import()` av
  den feilet. Feilet en fil modulen selv importerer, husker WebKit det til siden lastes på nytt, og
  etter en utrulling finnes ikke de gamle filene. Derfor kommer «Last inn siden på nytt» i webappen
  etter ett mislykket forsøk. Den tar kopien i nettleseren først (`reloadAnyway`), og spør om rader
  som ikke er regnet ut. I TAO har prøven tilstanden, og der tilbys det ikke.
- **Stopper grensesnittet likevel,** viser `shared/crash.ts` en boks utenfor Solid med «Last inn på
  nytt». Den ser at grensesnittet er dødt ved at en effekt ikke lenger kjører (`shared/alive.ts`);
  andre feil gir ingen boks. Kan kopien ikke tas, lastes dokumentet ned som fil før siden lastes.
- `e2e/lastefeil.test.mjs` stopper lastingen av hver del, også i webmodus.

## Tester

- `pnpm -C ui smoke:web`: de elleve elevflytene i `ui/e2e/smoke.mjs` mot webbygget, bare Chromium.
- `pnpm -C ui e2e:ekte <nettleser>` (`safari` eller `firefox`): de elleve flytene (kortform) og fillagring og åpning uten File System Access i ekte Safari og ekte Firefox gjennom WebDriver (`ui/e2e-ekte/`, W25). Ikke i pre-push.
- `pnpm -C ui e2e:web e2e/<fil>.test.mjs …`: vanlige e2e-filer i webmodus (`E2E_WEB=1`), gjennom
  køen som `e2e:files`. `e2e/web.test.mjs` har det bare webappen har (avbryt, ny motor etter stopp,
  spørsmålet ved lukking, bekreftet nedlasting og File System Access) og hoppes over utenfor
  webmodus.
- I webmodus starter `ui/e2e/harness.mjs` `serve-web.mjs` i stedet for testserveren, kaller motoren
  gjennom `window.__setikaRpc` i siden, gir filen testen har valgt (`test_set_dialog_path`) til
  filvelgeren og lagrer nedlastingene i arbeidsmappen. Playwright kan ikke styre dialogene til File
  System Access, så harnessen tar API-et bort, og testene går reserveveien til Firefox og Safari.
  Testene under «File System Access (B19)» i `web.test.mjs` setter inn velgere og filer i minnet.
- `e2e/web-lagring.test.mjs` prøver lagringen per fane (se «Lagring per fane»): omlasting, ny lasting
  av samme adresse, to faner, lukking med bekreftelse og krasj, i Chromium og WebKit.
- `ui/e2e-ekte/wkwebview/` prøver webappen i en WKWebView (se «Safe Exam Browser»): `prove.swift` tar
  en URL og JS-uttrykk, `seb.sh` er SEB-prøven. Kjøres for hånd.
- Tester som prøver noe webappen ikke har, er merket med `webSkip(grunn)` fra harness.
  Hoppet over: verktøybiblioteket i datamappen og lagring over en fil (`files.test.mjs`), to tester av
  lagring og ny åpning (bildetekst; utsnitt og paneler, `settings.test.mjs`) som venter på tittelen fra
  filnavnet nedlastingen ikke gir tilbake, og to i `sheet.test.mjs`. Lagring og ny åpning av bildetekst,
  utsnitt og paneler gjennom en fil er derfor ikke prøvd i webappen.

`e2e/layout-ux.test.mjs` og `e2e/sheet.test.mjs` består i webmodus (E36 (6)). I `layout-ux` er tre ting tilpasset: tittelen etter lagring kommer av at den nedlastede filen åpnes igjen (topplinjen), kvitteringen «Lagret «…».» godtar navnet nedlastingen gir, og arkivmenyen sjekker ikke «Nylige filer» (finnes ikke i webappen). Testen av panelbredden etter omlasting kjøres også i webmodus.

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
  uten dialog. Uten endringer skrives samme bytes som sist, med samme `metadata.modified` (`write_to` i
  `storage/host.rs`); på desktop hoppes skrivingen da helt over når filen på disken er lik. Lagre som og «Lagre som kopi …» spør på nytt, og dialogen starter i
  mappen filen dokumentet hører til ligger i (`startIn`; `id` utelates da, så den ikke går foran; forslag fra
  implementereren, ikke prøvd i en ekte nettleser). Åpne bruker `showOpenFilePicker`, og
  Ctrl+S skriver tilbake til den filen; nettleseren spør da først om lov til å skrive. Ny glemmer
  filen. Etter en ny motor (panic) står den bare når kopien den nye motoren starter fra, er tatt
  etter siste Ny eller Åpne; ellers kan motoren ha et annet dokument, og Lagre spør igjen. Lagringen er ferdig først når skrivingen er lukket, så
  «Ble filen lagret?» spørres ikke, og «Lagret «…».» vises. Avbryter eleven dialogen, er ingenting
  lagret. Avviser nettleseren skrivingen eller feiler den, får eleven `file.webWriteDenied` eller
  `file.webWriteFailed`, og dokumentet regnes som ulagret (`documentDirty`) selv om motoren har
  lagret; neste Ctrl+S prøver samme fil igjen. Siden sjekker ikke om filen er endret utenfra,
  og det gjør heller ikke skrivebordsappen (Q22, brukerens valg 2026-12-15: «Unødvendig, fjern»).
  Lagre skriver rett til filen. Eksport og import går som før. Prøvd med velgere i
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
- **Åpne** uten File System Access (Firefox, Safari) og **import**: `.setika` med nettleserens
  filvelger (`<input type=file>`), også en fil i et format
  appen avviser (meldingen som i appen). Import av CSV, egne verktøy og Python-filer går samme vei,
  men er ikke prøvd. Nettleseren viser velgeren bare like etter et klikk (ca. 5 s i Chromium); er
  den tiden gått før kallet kommer fram i køen (`navigator.userActivation`), vises velgeren ikke,
  kallet svarer som ved avbrutt velger, og brukeren får beskjed om å prøve igjen (R2-WEB L1-C-02).
  Av en valgt fil leses høyst `MAX_FILE_BYTES` + 1 byte (40 MiB, den største grensen en
  filkommando har), så motoren avviser en for stor fil uten at hele er lest inn (L5-G-4).
- **Slipp av en `.setika` på siden** (T3-C-4, forslag fra implementereren): åpner den som Fil > Åpne,
  med samme eksamensregel og spørsmål om ulagrede endringer (`openDropped` i `ui/src/document/files.ts`).
  Flere filer gir den første `.setika`; en annen filtype gir «Bare Setika-dokumenter … kan slippes her»
  (slippet stoppes alltid, ellers forlater nettleseren siden). Mens et spørsmål står, ignoreres slippet.
  Med File System Access gir slippet også håndtaket (`getAsFileSystemHandle`), så Ctrl+S skriver
  tilbake til filen som etter Åpne; uten det spør Lagre hvor. Prøvd med slipp bygd i testen
  (`DataTransfer`) og håndtak i minnet, ikke med en ekte fil dratt fra Finder.
- **Motoren lastes ikke** (T3-C-6): lastes ikke motoren (nettet falt ut, wasm-filen mangler), sies
  det én gang («Setika-motoren ble ikke lastet … last siden på nytt») og alle senere kall svarer
  med samme feil uten å starte nye workere; `engine.crashed` («Du kan arbeide videre») brukes bare
  når en motor som virket, stopper (`unavailable` i `ui/src/web/engine.ts`).
- **Lagre og Lagre som uten File System Access, og all eksport** (prøvd: `.setika`, SVG, PNG, grafikk
  som PDF, Markdown og CSV): nedlasting under navnet motoren foreslår. GIF og `.setikaverktøy` går samme vei, men er ikke prøvd.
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
  Ikke prøvd: PDF-en dialogen lager. Safe Exam Browser har ingen utskrift og får en PDF av
  sidebilder i stedet, se der.
- **Dype uttrykk:** motoren har 64 MB stakk (`.cargo/config.toml`). En sum med 559 ledd (dybde nær
  `MAX_DEPTH`) ble regnet ut; parseren avviser over 100 nivåer med parenteser som før.
- Siden spør før den lukkes (`beforeunload`, `ui/src/document/files.ts`) når noe kan gå tapt. Det leses med
  en gang: motoren melder «ulagret» med hvert svar, og kall eller utsatte sendinger underveis,
  svarutkast og Python-tekst som ikke er sendt, CAS-rader som ikke er regnet ut (D396), og en nedlasting brukeren ikke har bekreftet, teller
  også. Et kall som er underveis gir derfor et spørsmål selv om det bare leser.

## Lagring per fane (E36 (1) og (5), E39)

Brukerens valg (Q21, E36 (1), E39): nettleseren husker arbeidet mens fanen lever; to faner deler ikke
tilstand, og hver er en egen versjon av appen, også når samme fil er åpnet i begge; lukkes fanen
med bekreftelse, slettes dataene fra den økten, med advarsel og tilbud om å laste ned; krasjer
nettleseren, blir dataene liggende og tilbys ved neste oppstart, rett i en dialog. Alt nedenfor om
*hvordan* er implementererens forslag (mekanismen, grensene, tidene), ikke brukerens valg, unntatt
fristen for krasjkopier (1 dag, Q41).

**Hva som huskes:** det motoren tar i kopien (`Snapshot`, 300 ms etter siste endring; lastes siden
før det, er den siste endringen borte. Etter Ny og Åpne tas kopien med en gang, og kopien av det
forrige dokumentet slettes; lastes siden før den nye er skrevet, starter den tom i stedet for å hente
fram dokumentet eleven la bort (`replacedCopy`, markøren `setika.stale.<id>` fra `pagehide`, E86 (2)).
Redningskopien røres ikke): dokumentet (også ulagrede endringer, utsnitt og paneler), appvalgene (`AppSettings`), appens verktøybibliotek
(`extras`, `Host::app_data_copy`), valgt oppgave og tittelen. Etter omlasting står alt som før, men
dokumentet regnes som ulagret (unntatt når det er tomt: én oppgave med nytt navn, tomt dokumenthode og
ingen innhold, `Host::forget_changes_if_blank`) og filhåndtaket er glemt, så Lagre spør hvor filen skal ligge. Angrehistorikken
er borte, som etter en panic. Nylige filer og sikkerhetskopi (skrivebordsappens datamappe) finnes ikke i webappen. Språket
ligger fortsatt i `localStorage` (gjelder alle faner).

**Mekanismen (`ui/src/web/persist.ts`, forslag):**

| Del | Rolle |
|---|---|
| `sessionStorage` `setika.tab` | Id-en til fanen. Overlever omlasting, deles ikke med andre faner, dør med fanen. |
| `window.name` `setika-tab:<id>` | En fane åpnet med `window.open` arver `sessionStorage` (også id-en og `setika.left`), men ikke `window.name`. Har siden en `window.opener` og et annet navn, er den en ny fane og får ny id (E86 (1)). |
| IndexedDB `setika-web`, lager `copies` | Kopien (`<id>`), og kopien en ny motor ikke fikk bygd opp (`<id>/rescue`, `RescueDialog`). |
| Web Lock `setika-tab-<id>` | Holdes så lenge siden lever. Viser om en fane er i live; slippes av nettleseren ved lukking og krasj. En duplisert fane arver `sessionStorage`, ser at låsen er tatt og får ny id. |
| `localStorage` `setika.closed.<id>` | Skrives som nuller ved oppstart (lever) og får tidspunktet synkront i `pagehide` (ikke ved `persisted`); `pageshow` nullstiller. Like lange verdier, så den får plass også i et fullt lager. Skiller lukking og omlasting fra krasj. |
| `sessionStorage` `setika.left` | Historikkens lengde, stien og tidspunktet da siden sist ble forlatt, skrevet i `pagehide` (også ved `persisted`) og fjernet ved start og `pageshow`. Skiller en forlatt side fra et krasj når Safari har lagt siden i hurtigbufferen og `setika.closed.<id>` fortsatt sier «lever» (#28). Den er bare bevis når tidspunktet ikke er eldre enn kopiene (`savedAt`, da skrivingen ble bedt om, og `resumedAt`, da en ny side tok kopien tilbake): nettleseren kan gjenopprette `sessionStorage` fra før et krasj. Ellers, og uten tidspunkt, beholdes kopiene. |
| `localStorage` `setika.hidden.<nøkkel>` | Kopien er gjenopprettet eller forkastet i en annen fane: den tilbys ikke mer. Verdien er kopiens `savedAt`, så en nyere kopi tilbys igjen. Fanen som eier kopien, fjerner merket når den tar den tilbake. |

*Valget:* IndexedDB alene har ingen fanebinding. `sessionStorage` alene har fanebindingen, men
bare strenger (dokumentet måtte kodes om, og kvoten er rundt 5 MB mot filgrensen på 32 MiB), og en
annen fane kan ikke lese den etter et krasj, så den kan ikke tilby gjenoppretting. Kombinasjonen gir det
brukeren ba om: id per fane, plass nok (IndexedDB tar binære data uten omkoding), og kopier som en
annen fane kan tilby etter krasj.

**Hver start (`openTab`):** har fanen en id i `sessionStorage`, venter siden inntil 2 s på låsen. Får
den den, beholder fanen id-en og tar kopiene tilbake uten dialog når siden aldri sa fra at den ble
forlatt (verken `setika.closed.<id>` eller en gyldig `setika.left`: krasj, eller en fane nettleseren la bort), ved omlasting (navigasjonstypen
`reload`), når `document.wasDiscarded` er sann, og når samme adresse lastes på nytt i fanen (under).
Ellers (lukket fane åpnet igjen, navigert bort og tilbake) slettes kopiene, og ingenting vises. Går
eleven så helt tilbake til den gamle siden og den står i hurtigbufferen, skriver den kopien sin igjen. Uten
id, eller når en annen side holder låsen (duplisert fane), lages ny id.

**Samme adresse på nytt (`sameAddressAgain`, forslag):** Safe Exam Browsers omlasting er `load(url)`,
og det Enter i adressefeltet gjør, er det samme: nettleseren melder `navigate`, ikke `reload`, og før
ville kopien da blitt slettet. Den tas tilbake når markøren er fersk (under 60 s), stien er den samme,
fanen ikke kom fra en annen side (`navigation.activation.from`), og historikken har høyst fått ett innslag
til siden siden ble forlatt (`sessionStorage` `setika.left`, skrevet i `pagehide`). Går eleven til en annen
side og tilbake, har den oftest fått to, men etter «tilbake» i historikken kappes innslagene foran, og da kan
lengden stå stille. Safari og Firefox oppgir ikke siden før når den lå på en annen opprinnelse (målt i ekte
Safari og Firefox); står lengden også stille, er det tvetydig, og kopien beholdes. En lukket fane som åpnes
igjen innen 60 s *og* melder `navigate` (ikke `back_forward`), får arbeidet tilbake; det er ikke prøvd hva de
ekte nettleserne melder.

**Kopier fra faner uten lås og uten markør** er *forlatte*: fanen har krasjet, eller nettleseren har
lagt den bort for å spare minne (Memory Saver), og da kan eleven fortsatt ha den åpen. Derfor sletter
eller flytter en annen fane dem aldri (F11). De tilbys i dialogen «Gjenopprette arbeid?»
(`TabRecoveryDialog`) med Gjenopprett, Last ned (`.setika`), Forkast (med bekreftelse), Ikke nå og Åpne
en fil. Gjenopprett lager en kopi til denne fanen og skjuler originalen; den vises bare når fanen ikke
har ulagret arbeid, og går skrivingen ikke (fullt lager), står alt som før. Forkast skjuler bare.
Kopier uten ulagrede endringer tilbys ikke. Kopier til faner med markør som er eldre enn 60 s
(`CLOSED_GRACE_MS`), slettes av neste oppstart eller av en åpen fane (rydder hvert minutt), med fanens
lås, og markøren fjernes først når kopiene er borte. Forlatte kopier slettes når de er eldre enn 1 dag.

En kopi regnes som ulagret så lenge siden har en ubekreftet lagring (`webUnconfirmed`), også om motoren
har lagret.

**Lukking (`beforeunload`, `ui/src/document/files.ts`):** har siden noe ulagret, ber den nettleseren
spørre. Nettleseren viser sin egen standardtekst; teksten og knappene kan ikke styres, og Chromium
hopper over spørsmålet uten at brukeren har klikket eller tastet i siden. Blir brukeren stående, åpner
siden dialogen «Dokumentet er ikke lagret» (`CloseOfferDialog`) med «Last ned dokumentet» og «Fortsett
å arbeide». Nedlastingen er en egen kopi (`downloadDocument`), ikke en lagring: filen dokumentet hører
til, røres ikke, og dokumentet regnes fortsatt som ulagret. Lukkes fanen, slettes kopien. Rader som ikke
er regnet ut, er verken med i nedlastingen eller i kopien, og dialogen sier hvilke det gjelder. Er
dokumentet ellers lagret, heter dialogen «Ikke alt er regnet ut» og har bare «Gå tilbake» (D396).

**Det nettleseren ikke lar oss gjøre (ærlig):**
- `pagehide` kan ikke skille omlasting fra lukking, så kopien slettes ved *neste oppstart* eller
  opprydding (etter 60 s), ikke i det øyeblikket fanen lukkes. Blir nettleseren drept før `pagehide`
  rekker å skrive markøren, ser det ut som et krasj, og kopien tilbys. Slik er det når hele
  Safari avsluttes med ⌘Q (Safari 27.2, 2026-12-28): Safari spør først, og velger eleven å forlate siden,
  tilbys arbeidet neste gang adressen åpnes. Kan markøren ikke skrives ved
  oppstart (ingen eller fullt `localStorage`), huskes ingenting.
- At en lukket fane som åpnes igjen, ikke melder navigasjonstypen `reload`, er ikke prøvd i en ekte
  nettleser, bare ved å navigere bort og tilbake.
- Safari kan slette nettstedets data etter 7 dager uten bruk (ITP); kopier som skal overleve lengre enn
  det, må lastes ned.
- Uten IndexedDB, `navigator.locks` eller `sessionStorage` (strenge personvernmodi) huskes ingenting;
  eleven får varselet «Nettleseren lar ikke appen huske arbeidet» (`web.keep.unavailable`) én gang.
  Feiler skrivingen (full kvote), kommer `web.keep.writeFailed`.
- Ingenting forlater nettleseren. Kopiene ligger på maskinen til eleven som brukte den; på en delt
  skolemaskin kan neste bruker i samme nettleserprofil se tilbudet om gjenoppretting (se grensene).
  «Forkast for godt» skjuler kopien; den ligger i nettleserens lager til den er 1 dag gammel.
- En fane nettleseren har lagt bort og eleven så lukker, får ingen markør: arbeidet tilbys som etter et
  krasj, og åpnes fanen igjen, kommer det tilbake.

**Grenser (i `persist.ts`):** fristen på 1 dag (`MAX_ORPHAN_AGE_MS`) er brukerens valg (Q41,
2026-12-15: «en kræsj følges gjerne opp raskt i etterkant»); den regnes fra siste skrevne kopi, for
krasjtidspunktet er ikke kjent. Dialogen (eller et varsel, når ingenting er igjen å tilby) sier hvor
mange kopier som var for gamle og ble slettet. Høyst 5 tilbys om gangen (`MAX_ORPHANS`, forslag), de
nyeste først; resten venter. Ingen grense på antall sletter noe, for kopien kan høre til en fane som lever.
Ingen størrelsesgrense sletter noe heller (E89, rettingsrunden): en skjult kopi (forkastet, eller
gjenopprettet i en annen fane) kan være arbeidet til en fane nettleseren har lagt bort, og den skal
ha det når den kommer tilbake. Lageret begrenses av alderen og nettleserens kvote; går en kopi ikke
inn, får eleven `web.keep.writeFailed` én gang og arbeider videre i motoren (implementererens valg).

Lot kopien som ikke kunne bygges opp, seg ikke flytte til redningskopien (fullt lager), står den under
fanens nøkkel; eleven får `web.keep.writeFailed`, og flyttingen prøves igjen ved hver ny kopi (E89).

**Prøvd** (`e2e/web-lagring.test.mjs`, Chromium og WebKit): omlasting gir dokument, appvalg
og verktøybibliotek; gjenoppretting henter appvalg og visning; en side som kommer tilbake
uten omlasting, viser ingenting; to faner holder hvert sitt dokument gjennom omlasting, også med samme
fil åpnet i begge; en duplisert fane starter tom; lukking med bekreftelse (nettleserens spørsmål, tilbudet,
nedlasting, sletting); krasj (fanen lukkes uten at `pagehide` når appen, og i Chromium et ekte krasj av
siden via CDP): dialogen, Gjenopprett, Last ned, Forkast, Ikke nå, ingen tilbud for en fane uten ulagrede
endringer eller en som lever, ubekreftet nedlasting, ulagret arbeid i fanen som gjenoppretter, en fane
som kommer tilbake etter at en annen har gjenopprettet arbeidet, og grensen på fem. `unit/web-persist.test.mjs` prøver reglene i `persist.ts` mot et IndexedDB i minnet, også slettinger
og flyttinger som feiler og fullt `localStorage`. Full kvote er prøvd med Chromiums egen kvote (CDP). For hånd i Safari 27.2 er det prøvd å avslutte hele
nettleseren med ulagret arbeid, bli stående, forlate, og gjenopprette. **Ikke prøvd:** det samme i Chrome,
Edge og Firefox, en maskin som slås av, en fane nettleseren selv legger bort (Memory Saver, iPad;
`document.wasDiscarded` er bare simulert), og Safaris 7-dagersregel.

## Safe Exam Browser

Webappen skal virke i [Safe Exam Browser](https://safeexambrowser.org) (SEB) på macOS og iOS. Det som står under, er
lest i SEB-kilden (seb-mac, `71228001`, 2026-12-02), merket **[kode]**, prøvd i en WKWebView på
`127.0.0.1`, merket **[kjørt]**, eller prøvd i ekte SEB, merket **[SEB]**. Under eksamen brukes en eksamensprofil (`?profil=`, [eksamensmodus.md](eksamensmodus.md) «Eksamensprofil»), og ferdige `.seb`-filer ligger i [`seb/`](../seb/README.md).

**Prøvd i ekte SEB** (2026-12-19, SEB 3.7.2 på macOS 27.2, mot `cas.lektorseland.no/app/`, med brukerens
ja), og på nytt 2026-12-28 med eksamensprofilen (`?profil=matematikk`). Oppsettet var mykere enn på eksamen: klassisk kiosk (`lockdownModePolicy` 1,
ikke AAC), bytte mellom apper tillatt, `detectAccessibilityApps` av (ellers krever SEB full disktilgang),
og anbefalingene under. Virket **[SEB]**: appen starter i SEB-vinduet; CAS med brøk, `Løs` og ≈-bryteren;
klikk på svar inn i inntastingen (D342); besvarelsen med tekstsvar og formel; «Eksporter PDF …» gir
PDF-en av sidebilder og lastes ned til `~/Downloads`; regnearket (D339); Sannsynlighet og Hypotesetest;
SEBs omlasting beholder arbeidet; Lagre laster ned `.setika`, og Åpne går gjennom SEBs filpanel.
Den 28.
kom i tillegg: 3D; Python med numpy, matplotlib og `input()` (altså isolert); stolpediagram; «Eksporter
PDF …» med graf og 3D-figur, med kandidatnummeret først i filnavnet; kontrollkoden (KR2); og krasjkopien
(KR11): etter at SEB ble drept, fikk en annen kandidat ikke noe tilbud, mens samme kandidat fikk tilbake
CAS, 3D, regneark og Python. **Ikke prøvd i SEB:** AAC-modus, låst appbytte, iOS og `seb/setika.seb`
uendret på macOS.

**Feller når SEB prøves på en Mac i bruk:** AAC stenger nettet for alle andre programmer mens økten varer
(Apples dokumentasjon for `AEAssessmentSession`). Med `allowSiri` og `allowDictation` på sto
Siri og diktering på etter prøven, også når SEB ble avsluttet på vanlig måte **[SEB]**; SEB setter dem
tilbake bare i AAC-modus **[kode]**. Noter verdiene før prøven (`Assistant Enabled` i
`com.apple.assistant.support` og `DictationIMMasterDictationEnabled` i
`com.apple.speech.recognition.AppleSpeechRecognition.prefs`), og sett dem tilbake etterpå.

**WKWebView-prøven** (`sh ui/e2e-ekte/wkwebview/seb.sh [url] [--seb]`, 2026-12-16, macOS 27.2, standard
`WKWebViewConfiguration`, `serve:web`; med og uten `window.SafeExamBrowser`, med samme resultat).
Dette er ikke SEB. **[kjørt]**

| | Resultat |
|---|---|
| `crossOriginIsolated` | `true` |
| `typeof SharedArrayBuffer` | `function` |
| Appen kommer opp og regner `1+1` | ja |
| Radene etter `load(url)` (SEBs omlasting: `navigate`, `history.length` 1 før og etter) | står (se «Samme adresse på nytt») |
| `window.print()` | returnerer, kaster ikke, ingen `beforeprint`, ingen dialog |

`window.print()` uten dialog gjelder en WKWebView uten egen utskriftshåndtering, som SEB (under).
En WKWebView uten global `SharedArrayBuffer` (som i Tauri, [python-spike-tauri.md](https://github.com/atseland/Setika/blob/e60195824393c612020bab6903b85bbc5fa56c4f/docs/python-spike-tauri.md))
ble ikke sett her. Det er prøvd i Chromium med `SharedArrayBuffer` slettet: motoren bruker da delt
WebAssembly-minne, og avbryt virker (`web.test.mjs`).
Det gjelder bare en side som fortsatt er isolert (`crossOriginIsolated`). Uten isolering, for eksempel
i en ramme i en side uten COOP og COEP, virker ikke avbryt: jobben stopper først ved tidsgrensen, og
`input()` gir Setikas melding om at programmet ikke kan spørre om svar ([tao.md](tao.md), [kjørt]).

**Hva Setika gjør under SEB.** SEB kjennes på `window.SafeExamBrowser`, som bare den moderne
WebView-en setter (`SEBAbstractModernWebView.swift`), eller på `SEB/` i user agent, som begge får
(`customSEBUserAgent`) **[kode]** (`ui/src/shared/seb.ts`):

- **Reload og Cmd+R** gir arbeidet tilbake, som en omlasting (se «Samme adresse på nytt»). SEB kaller
  `load(url)`, ikke `reload` (`SEBAbstractModernWebView.swift`) **[kode]**.
- **«Back to Start»** (vises når `restartExamURL` eller `restartExamUseStartURL` er satt) laster
  adressen i samme visning **[kode]**. Peker den på Setika, blir arbeidet med, som ved Reload. Ikke
  prøvd.
- **Ingen andres kopier tilbys.** SEB tømmer cookies, SessionStorage og diskcache ved start, ved
  avslutning og mellom økter (`resetAllCookies`, `examSessionClearCookiesOnStart/End`, begge `YES`
  som standard), men **ikke** IndexedDB eller localStorage **[kode]**. Kopien til forrige elev ligger
  der fortsatt (til den er 1 dag gammel), så under SEB brukes bare kopien til fanens egen id, og
  dialogen «Gjenopprette arbeid?» vises aldri. Prisen: krasjer eller avsluttes SEB, får eleven heller
  ikke tilbake sitt eget arbeid. Eleven bør lagre underveis. I eksamensprofilen tilbys i stedet kopien med
  samme profil og kandidatnummer etter at nummeret er skrevet inn (KR11, [eksamensmodus.md](eksamensmodus.md)).
- **«Eksporter PDF …» lager PDF-en selv** (Q54, brukerens ja 2026-12-16) og laster den ned, uten
  `window.print()`. Se «PDF av sidebilder» under.
- **Ingen «Skriv ut» på papir:** «Skriv ut …» vises ikke i Arkiv, ⌘P/Ctrl+P gjør ingenting, og
  «Skriv ut forklaringen» vises ikke i Steg for steg (Markdown og HTML lastes ned som ellers). SEB har
  ingen utskriftshåndtering, og `allowPrint` leses bare i innstillingene **[kode]**. Valg som bare
  ga en melding, forvirret i ekte SEB (F1).

**PDF av sidebilder.** Mekanismen, oppløsningen og grensene er forslag fra implementereren. Hver
A4-side i den skjulte utskriftskopien tegnes til et JPEG-bilde (`ui/src/web/pageImages.ts`:
[modern-screenshot](https://github.com/qq15725/modern-screenshot) 4.7.0, MIT, gjennom SVG
`foreignObject` og canvas, lastet først når eleven eksporterer). Motoren setter bildene sammen
(`export_pages_pdf`, `pages_pdf` i `crates/setika-api/src/render/export.rs`): én A4-side per bilde,
JPEG-bytene lagres slik de er.

- **Teksten er bilde:** den kan ikke markeres eller søkes i, og skjermlesere får ingenting. Dialogen
  før eksporten sier det. Andre nettlesere bruker utskrift og beholder ekte tekst.
- **Oppløsning og størrelse:** to piksler per CSS-piksel (192 dpi), JPEG-kvalitet 0,9. **[kjørt]** i
  WKWebView: 9 A4-sider på 1,3 til 1,8 s, 5,5 MB (tette sider med kode 550 til 650 kB, en side med graf
  330 kB, en side med brøk, rot, graf og bilde 180 kB). **[kjørt]** i Chromium: 5 sider, 0,6 MB.
  Lavere kvalitet sparte bare 2 til 15 % i WKWebView.
- **Grenser:** høyst 100 sider og 40 MB, med feilkoden `export.pdfTooLarge`. Grensene eies av motoren;
  `pageImages.ts` sjekker de samme tallene før sidene tegnes og etter hvert bilde, så en for lang
  besvarelse stoppes med en gang i stedet for etter at alle sidene er tegnet (E87 (1); en test i
  `render/export.rs` holder tallene like). Et bilde som ikke er en hel JPEG (rammehode, bildedata og
  slutt), gir `export.badPageImage` (E87 (2)). En side som ikke lot seg tegne (et lerret uten annet enn
  bakgrunnen), eller der et bilde eller lerret med innhold på siden står tomt på sidebildet (E87 (3)),
  stopper hele eksporten med `export.blankPage`. **[kjørt]** i WKWebView: kaster `drawImage`,
  kommer meldingen og ingen fil. 40 MB nås ved rundt 65 tette sider i WebKit, altså før
  sidegrensen.
- **WebKit:** biblioteket tegner siden én gang til per innebygd bilde og lot en grå linje stå øverst;
  den øverste pikselraden males hvit.
- **Prøvd** **[kjørt]**: WKWebView med `window.SafeExamBrowser`, hele veien fra «Eksporter PDF …»
  til filen siden gir til nedlasting (fanget i siden, ikke skrevet til disk): brøk og rot (KaTeX
  MathML), graffigur, PNG fra Python og æ, ø og å kom med, canvas ble ikke «tainted», og CSP ga ingen
  brudd. **[kjørt]** i Chromium: mørkt og lyst tema gir byte-like sidebilder. `e2e/web.test.mjs` prøver det samme i Chromium med nedlasting til disk. SEB-merket er
  testbryteren; koden har ingen egen.
- **Sidebildet er tro mot siden (F2, 2026-12-19):** i ekte SEB 3.7.2 sto nevneren i inntastingen
  nesten oppå telleren i svaret, og variablene i tekstsvar sto rett. Ingen av delene kom fra
  `modern-screenshot`; begge var feil i selve siden. **[kjørt]** i WKWebView: `.d-in` og `.d-out` var like høye på
  besvarelsesflaten og i utskriftskopien (37,0 og 41,9 px), og flaten hadde samme kollisjon.
  Årsaken **[kode]** er at MathML-boksen i WebKit slutter der blekket slutter, og at en formel som
  er høyere enn linja, selv bestemmer linjehøyden: inntasting og svar sto kant i kant. Derfor har
  formlene i rader og tekstsvar 0.2 em luft over og under (`padding-block` i `delivery.css`,
  forslag fra implementereren). Linja blir høyere bare der formelen med luften er høyere enn linja:
  **[kjørt]** i WKWebView ble en rad med `Løs(x^2 = 2; x)` 3 til 4 px høyere i inntasting og svar,
  og et tekstsvar på fem linjer med `x^2` og `x_1^2` 0,7 px høyere. Sidene får derfor litt færre rader.
  Kursiven manglet fordi regelen for `mi.d-variable` bare gjaldt `.d-math`, mens `fitWidth` også
  setter klassen i `.ta-math`; regelen må dekke begge. **[kjørt]** i WKWebView-sidebildet (192 dpi): mellom «4» og «11» i
  `2/3+1/4` var det før 0 blanke pikselrader og etter 14, og mellom «3» og «4√2» i
  `sqrt(2)/3 + 2^(1/2)` før 3 og etter 17.
  `e2e/besvarelse-pdf.test.mjs` måler avstanden og kursiven i Chromium.
- **Ikke prøvd:** minnet canvas får på iPad, og 3D-figur i besvarelsen gjennom denne veien. I ekte SEB
  på macOS er PDF-en av sidebilder lastet ned (se «Prøvd i ekte SEB»).

**Hva som virker, og hva det krever:**

| Funksjon | Krav | Merke |
|---|---|---|
| CAS, grafikk, 3D, regneark, Python | Serveren sender COOP og COEP (Python og avbryt) | [kjørt] i WKWebView bare CAS; resten ikke prøvd |
| Lagre og eksport (nedlasting) | `allowDownUploads` og `allowDownloads` (begge `YES` som standard). Filen går til `downloadDirectoryOSX` (`~/Downloads`); på iOS til appens dokumentmappe | [kode], ikke prøvd |
| Åpne og importere, macOS | `allowDownUploads` = `YES`, `allowUploads` = `YES` (standard `NO`), `allowOpenAndSavePanel` = `YES` (standard `NO`). La `chooseFileToUploadPolicy` være standard (brukeren velger). Uten dem får eleven SEBs eget varsel | [kode] |
| Åpne og importere, iOS | `allowDownUploads` = `YES`, `allowUploadsiOS` = `YES` (standard `NO`) | [kode] |
| Omlasting | `browserWindowAllowReload` (`YES` som standard) | [kode] |
| Nedlasting med URL-filter | `URLFilterEnable` er `NO` som standard. Med filteret på stoppes adresser som ikke er tillatt, trolig også nedlastingens `blob:` | [kode], ikke prøvd |
| Moderne WebView | `browserWindowWebView` = `3` (ForceModern). Standard på macOS er `2`, som med `sendBrowserExamKey` = `YES` kan gi den gamle WebView-en | [kode] |
| Høyreklikk | Sperret på macOS (`enableRightMouseMac` = `NO`); `YES` slår det på | [kode] |
| Utklippstavle | Privat i SEB (`enablePrivateClipboard` = `YES`): tekst kan ikke limes inn utenfra | [kode] |

**Virker ikke:** utskrift på papir. PDF-en av besvarelsen og «Eksporter grafikk» som PDF er
nedlastinger motoren lager, og går samme vei som annen eksport.

**Anbefalte innstillinger for den som setter opp eksamen:**

```
browserWindowWebView            3     (ForceModern)
allowDownUploads                YES
allowDownloads                  YES
allowUploads                    YES   (macOS)
allowUploadsiOS                 YES   (iOS)
allowOpenAndSavePanel           YES   (macOS)
useTemporaryDownUploadDirectory NO    (standard; en midlertidig mappe slettes av SEB, med besvarelsen)
browserWindowAllowReload        YES
URLFilterEnable                 NO    (eller prøv nedlasting med filteret før eksamen)
```

**Mellom to elever** på samme maskin eller konto:

- Avslutt SEB (eller start en ny økt): i samme kjørende økt gir Reload og «Back to Start» den forrige
  elevens arbeid.
- Samle inn besvarelsene og fjern dem fra den delte kontoen. Å avslutte SEB sletter ikke nedlastede
  filer (`resetAllCookiesWithCompletionHandler` i `SEBBrowserController.m`; et opptatt navn får et
  tall, `SEBAbstractModernWebView.swift`) **[kode]**, så med innstillingene over kan neste elev åpne
  forrige elevs `.setika`-fil fra samme nedlastingsmappe. Går ikke det, må elevene ha hver sin konto
  eller sitt eget lagringsområde.

Prøv hele løypa (skriv, Lagre, Åpne, Reload) i den oppsatte SEB-en før elevene får den.

**Ikke prøvd:** det som står under «Prøvd i ekte SEB» (AAC-modus, låst appbytte, iOS, 3D, Python og
diagram); Windows-SEB (en annen motor, ikke i dette kildetreet); hva SEB gjør når WebKit-prosessen til
siden krasjer.

## Virker ikke

- **Ingen datamappe:** nylige filer og sikkerhetskopi på disk finnes ikke. Dokumentet, appvalg
  og verktøybibliotek huskes bare per fane (se «Lagring per fane»), og slettes når fanen lukkes.
- **Uten File System Access (Firefox, Safari) gir Lagre alltid en ny nedlasting.** Navnet brukeren
  gir i nettleserens lagringsdialog, når ikke appen, så tittelen blir «Uten navn» etter første
  lagring. I Chromium lagres det til filen eleven velger (over).
- **Nylige filer** vises ikke.
- **Etter en panic** starter motoren på nytt fra en kopi tatt 300 ms etter siste endring av
  innholdet, «ulagret», valgt oppgave, appvalgene, verktøybiblioteket eller visningen (utsnitt,
  kamera, paneler). Angrehistorikken og endringer i de siste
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
  selv om den står i panelet ([#24](https://github.com/atseland/Setika/issues/24)). Stopper motoren under selve hentingen, prøves det én gang til, og så ikke mer (ellers
  kunne det gått i ring). Kall med oppgave-id er merket med oppgavelisten grensesnittet hadde da de
  ble lagt i kø; hører den til en tidligere motor, avvises kallet med «Oppgaven ble byttet».
  `web.test.mjs` prøver omstarten ved å la workeren melde `crashed`, både uten kall underveis og
  midt i et kall (to ganger innen to sekunder); en ekte panic er ikke prøvd: release-bygget har
  ingen kommando som gir panic, og ingen inntasting som ga stack overflow ble funnet.
- **Kopien kan ikke bygges opp igjen (E36 (2), R2-WEB L5-C-6):** kan den nye motoren ikke bygge dokumentet fra kopien, starter den tom, og kopien den ikke fikk bygget opp, beholdes for seg (`rescued` i `ui/src/web/engine.ts`; den tomme motorens egne kopier erstatter `latest`, ikke denne). Eleven får dialogen «Dokumentet kunne ikke hentes tilbake» (`RescueDialog`) med «Last ned kopien» (en `.setika`-fil, `Setika-kopi.setika`) og «Forkast kopien». Dialogen kan ikke lukkes med Esc; etter «Last ned kopien» spør dialogen «Ble filen lagret?», for siden får ikke vite om nettleserens lagring ble avbrutt. Bare «Ja, filen er lagret» og «Forkast kopien» forkaster kopien; «Nei» og Esc beholder den. Filen er det motoren ikke fikk lest, så dialogen lover ikke at den kan åpnes igjen. Er det innstillingene som er ødelagt og dokumentet gyldig, åpnes filen (prøvd i `web.test.mjs`). Til eleven har valgt, spør nettleseren ved lukking (`webDirty`). Er det alt en kopi som ventet, står den eldste. Kopien ligger i IndexedDB under fanens id (`<id>/rescue`) og overlever omlasting og krasj; ved neste start tilbys den i samme dialog. Prøvd i `web.test.mjs` med en ødelagt kopi og med en gyldig kopi med ødelagte innstillinger, begge lagt inn av testen; ikke med en ekte kopi motoren selv har laget (ingen kjent utløser).
- **Kopien kan mangle:** lar dokumentet seg ikke lagre (f.eks. over filgrensen på 32 MiB), regner
  motoren videre, og eleven får én melding om at kopien ikke kan tas, med motorens grunn. Den forrige
  kopien står til en ny lykkes. Ikke prøvd i e2e (krever et dokument over grensen).
- Eksamensmodus og Python-selvtesten finnes bare i appen; webappen har en eksamensprofil
  ([eksamensmodus.md](eksamensmodus.md)).
- **Safari på Mac tar ⌘O selv** og gir aldri tasten til siden (⌘S, ⌘E og ⌘P kommer fram). Menyen viser derfor ikke ⌘O der; Åpne i menyen virker. Prøvd for hånd i Safari 27.2 (2026-12-28): lagring med ⌘S og «Ble filen lagret?», spørsmålet om ulagrede endringer før Åpne, og Safaris filvelger, som bare lar eleven velge filer appen leser. Kjøringene i ekte Firefox og Safari står i «Ekte Safari og Firefox» i [TESTING.md](TESTING.md).

## Målinger (2026-12-13, størrelsene 2026-12-29)

| | |
|---|---|
| `engine/setika_web_bg.wasm` | 18,0 MB (6,3 MB med gzip -9) |
| `engine/setika_web.js` (lim fra wasm-bindgen) | 16 kB |
| Hele `dist-web/` | 91 MB, av det Pyodide 54 MB (lastes bare når Python åpnes) |
| Bygging av motoren (`--profile web`, LTO, varm cache) | ca. 35–50 s |
| Første CAS-svar (`Løs(x^2-2=0)`) fra siden åpnes | 139–164 ms (lokal server, headless Chromium, ny nettleser hver gang) |
| Vanlig CAS-rad etterpå | 1–15 ms |

Over nett kommer nedlastingen av wasm-fila i tillegg; den er ikke målt.
