# Klager: workspace, skolecas-doc, -sheet, -web og src-tauri

Omfang målt: doc 3356 linjer (inkl. tester), sheet 4823, web 272, src-tauri 2535. Hele workspacet ca. 159 000 linjer; api alene 61 449 (39 %), geo 34 139, cas 31 190.
Helhetsinntrykk: doc, sheet og web er rene og lite duplisert. Det meste av gevinsten ligger i workspace-formen (api er en sekk, geo eier regnearket) og i skallkoden i src-tauri. Ingen av funnene er akutte.

## Funn (rangert etter gevinst for vedlikehold)

**F1 (H) [kode] `skolecas-api` er en sekk, og avhengighetene viser det.**
`crates/skolecas-api/Cargo.toml` + src/ (61 449 linjer, 70+ filer). Cratet er beskrevet som «DTO-er og fasade», men eier også `Host` og rpc, rasteriseringen og eksporten (`raster.rs` 369, `svg.rs` 459, `draw.rs` 860, `export.rs` 262, `python_graphics.rs` 459, `a11y.rs` 712, `animate/` 427, til sammen ca. 3 500 linjer) og drar inn tiny-skia, gif, ttf-parser, epaint_default_fonts (med emoji-skrifter), lopdf og crc32fast. Alt kompileres også inn i wasm-bygget (`skolecas-web` → api).
Forslag: skill ut `skolecas-render` (tegneliste → SVG/PNG/GIF/PDF, og skriftavhengighetene) og eventuelt DTO-ene. Forbehold: `draw.rs` bruker DTO-typer fra api, så det krever først en liten DTO-crate eller at render tar egne typer. Ikke sjekt hvor mye som faktisk må flyttes (api er andres område).
Gevinst: api-endringer rekompilerer ikke bildestakken, og avhengighetslista forklarer seg selv. Brukerens egen flaskehals er byggetid og diskplass (CLAUDE.md, «Diskplass»).

**F2 (M) [kode] `FileChooser` har 9 metoder som i praksis er én metode med en enum.**
`crates/skolecas-api/src/rpc.rs:19-51` (trait med 6 default-metoder som peker tilbake på `open_path`/`save_path`), `crates/skolecas-api/src/exam_policy.rs:137-141` (en tredje impl som overstyrer), `src-tauri/src/lib.rs:154-186` (Dialogs: 9 en-linjers metoder), `crates/skolecas-web/src/engine.rs:28-36`. 30 treff på de seks ekstra navnene i api. Hver ny filtype gir ny metode i tre impls og i filtertabellen `src-tauri/src/policy.rs`.
Forslag: `enum FileKind { Document, Tools, Csv, Python, Other }` og `fn open(&self, kind) -> Option<PathBuf>` / `fn save(&self, kind, dir: Option<&Path>, suggested)`. Filtrene (`policy.rs`) velges da på `kind` og ikke på filendelsen i det foreslåtte navnet (15 endelser i `filter()`, med test som speiler tabellen).
Gevinst: ca. 60 linjer vekk, én plass å endre for ny filtype, eksamensimplen blir ett `match`.

**F3 (M) [kode] Doble `invoke_handler`-lister kan komme ut av takt.**
`src-tauri/src/lib.rs:~641-678`: 12 kommandonavn står to ganger, i selftest- og vanlig variant, og skiller seg bare på tre `selftest_*` og en cfg-linje. Glemmes en kommando i den ene, feiler den først ved kjøring i den ene modusen (e2e-app dekker ikke produksjonsmodus uten env-variabelen).
Forslag: registrer alle kommandoene i én liste, og la `selftest_*`-kommandoene returnere tom feil når `!selftest::enabled()`. Eller en liten `macro_rules!` for fellesdelen.
Gevinst: ca. 18 linjer, ingen drift. Merk: `SKOLECAS_SELFTEST=1` leses også i utsendte bygg (`selftest.rs:19`); kommandoene (`selftest_report` kaller `app.exit`) er da nåbare fra en slik prosess. Ikke vurdert som risiko her siden det krever kontroll over miljøet, men lista over er en grunn til å samle dem.

