# Klager på ui/src (TypeScript/Solid)

Omfang: `ui/src` uten `generated/`. Målt 2026-12-14 på `main` 43efa3fa. Totalt 34 012 linjer: 59 løse filer rett i `ui/src` (6 721 linjer), 110 filer i `components/` (21 176 linjer), resten i `python/`, `space/`, `graphics/`, `web/`, `cas/`, `selftest/`, `i18n/`.

Merking: [kode] = sett i koden (grep, wc, egne skript i scratchpad), [docs] = bare fra docs. «(kjent)» = står allerede i `docs/gjenstar.md` eller `docs/review/`.

Helhetsinntrykk, så funnene ikke virker verre enn de er:
- Typene er strenge. Null `any`, null `@ts-ignore`, 5 `as unknown as`, 3 `!`-påstander [kode].
- «ui er kun visning» holder stort sett. Jeg fant ingen regnelogikk, bare to grensetilfeller (F11, F13).
- Lint-kartleggingen (S13) har tatt de fleste Solid 2-mønstrene. Funnene under er det lint ikke fanger: struktur, duplisering og feller i kontrakten.

## Funn (rangert etter gevinst for vedlikehold)

### F1 [H] Kontrakten til motoren er bare delvis typet: kommandonavnet er sjekket, nyttelast og svar er håndskrevet [kode]
- Sted: `transport.ts:249` (`call<T>(command: Command, args: object)`). 172 `call<...>`-steder: `api.ts` (ca. 60), `sheet.ts`, `probability.ts`, `regression.ts`, `answers.ts`, `a11y.ts`, `prefsApi.ts`, `customToolsApi.ts` og flere.
- Problem: `Command` er generert (`generated/contract.ts`), men hver kaller skriver selv returtypen (`call<boolean>("delete_object", …)`) og nyttelasten (`{ id, text }`). Rust kan endre et feltnavn eller en returtype uten at `tsc` merker det. Argumentene er `object`. `a11y.ts:32` har dessuten `toolPick<T>` der kalleren velger returtype (`tools.ts` sender `ToolResult`) uten at noe sjekker det.
- Forslag: la `skolecas-api::contract` også generere et `Commands`-kart, `{ eval_input: { args: {...}; reply: InputResult } }`, og la `call` være `call<C extends keyof Commands>(c, args: Commands[C]["args"]): Promise<Commands[C]["reply"]>`. De 172 `call<T>`-stedene mister `<T>`, og de manuelle `{ id, text }`-objektene får sjekk. Dette er en endring i Rust-generatoren og en mekanisk omskriving i ui, så andre agenter må med.
- Gevinst: fjerner en hel feilklasse (drift mellom Rust og ui som e2e må fange). Kodemengden blir omtrent lik, men `<T>`-annotasjonene og rene gjennomsendinger forsvinner. `api.ts` kan bli ca. 40 linjer kortere.

### F2 [H] To kopier av «utkast, utsatt sending, bekreftet, avvist»-maskineriet: `answers.ts` og `delivery.ts` [kode]
- Sted: `answers.ts:48-249` (utkast per felt) og `delivery.ts:33-125` (topptekst). Begge har:
  - `SEND_MS = 400`
  - `timer`/`sending`/`failed`/`confirmed`
  - `flush*`
  - `onPendingEdits`, `onUnsentEdits` og `onNewDocument`
  - nøyaktig samme `oxlint-disable ... timer kan være satt på nytt under await`
  - samme `if (draft === sent && !timer) clear`-sluttsjekk