**F4 (M) [kode] Motorkøen ligger i src-tauri, men er skrevet for å ikke kjenne Tauri.**
`src-tauri/src/engine.rs` (284 linjer, hvorav 130 tester) og `coalesce.rs` (172) sier selv «Løkken kjenner verken appen eller vinduet». Likevel bor de i Tauri-cratet, så testene av kø, panic og sammenslåing bygger og linker hele Tauri/WebKit (tung avhengighetsgraf). `coalesce.rs` bruker bare `skolecas_api::contract`-konstanter.
Forslag: flytt `engine.rs` (uten `Observed`-bindingen til skallet) og `coalesce.rs` til `skolecas_api::queue` eller en liten crate. Webappen trenger ikke køen i dag (worker er enkelttrådet), så dette er først og fremst for byggetid og testhastighet, ikke for deling.
Gevinst: `cargo nextest -p skolecas-api` dekker køtestene uten Tauri-bygg; src-tauri blir ca. 450 linjer tynnere. Ikke målt hvor mye lenking sparer.

**F5 (M) [kode] `geo` eier regnearket og 3D, og api når sheet bare gjennom en re-eksport.**
`crates/skolecas-geo/src/lib.rs:108` (`pub use skolecas_sheet as spreadsheet;`), `crates/skolecas-api/Cargo.toml` (ingen direkte `skolecas-sheet`), 29 bruk av `spreadsheet` i api/src. ARCHITECTURE.md:73 sier det rett ut («Regnearket når api gjennom geo»), og cratet kalles «Geometrikjerne» i `geo/Cargo.toml` mens det er hele objektmodellen. Avhengigheten er ekte (geo/src/sheet.rs bruker `Sheet`, `SheetPatch`, `strongly_connected`), men re-eksporten skjuler at api avhenger av sheet, og crate-navnet lyver om ansvaret.
Forslag (minimum): la api ha `skolecas-sheet.workspace = true` og bruk `skolecas_sheet::` direkte; fjern re-eksporten. Større og usikkert: gi geo-cratet nytt navn eller del det i `objects` (modell) og `geo` (konstruksjoner). Det andre er stort og bør vente.
Gevinst: ærlig avhengighetsgraf; minimum-varianten er ca. 30 søk/erstatt og en linje i Cargo.toml.

**F6 (M) [kode] To svar-formater og tre småhjelpere er kopiert mellom Tauri og web.**
- `src-tauri/src/lib.rs:263-265` `foreign()` og `crates/skolecas-web/src/engine.rs:62-64` `raw()` er samme funksjon (`msg!("raw", text = …).into()`).
- Svarkonvolutten `{ok|error}` finnes som serde-struct `EngineReply` (`src-tauri/src/engine.rs:21-26`) og som `json!({"ok": …})` i `web/engine.rs:66-71`; begge må holde seg lik `ui/src/transport.ts`.
- Skallkommandoer som motoren ikke kjenner (`check_before_closing`, `test_title`) er fanget opp separat i web (`engine.rs:94-100`) og som Tauri-kommandoer (`lib.rs:373`).
Forslag: `skolecas_api::rpc::{raw_error(impl Display) -> ErrorDto, Reply}` med `Serialize`, brukt av begge. Skallkommandonavnene som konstanter i `contract.rs`.
Gevinst: liten i linjer (ca. 25), men fjerner to formater som må være like for at frontend skal virke.

**F7 (L) [kode] `skolecas-web/src/engine.rs` bygger JS-objekter for hånd, fire ganger.**
`engine.rs:128-131` (call_file), `engine.rs:179-188` (snapshot): 9 `Reflect::set(&obj, &"…".into(), …)?` med strengnøkler som må stemme med `ui/src/web/engine.worker.ts`. Nøkkelnavnene (`reply`, `files`, `document`, `settings`, `dirty`, `active`, `error`, `name`, `bytes`) er magiske strenger uten kompilatorsjekk.
Forslag: `serde-wasm-bindgen` med en `#[derive(Serialize)]`-struct per svar (bytes via `serde_bytes`), eller `#[wasm_bindgen(getter_with_clone)] struct`. Strukturen kan da brukes til å generere TS-typen i `ui/src/generated/` slik de andre kontraktene gjør (se `skolecas-api/tests/contract`).
Gevinst: ca. 25 linjer, og kontrakten Rust↔worker får samme vern som resten. Ny avhengighet (liten), så si fra først.