- Problem: feilrettinger i denne logikken må gjøres to ganger. Koden sier selv at «å miste elevens svartekst er den verste feilen». `RegressionPanel.tsx` (3 `clearTimeout`), `CasController.ts` og `prefs.ts` har lignende, men enklere tidtakere.
- Forslag: én `createDraftChannel<K, V>({ send, delayMs, onConfirmed })` i for eksempel `drafts.ts`, med nøkkel for flere felt og en enkelt nøkkel for toppteksten. `answers.ts` og `delivery.ts` blir tynne.
- Gevinst: ca. 120 duplisert linje blir ca. 50 delt. Viktigere er at den mest datatapsfølsomme logikken i ui får én implementasjon og én testflate.
- Merk: `moveDrafts` (webappens nye motor) hører bare til svarene og blir værende der.

### F3 [H] Fire til fem kopier av popup-menyen (knapp + panel + klikk utenfor + Escape + fokus + aria) [kode]
- Sted:
  - `components/PythonFileMenu.tsx:30-45`
  - `components/PythonViewMenu.tsx:85-100`
  - `components/ViewMenu.tsx:140-160`
  - `components/ContextMenu.tsx:55-100`
  - `components/FileMenu.tsx` (egen variant)
- Problem: `outside`-funksjonen er identisk bokstav for bokstav i Python-menyene. De fire har litt ulike valg (capture-fase, Escape-håndtering, `aria-haspopup`), og slike forskjeller blir feil over tid. `Dialog.tsx` finnes allerede som felles dialog (18 bruk), men menyer har ingen tilsvarende.
- Forslag: `createPopup({ button, panel })` (eller en `<PopupButton>`-komponent) som eier `open`, `outside`, Escape, `queueMicrotask`-fokus og `aria-expanded`/`aria-controls`/`createUniqueId`. Menyene leverer bare innholdet.
- Gevinst: ca. 4 × 25 = 100 linjer blir ca. 40. Tilgjengelighetsoppførselen (fokus, Escape, aria) blir lik overalt, noe som er viktig i et skoleprodukt med UU-krav.
- Tilsvarende: `Splitter.tsx` (75) og `PythonSplitter.tsx` (82) er to tastatur- og pekerdelelinjer med samme `clamp`/`STEP`/piltast-tabell. Slå dem sammen med `min/max/step` som props (L, ca. 70 linjer).

### F4 [H] `components/` er blandet med ikke-komponenter, og «store komponenter» er egentlig kontrollere i én funksjon [kode]
- Ikke-komponenter i `components/` (ca. 2 700 linjer unntatt JSON):
  - `pythonCompletion.ts`, `pythonLint.ts`, `pythonErrors.ts`, `pythonHelp.ts`, `pythonImports.ts`, `pythonModules.ts`, `pythonSettings.ts` (ca. 830 linjer) og to JSON (2 240 linjer), mens `ui/src/python/` finnes
  - `sheetClipboard.ts`, `sheetEditing.ts`, `sheetKeyboard.ts`, `sheetPointer.ts`, `sheetViewport.ts` (765 linjer), mens `ui/src/sheet.ts` ligger utenfor
  - `CasController.ts` (805), `CasTools.ts`, `CasRowObject.ts`
- Lange enkeltfunksjoner (komponentkropper, målt fra `export default function` til slutten):

| Fil | Kropp |
|---|---|
| `CasController.ts:223` (`createCasController`) | 583 linjer, 12+ signaler, køer, tidtakere |
| `PythonPanel.tsx:56` | 590 linjer, 20 `createSignal` |
| `RegressionPanel.tsx:130` | 575 linjer |
| `ProbabilityDistribution.tsx:61` | 550 linjer |
| `CalculatorPanel.tsx:89` | 510 linjer |
| `PythonFigure.tsx:113` (`ReadableSvg`) | 370 linjer |

- Forslag:
  1. Flytt python*-hjelperne til `python/editor/` (eller `python/`) og sheet*-hjelperne til `sheet/`. Bare importstier endres.
  2. Del de seks langkroppene i en tilstand-/kontrollerfil og en ren JSX-komponent, slik `CasController` allerede gjør delvis. `PythonPanel` har 20 signaler som naturlig faller i grupper: filhåndtering, visning og kjøring.