**F8 (L) [kode] Delte avhengighetsversjoner står i flere Cargo.toml.**
`web-time = "1.1.0"` i 4 crates (cas, geo, doc, api) med identisk kommentar; `zip = { version = "9", … }` med identiske features i doc og api (dev); `serde_json` er både dep og dev-dep i `skolecas-expr/Cargo.toml`; `skolecas-sheet` og `skolecas-space` mangler `description` (de åtte andre har den). `workspace.dependencies` har allerede serde, num-* osv., så mønsteret finnes.
Forslag: `web-time` og `zip` inn i `[workspace.dependencies]`; fjern dev-dublett i expr.
Gevinst: 5 minutter, én versjonsstreng per bibliotek (web-time er knyttet til wasm-bygget, så ett sted å bumpe er verdt det).

**F9 (L) [kode] `skolecas-doc` kjenner uttrykkstreet, mot egen beskrivelse, og har eksport som ikke hører til modellen.**
`crates/skolecas-doc/src/lib.rs:1-3` sier «Denne craten kjenner derfor verken uttrykkstreet, geometrikjernen eller CAS-motoren», men `export.rs:79-81` kaller `skolecas_expr::parse` og matcher `Expr::List`/`Expr::Equation`. ARCHITECTURE.md:70 sier «doc bruker expr til feilmeldingene» ([docs]; koden gjør mer). `export.rs` (136 linjer; `export_cas_rows_markdown` er 61 linjer med en 9-armet `CasMode`→`msg!`-match) er presentasjonslogikk som `skolecas-api/src/export.rs` allerede wrapper (`export_csv` kaller `export_objects_csv`).
Forslag: flytt `export.rs` til `skolecas-api/src/export.rs`; da kan doc droppe parse-bruken og doc-kommentaren blir sann. Alternativt rett kommentar og arkitekturteksten.
Gevinst: ærlig lagdeling, doc kan stå alene (viktig hvis filformatet noen gang skal leses av et eget verktøy).

**F10 (L) [kode] Filsystem-shimen for webappen bor i dokumentcrate-et.**
`crates/skolecas-doc/src/web_files.rs` (89 linjer, `thread_local`-virtuelt filsystem i wasm, `read_up_to` utenfor wasm) og `file.rs` (3 `cfg(wasm32)`). api bruker det som et generelt filbibliotek: `appdata.rs:86` (`write_atomic`), `custom_tools.rs:715`, `python.rs:106`, `sheet/files.rs:98` (`read_up_to`). Det er «filer», ikke «dokument».
Forslag: egen liten modul/crate `skolecas-io` (read_up_to, write_atomic, web::put/take_written, remove_stale_temp_files). Ikke gjør det alene: gevinsten er først stor når F1/F9 også gjøres.
Gevinst: doc blir ren modell og serialisering; wasm-kontakten samles ett sted.

**F11 (L) [kode] To ulike typer heter `Language`.**
`crates/skolecas-doc/src/model.rs:656` (Nb/Nn/En, UI-språket) og `crates/skolecas-expr/src/commands.rs:26` (Norwegian/English/Both/Alternative, hvilket språk en kommandoskrivemåte hører til). api importerer begge (`regression.rs:97`, `commands_help/tests.rs:868`) og må kvalifisere stiene.
Forslag: døp om expr-varianten til `Spelling` (eller `NameLanguage`). Gevinst: mindre forveksling; mekanisk, ca. 10 treff.