- Gevinst: ingen færre linjer, men en fil er ikke lenger et ansvar på 500 linjer med blandet tilstand. Det er den største terskelen for en ny utvikler.

### F5 [M] Tre mønstre for «API + tilstand + typer» i stedet for ett [kode]
- Mønster A: egen `*Api.ts` (`animationApi`, `conicApi`, `dynamicsApi`, `helpApi`, `customToolsApi`, `spaceApi`, `tableApi`, `prefsApi`; 8 filer, 261 linjer).
- Mønster B: API-objekt inne i tilstandsfilen (`sheet.ts`, `probability.ts`, `regression.ts`, `answers.ts`, `delivery.ts`, `a11y.ts`).
- Mønster C: rå `call(...)` i `state.ts:260` (`task_list`), `answers.ts` (`answer_set`), `delivery.ts` (`export_pdf`), `files.ts`. De omgår `api`/`xApi` (ca. 25 steder utenfor `*Api.ts`/`api.ts` ved grep).
- `tableApi.ts` er både API og tilstand (4 signaler). `dynamicsApi.ts` samler spor, protokoll og perspektiver under et navn som ikke sier hva det er. `prefsApi.ts` inneholder eksport, eksamensmodus og glider-flytting, ikke bare innstillinger.
- Forslag: mappe `ui/src/backend/` med én fil per Rust-modul, med samme navn som i `crates/skolecas-api/src/*.rs` (`sheet.rs` → `backend/sheet.ts`). Tilstand ligger i egen fil. Etter F1 blir mye av dette overflødig.
- Gevinst: forutsigbart «hvor ligger kallet til `export_svg`». Rydder i stedet for å fjerne linjer.

### F6 [M] Type-re-eksportene og importlistene dobler `*Api.ts` og delvis tilstandsfilene [kode]
- Sted: `api.ts:1-90` (ca. 90 av 175 linjer er `import type {…}` og et identisk `export type {…}`), `prefsApi.ts` (ca. 45 av 77), `customToolsApi.ts` (3 `import type` + 2 `export type` over 24 linjer), `probability.ts:1-60`, `sheet.ts`, `regression.ts`, `helpApi.ts`, `spaceApi.ts`, `tableApi.ts`.
- Problem: samme typenavn står to ganger i hver fil, og 18 `export type {` i tillegg. 41 filer importerer allerede direkte fra `generated/dto`, mens 56 går via `api`. Det er altså to konvensjoner.
- Forslag: importer typer fra `generated/dto` direkte overalt, og fjern re-eksportene. Alternativt `export type * from "./generated/dto"` én gang i `api.ts`.
- Gevinst: ca. 200–250 linjer boilerplate bort. Hver ny DTO slipper tre steder som må endres.

### F7 [M] Sirkulære importer i kjernen: `a11y ↔ layout ↔ prefs ↔ state`, og `CasController ↔ CasRowExtras ↔ CasRowSlider` [kode]
- Metode: SCC-analyse av relative import-setninger som ikke er `import type` (`scratchpad/cyc.py`). Funnet ble ikke bekreftet med et annet verktøy (jf. «Ikke undersøkt»).
- Sted: `state.ts:1` importerer `prefs.refreshSettings`, mens `prefs.ts:10` importerer `state.{fail,holdDrawing,refresh,…}`. `a11y.ts` importerer `state.objects`, og `layout.ts` er med i syklusen.
- Problem: rekkefølgen på modulinitialisering (`createSignal` og `onNewDocument` på toppnivå, 91 signaler) blir avhengig av hvilken fil som lastes først. Det forklarer kommentarer som «ellers en dev-feil i Solid 2» og at `state.ts` starter med importen over kommentaren.
- Forslag: legg `fail`/`refresh`/`change` (transportnære, uten signaler fra prefs/layout) i en liten fil som ikke importerer prefs. Slå på `import/no-cycle` i oxlint (er ikke slått på i `.oxlintrc.json`).
- Gevinst: fjerner en feilkilde ved oppstart og omorganisering. Lint-regelen holder det rent.

### F8 [M] `state.ts` (500 linjer) har fem ansvar [kode]
- Innhold: øyeblikksbildet, flettingen av lister, dra-køene (`latest`, `moving`, `dragSender`, `release`, linje 300–360), feilmeldingen (`fail`), `drawingHeld`-holderen med token, og oppgavefølgingen (`followTasks`/`taskList`/`activeTask`). Pluss en generell `equal`/`kept` (ca. 45 linjer, linje 148–175, kjent og målt i `docs/ytelse.md` som bevisst).
- Forslag: del i `state/snapshot.ts` (reload, showLists, kept), `state/drag.ts` (dragSender, release, latest) og `state/tasks.ts`. Behold `change`/`refresh`/`fail` som fasaden.
- Gevinst: ca. 500 blir tre filer på 150–200. Ikke færre linjer.
- Detalj: `prefs.ts` `setFontSize(size) { setFontSizeSignal(size) }` er en tom omvei.

### F9 [M] To lagringsveier for brukervalg [kode, delvis docs]
- Sted: `choices.ts` (localStorage, 8 valg: språk, tema, mønstre, tastatur, tallknapper, sist brukte hjelp, verktøy, varianter, svarpanel) og `prefs.ts`/`AppSettings` i Rust (skriftstørrelse, app, rammer m.m.).
- Problem: `language` og `theme` finnes begge steder («en buffer som gjelder før motoren har svart», `choices.ts:2-4`). Webappen husker ingenting uansett (V1 i `gjenstar.md`, kjent), og eksamens-/selvtestmodus må overstyre `Storage.prototype` (`selftest/run.ts:24`) for ikke å skrive i innstillingene. «Valg som hører til et dokument, ligger i Rust», men resten er spredt på to steder uten regel for hva som hører hvor.
- Forslag: velg én regel (alle app-valg i `AppSettings`, og localStorage bare som oppstartsbuffer for språk og tema) og flytt de seks andre. Dette er en retning å velge, så det må avgjøres av brukeren (se «Ikke verifisert»).
- Gevinst: fjerner `remembered`/`Format` (ca. 80 linjer) og dobbeltlagringen. Selvtesten slipper monkey-patch av `Storage.prototype`.

### F10 [M] Død kode og unødvendige eksporter [kode]
- Skript over alle eksporter i `ui/src` mot `ui/src`, `e2e`, `unit`, `e2e-app`, `scripts` (`scratchpad/dead.py`) ga 84 eksporter uten bruk andre steder. Av dem er ca. 13 rene typer, og ca. 45 er brukt i egen fil, altså bare unødvendig `export`. Bare navn som står én gang i hele repoet er ekte død kode:
  - `dynamicsApi.ts:30` `perspectiveApi` (tre kall, ingen bruker; Rust har `perspectives.rs`, og `layout.ts:295` har bare `perspective: false`. Dette er et ferdig API uten ui, slik koden står; bekreft om det er planlagt)
  - `components/pythonHelp.ts:103` `pythonHelpEntry`
  - `components/pythonHelp.ts:111` `pythonHelpGroups`
  - `components/PythonRunStrip.tsx:43` `runKeys`
  - `theme.ts:25` `nextTheme`
  - `objectActions.ts:22` `MENU_ICONS`
  - `python/announcer.ts` `Announcer`
  - `web/engine.ts:32` `webCanCancel`
  - `a11y.ts:209` `paletteIndex` og `flushAnswers` er bare eksportert uten behov
- Forslag: slett de åtte ekte, og slå på `knip` eller en tilsvarende regel som sjekker ubrukte eksporter (oxlint har ingen innebygd).
- Gevinst: ca. 80–100 linjer og et mindre API å vedlikeholde.