**F12 (L) [kode] `lib.rs` i src-tauri: `run()` er 113 linjer og blander oppsett, state og vinduslogikk.**
`src-tauri/src/lib.rs:577-690` (run), hele filen 802 linjer, hvorav lukkelogikken (`on_close`, `closing`, `hold_open`, `may_quit`, `last_backup`, `OnClose`, `CloseRequest`, lib.rs:358-460) er en egen funksjonsgruppe som allerede har tester. Ni `cfg(feature = "e2e-webdriver")`/`cfg(debug_assertions)` ligger spredt (13 totalt i src/*.rs).
Forslag: flytt lukkingen til `close.rs` og AppState/Dialogs til `state.rs`; da blir lib.rs ca. 350 linjer og `run()` består av `setup()` og `handlers()`. Ren omorganisering, ingen atferdsendring.
Gevinst: lettere å finne rundt eksamens- og avslutningslogikken som er sikkerhetsrelevant (eksamensmodus).

**F13 (L) [kode] `state()` i web hasher alle appvalg ved hvert kall.**
`crates/skolecas-web/src/engine.rs:211-224`: `serde_json::to_string(&host.app_settings())` + `DefaultHasher` for å se om noe er endret; kalles fra `engine.worker.ts:66,119` (etter hvert kall). Verdien er et skjørt kontrollsum-triks (`unwrap_or_default` ved feil gir tom streng og skjuler endringer).
Forslag: en `settings_revision`-teller i `Host` ved siden av `document_revision()`. Gevinst: enklere og billigere; ikke målt hvor ofte/hvor dyrt (innstillingene er små, så sannsynligvis ubetydelig i ytelse, mest en robusthetsgevinst).

**F14 (L) [kode] Sheet/doc: ingen alvorlige funn. Verdt å vite.**
`crates/skolecas-sheet` (4 823 linjer, hvorav tester 1 000) er pent delt: `scan.rs`/`refs.rs`/`patch.rs`/`edit.rs`/`aggregate.rs`/`statistics.rs` har tydelig eier og ingen duplisert logikk jeg fant. Eneste kandidater: `csv.rs:23-50` håndskrevet CSV-lesing (`detect_delimiter`, `records`, ca. 100 linjer) der `csv`-cratet finnes (men med 1252-fallback og egne feilmeldinger og wasm; liten gevinst, ikke anbefalt uten at feil dukker opp), og `scan.rs:114` `scan()` på 83 linjer (lang, men en sammenhengende tokenizer). `skolecas-doc/src/recovery.rs:200-215` har egen PID-sjekk per plattform med `rustix` og `windows-sys` (to plattformsavhengigheter for én bool; liten og avgrenset).

## Allerede kjent (kjent)
Jeg fant ingen av funnene over i `docs/gjenstar.md` (175 linjer) eller `docs/review/2026-12-*` ved raskt søk på sheet/selftest/FileChooser/invoke_handler/Language. `lint-kartlegging.md` (S13) dekker bare clippy-regler. (kjent): `#![warn(unwrap_used, expect_used)]` gjentatt i alle 9 `lib.rs` er bevisst valgt, begrunnet i `Cargo.toml:63-65`; ikke et funn.

## Ikke undersøkt / ikke verifisert
- Ikke kjørt noe bygg, ingen `cargo tree`/`cargo udeps`. Ubrukte avhengigheter er sjekket med grep på crate-navn i `src/` (ingen ubrukte funnet i doc, sheet, space, num, geo, web); `rustix`, `windows-sys`, `objc2*`, `webview2-com` er bare sjekket for at de brukes i `recovery.rs`/`pdf.rs`/`quit_macos.rs`, ikke versjonsriktighet (Cargo.toml hevder «samme som wry»).
- `src-tauri/src/pdf.rs` (307), `menu.rs`, `window_fit.rs`, `launch.rs`, `exam.rs`: bare overflatelest (funksjonslister), ikke gjennomgått linje for linje; plattformskode (macOS/Windows-grener) er ikke prøvd av meg.
- F1 og F4: størrelsen på avhengighetskuttet (hva api-DTO-ene faktisk drar med seg inn i et render-crate, og byggetidsgevinst) er ikke målt.
- F5: ikke undersøkt om geo kan deles; bare at re-eksporten kan fjernes.
- F13: ikke målt kostnad; ikke sjekt hvor ofte `state()` kalles i praksis.
- Innholdet i api, cas, expr, num, geo, space og ui er ikke vurdert (andre agenter).
- `docs/ARCHITECTURE.md`: lest «Cargo-workspace», «Skallet» og avhengighetsretning (linje 30-75, 749-774); resten ikke. ARCHITECTURE.md:70 (`expr ← doc` «bruker expr til feilmeldingene») er [docs] og stemmer ikke helt med koden (F9).