### F11 [M] LaTeX-parsing i ui: `mathBreak.ts` [kode]
- Sted: `mathBreak.ts:31-85`, brukt i `components/Formula.tsx:72`. 85 linjer med tegn-for-tegn-analyse (`\left`, `\right`, nivå, `|`) for å dele et svar der en linje kan brytes.
- Problem: Rust lager LaTeX-en (`CasRowDto.inputViewLatex` og resultatlinjene) og vet allerede hvor leddene går. ui gjetter strukturen på nytt fra strengen, og beta-runde 1 fant feil i den (`L1-claude.md:203`, «−2 havner på neste linje»; kjent som funn, ikke som strukturproblem). Dette er i praksis den eneste matematiske tolkningen i ui.
- Forslag: la `ResultLine` bære `latexParts: string[]` (delt der uttrykkstreet har øverste nivås relasjon eller +/−), og la `Formula` bare tegne dem. Da kan `mathBreak.ts` slettes.
- Gevinst: 85 linjer og en regex-aktig tolker bort, til fordel for noen få linjer i Rust der trestrukturen finnes. Brudd på «ui er kun visning».

### F12 [L] Overflatevalg og app-sammenligninger er spredt og ikke gjenbrukt [kode]
- `layout.ts:176` har `surfaceOf(on)`, men `a11y.ts:26,37` skriver `view === "graphics3d" ? "space" : "plane"` og `app === "threeD" ? …` selv.
- `app() === "threeD"` står 10 steder utenfor `layout.ts`: `ToolColumn.tsx:103,119`, `SpaceView.tsx:59,261`, `GraphicsView.tsx:80`, `Workspace.tsx:198`, `AllTools.tsx:57`, `geometryTools.ts:76,116`.
- Verktøy-id-er er ren `string` (`layout.ts:92` `tool = createSignal("move")`, `iconFor(id: string)`), og blander tre navnerom: `ToolId`, `"cas:<op>"` (`workTools.ts`) og `PREFIX + navn` for egne verktøy. 26 `as Key`-casts (`t(\`cas.mode.${m}\` as Key)` o.l.) omgår typesjekken av i18n-nøkler.
- Forslag: `type ToolKey = ToolId | \`cas:${Operation}\` | \`custom:${string}\``. Bruk `surfaceOf` overalt. La dynamiske nøkler gå gjennom én typet hjelper (`keyOf("cas.mode", mode)`) i stedet for 26 casts.
- Gevinst: ca. 30–50 linjer og noen få skjulte feil som flytter seg til kompileringstid.

### F13 [L] Duplikat: `Point`, `serial`-bruk og `change`-lignende omvei [kode]
- `Point = [string, string]` er definert to ganger: `tableApi.ts:9` og `regression.ts:25`.
- `tools.ts:25-32` (`forgetPicks`) og `tools.ts:79-83` (`cancel`) gjentar de samme fem `set*`-linjene.
- `customToolsApi.ts` har `import type … from "./generated/dto"` tre ganger i samme fil.
- Håndskrevne tidtakere (`clearTimeout`) i 13 filer (`answers`, `delivery`, `prefs`, `a11y`, `Toasts`, `RegressionPanel` m.fl.). En liten `createDebounced` ville dekke dem sammen med F2.
- Gevinst: ca. 40 linjer, lav risiko.

### F14 [L] Test- og selvtestkode i produksjonsstien [kode]
- `transport.ts:67,174-175` legger `window.__skolecasIdle`, `__skolecasCancel` og `__skolecasRpc` på `window` (14 treff med `e2e`/`__skolecas` i `src`). `selftest/run.ts` (336 linjer) er en del av `ui/src`, men lastes dynamisk bare i selvtestmodus (greit).
- Problem: `__skolecasRpc` og `__skolecasCancel` settes når webmotoren er med (`if (web)`, `transport.ts:171`), altså også i et utsendt webbygg, ikke bare i testbygg. `__skolecasIdle` settes i alt som ikke er Tauri-appen (`:67`). De gir en direkte inngang til alle kommandoer fra konsollen i den elevvendte webappen. Appen (`inApp`) er ikke berørt. Om dette er et reelt problem for webappen er ikke vurdert; kommentaren sier at e2e bruker det.
- Forslag: gate testkrokene på en eksplisitt test-/e2e-modus (`import.meta.env.MODE`), eller flytt dem til en `testHooks.ts` som bare importeres i testbygg.
- Gevinst: liten kodemengde, men en tydelig grense mellom produksjon og test.

### F15 [L] 3D- og 2D-treff delt mellom ui og Rust [kode]
- `graphics/hit.ts` (punkter, glidere, tekstbokser avgjøres i ui med `HIT_RADIUS = 14` og en gjetting av tekstbredden: `item.plain.length * height * 0.55`, linje 33) mens linjer, sirkler og flater avgjøres av Rust (`api.pick`). `space/renderer.ts:643` har egen `pick`.
- Problem: to steder avgjør hva som er «under pekeren», og tekstbredden er en anslått piksel-heuristikk uten måling i `canvas`.
- Gevinst: uklar. Lite å tjene på å flytte, men kommentaren i `hit.ts:1-2` bør være en eksplisitt grense. Tas med for fullstendighetens skyld.

## Ikke undersøkt / ikke verifisert
- Jeg har ikke kjørt noe (ingen bygg, tester, lint eller app). Alle tall er fra grep, `wc` og egne lesende Python-skript i scratchpad: `dead.py` for ubrukte eksporter og `cyc.py` for sykluser. Skriptene leser bare `ui/src`.
- Sirkulærfunnet (F7) bygger på en enkel regex over import-setninger. Dynamiske `import()` og re-eksporter via `export * from` er ikke fulgt; en syklus gjennom dem kan mangle. Bekreft med oxlint `import/no-cycle` eller `madge` før noen refaktorerer.
- Død-kode-listen (F10) regner en eksport som ubrukt når navnet ikke finnes i andre filer under `ui/src`, `e2e`, `unit`, `e2e-app` eller `scripts`. `crates/` og `src-tauri/` er ikke søkt, men der brukes ikke TS-navn. Navn som bare ligger i `.json`, CSS eller dynamiske strenger er ikke vurdert.
- Ikke lest linje for linje: `CasController.ts` (leste bare toppen og funksjonslisten), `CalculatorPanel.tsx`, `ProbabilityChart.tsx`, `space/renderer.ts`, `python/turtleScene.ts`, `python/readableFigure.ts` og alle `*.tsx` utover de nevnte. Størrelsestall i F4 er fra første og siste linje i hovedfunksjonen, ikke fra en nøyaktig målt funksjonslengde.
- CSS (`styles/`, `design/`, 6 700 linjer) og `i18n/*.json` er ikke vurdert.
- Jeg har ikke sjekket om F1 lar seg generere fra dagens `skolecas-api::contract` (Rust-siden er en annen agents område). Anslaget «ca. 40 linjer kortere» er et overslag.
- F9 er et retningsvalg (hvor brukervalg skal bo), ikke en feil. Det er brukerens avgjørelse, og jeg har ikke funnet en dokumentert regel for fordelingen mellom localStorage og `AppSettings`.
- (kjent) i `docs/review/2026-12-11/lint-kartlegging.md`: F1 om effekter, F3 om props i komponentkropp, F4 om `onCleanup`, F5 om Set-metoder. S13 har lukket dem, og jeg har ikke gjentatt dem. `kept`/`equal` i `state.ts` er begrunnet i `docs/ytelse.md` (kjent som bevisst).
- `docs/gjenstar.md` nevner ingen av funnene F1–F15 direkte. V1 (webappen husker ingenting) er relatert til F9 og er kjent.
