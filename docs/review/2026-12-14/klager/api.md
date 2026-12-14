# Klager: crates/skolecas-api (61 449 linjer, målt med wc 2026-12-14)

Merker: [kode] sett i koden, [docs] bare fra docs. Ingen av funnene står i docs/gjenstar.md eller docs/review/ (søkt på cas_rows, splitt/dele opp, handles, TextRow, doc_mode), så ingen er «(kjent)». Unntak under F8.

## Funn (rangert etter gevinst)

**F1 [H] [kode] `cas_rows.rs` er 4771 linjer og `pass()` er 494 linjer.**
- `crates/skolecas-api/src/cas_rows.rs`: `pass` linje 1615 til 2086, `run` 1243 til 1434 (191 linjer). Filen blander minst åtte ting: lesing av en rad (`parse_row`, 608), selve utregningen (`run`/`pass`), gjenbruk og memo (`Reuse`, `Memo`, 2174 til 2800), figurkoblingen (`Groups`, `companions`, `set_shown`, `sync`, 3140 til 3700), omdøping og sletting (`rename_rows`, `removal`, `remove_rows`, 3755 til 4260), «adopt»/`give_rows` (3970 til 4430), sirkel- og kjeglesvar (4597 til 4771) og eksakt måling (`CornerEnv`, `measured_from`, `exact_measure`, 989 til 1230). Testmodulene ligger utenfor (kun 3 `cfg(test)`-treff), så dette er ren produksjonskode.
- `pass` har 15+ `let mut`-flagg per rad (`circle`, `after`, `defined`, `equation`, `is_figure`, `figure`, `sliders`, `redefined`, `statement`, `can_check`, `passed`, `movable` osv.) og fem parallelle `Vec`-er (`results`, `marks`, `out`, `traces`, `redone`). De settes 20 steder (grep `.push(`), i fire grener (deloppgavemerke, panelpost, gjenbrukt rad, vanlig rad). Mangler man én `push` i en gren, skyves radene ut av takt.
- Forslag: (a) gjør om til katalogen `cas_rows/` med `row.rs`, `parse.rs`, `pass.rs`, `reuse.rs`, `figure.rs` (groups, show, sync), `edit.rs` (rename, remove, adopt), `measure.rs`, `answers.rs`. (b) Lag én `RowStep { result, marks, dto, trace, redone }` som hver gren returnerer, og la `pass` bare skyve den ene verdien. (c) Del den vanlige grenen i `read_row`, `evaluate_row`, `figure_row` med en `RowCtx`-struct i stedet for løse flagg.
- Gevinst: ingen mindre kode, men filen går fra 4771 til ca. 8 filer på 400 til 700 og den lengste funksjonen fra 494 til under ca. 120. Dette er det som gjør at hver CAS-endring (B9, B18, B20, R2-CAS) berører samme fil og kolliderer ved fletting.

**F2 [H] [kode] Kommandonavn står tre steder, og ruteren er skjør.**
- `rpc.rs:330` (`dispatch`, 141 linjer) matcher 70+ navn; 23 moduler har hver sin `handles(&str)` (prefiks som `starts_with("task_")`, eller `matches!` på navneliste) pluss egen `rpc` med ny `match` og `other => Err(unknownCommand)` (25 forekomster); `contract.rs:30` og `:91` har `READ_COMMANDS`/`WRITE_COMMANDS` som tredje liste. Rekkefølgen i `dispatch` betyr noe («Før `sheet_` og `stats_`, som ellers ville tatt dem», `rpc.rs` ca. 400): utklipp og `flow` må stå foran `sheet_`/`stats_`.
- `flow.rs:207` er det verste utslaget: en grab-bag («Småtjenester») som eier `stats_columns` og `cas_substitution` og bruker `_ =>` som fall-through til `stats_columns` (linje 236). Legger noen til en kommando i `flow` og glemmer `handles`, havner den i `stats_columns`.
- Strukturene `Id { id }` (3 kopier: `rpc.rs:60`, `flow.rs:177`, `tasks.rs:561`) og `Row { row }` (`rpc.rs:179`) er kopiert. En rutetest (`routing_tests`) finnes for å fange ordensfeil, noe som viser at problemet er kjent lokalt.
- Forslag: ett register `static COMMANDS: &[Cmd { name, access: Read|Write, run: fn(&mut Host, Value) -> Result<Value, Message> }]`, bygget av modulene (`pub const COMMANDS: &[Cmd]` per modul, samlet i `rpc.rs`). Rute med oppslag på eksakt navn, så prefikser og rekkefølge forsvinner, og `contract` leser access fra samme tabell. Flytt `flow`-kommandoene til modulene de hører til (`stats`, `cas_rows`, `session`).
- Gevinst: ca. 23 `handles` + 23 `rpc`-skall + 25 `unknownCommand`-armer (ca. 250 linjer) blir ett oppslag; to av tre navnelister forsvinner; ordensfeilklassen er borte.

**F3 [M] [kode] Radens metadata er kodet inn i en tekststreng.**
- `document.rs:105` (`tagged`) og `document.rs:136` (`rows`) skriver og leser `TextRow.tag` med skilletegn: `modus|navn~d^*1`, eller `@{json}*1` for panelposter. Konstantene `SHOWN '|'`, `CHOICE '~'`, `FLIP '^'`, `INCLUDE '*'`, `POST '@'`, `BY_ID '#'` er en hjemmelaget grammatikk med ordensavhengig `rsplit_once`/`strip_suffix` (kommentaren «JSON-en slutter med `}` så `*` er ●/○» er en fallgruve). Hvert nytt radfelt (flip, include, post) har gjort den lengre og mer fragil. Et navn som inneholder et av tegnene, er ikke dekket i koden jeg leste.
- Forslag: kort sikt, en `RowTag { mode, shown, choice, flipped, included, post }` med `parse`/`render` i egen fil og en round-trip-test (proptest) som dekker alle kombinasjoner. Lang sikt (filformatsbeslutning, må tas av brukeren): strukturerte felt i `TextRow` med `#[serde(default)]`.
- Gevinst: ca. 90 linjer med manuell parsing blir en testet type; fjerner en feilklasse ved nye radfelt.

**F4 [M] [kode] Sannsynlighetsmatte i api-laget.**
- `probability.rs:551` til `:700`: `discrete_cdf`, `discrete_upper`, `upper_bound`, `solve` (tosidig deling av halene, «største a med P(X ≥ a) ≥ p» med toleransen `1e-10`), `default_bounds`, `spread`, `rounded`, `floor`/`ceil` med `1e-9`. Dette er fordelingsmatematikk og kvantilsemantikk for diskrete verdier, og hører hjemme i `skolecas-num` (som allerede eier `Discrete`, `Continuous`, `inverse_cdf`). Samme gjelder `conic.rs:60` (`rational`, 653 linjer med likningsskriving, `Writer`) og `draw.rs:630` til `:720` (Douglas-Peucker i `slim`/`split`/`segment_distance`, geometri), `draw.rs` etikettplassering.
- `probability.rs` er dessuten 1137 linjer som blander DTO-er (130 til 230), migrering av gamle dokumenter (`with_points`, 227 til 262), tallformatering (292 til 330), fordelingsmatte (400 til 770), panelberegning (`compute`, 818) og CAS-bro (`cas_value`, `computed_in_answer`, 912 til 1105).
- Forslag: flytt kvantil/halesemantikk til `skolecas-num` (`DiscreteExt`) og linjeforenklingen til `skolecas-geo`; del `probability.rs` i `dto`, `model`, `panel`, `cas`, `legacy`. Matten får egne enhetstester uten Session.
- Gevinst: ca. 250 linjer matte ut av api; api-laget blir tynnere, og en annen flate (kalkulator, web) kan gjenbruke den.

**F5 [M] [kode] Generisk uttrykksgåing er kopiert inn i api-laget.**
- `cas_rows.rs:802` (`size`), `:807` (`rewrite`, 35 linjer med full `match` på alle `Expr`-varianter), `:2397` (`names_in`), `:3510` (`contains_i`), `:3096` (`same_expr`) gjør generisk traversering. `skolecas-expr` har `Expr::children()` og `map_children()` (`ast.rs:217/333`). `rewrite` kunne vært `f(e).unwrap_or_else(|| e.map_children(|c| rewrite(c, f)))`, ca. 4 linjer. Uttrykk som `Expr::Unary {` matches for hånd i 8 steder i `cas_rows.rs` og 5 i `a11y/speech.rs`.
- Forslag: legg `size()`, `any(pred)`, `rewrite(f)` og `called_names()` som metoder på `Expr` i `skolecas-expr`; bruk dem her.
- Gevinst: ca. 60 linjer og én feilkilde mindre når `Expr` får en ny variant (i dag må `rewrite` oppdateres for hånd, og kompilatoren fanger det bare fordi `match` er uttømmende).

**F6 [M] [kode] Duplisert enum `CasMode` med 2 x 9 armer.**
- `dto.rs:360` (api) og `skolecas-doc/src/model.rs:394` har identiske varianter; `document.rs:52` (`doc_mode`) og `:67` (`api_mode`) oversetter manuelt. Lignende speiling kan finnes for andre typer (`ObjectKind` i `dto.rs:146` mot geo, `Style` mot `skolecas_geo::Style`; ikke sjekket).
- Forslag: la api re-eksportere `skolecas_doc::CasMode` (den er allerede serde, camelCase) og slett oversetterne. Hvis TS-generering krever egen type, bruk `#[derive]`-basert `From` i stedet for to håndskrevne matcher.
- Gevinst: ca. 35 linjer, og en ny modus kan ikke glemmes i en av to matcher.

**F7 [M] [kode] Filer med uklart navn og ansvar; `Session` er en gudeobjekt-fasade.**
- `flow.rs` («Småtjenester til flyten i grensesnittet»), `perf.rs`, `props.rs`, `labels.rs`, `deep.rs` (filarbeid på egen tråd), `guard.rs`, `shapes.rs` sier lite om ansvaret. Fem `cas_*`-filer ligger flatt på toppnivå (`cas_engine`, `cas_names`, `cas_points`, `cas_rows`, `cas_sequences`) ved siden av `session/`, `sheet/`, `calculator/`.
- `impl Session` står i 37 filer (38 blokker); `Session` har 17 felt, de fleste `pub(crate)`. Det betyr at enhver modul kan nå inn i alt. `lib.rs` har 63 `mod`-linjer på toppnivå.
- Forslag: gruppér i katalogene `cas/` (5 filer + `rows/`), `render/` (`svg`, `raster`, `shapes`, `draw`, `grid`, `labels`, `region`, `export`), `panels/` (`probability`, `hypothesis`, `regression`, `stats`, `table`, `sheet`, `conic`), `files/` (`files`, `backup`, `appdata`, `legacy_*`, `preserved`, `deep`). Flytt `flow`-innholdet til eierne. Mekanisk, gir at toppnivået går fra 63 til ca. 15 moduler.
- Gevinst: finner-ting-tid og tydelig eier per modul (brukerens mål); ingen linjer spart.

**F8 [M] [kode] Tre språk i kildekoden to steder, ved siden av regelen om `msg!`-koder.**
- `a11y/speech.rs`: 75 treff på `self.t("nb", "nn", "en")` (definert linje 183) og 14 `Language::X =>`-armer; `commands_help/registry.rs` er 2665 linjer der hver av 234 oppføringer bærer tre tekster som `[&str; 3]`; `commands_help/python.rs` og `protocol.rs` har egne språkgrener. CLAUDE.md sier feilmeldinger er koder med tekster bare i `ui/src/i18n/errors/*.json`, og det er håndhevet med test. Opplesing og hjelpetekster er ikke feilmeldinger, så dette kan være bevisst (docs sier ikke noe; [docs, ikke sjekket i kode] om det er avklart). Jeg ser uansett to mekanismer for samme behov, og språkene ligger i Rust, så en språkrevisor må åpne `.rs`.
- Forslag: la `registry.rs` bli data (RON/JSON/TOML-fil med `include_str!`, én rad per oppføring) og behold `Entry`-typen; beslutt én mekanisme for oversatt tekst (`t!`-makro med tre språk, eller koder). 
- Gevinst: `registry.rs` går fra 2665 til ca. 300 linjer Rust + datafil, og tekstendringer blir diff i datafil. Moderat: det er mest flytting.

**F9 [M] [kode] Migrering av gamle filer er spredt over minst fem steder.**
- `legacy_exponents.rs` (131), `legacy_names.rs` (161), `probability::with_points` (`probability.rs:227`, kalt fra `document.rs:509` og `legacy_exponents.rs:112`), `preserved.rs` (251), og lese-/skrivestier i `session/storage.rs:77-79` og `document.rs:460+`. Rekkefølgen mellom reparasjonene styres bare av hvor i `storage.rs` de kalles; legacy_exponents kaller inn i probability for å bruke en funksjon som egentlig er en migrering.
- Forslag: `compat/`-modul med en liste `MIGRATIONS: &[fn(&mut Value, FormatVersion)]`, eksplisitt rekkefølge, én test per steg mot `testdata/`. Flytt `with_points` dit.
- Gevinst: ca. 40 linjer glue, men viktigere en synlig rekkefølge og at gamle formater ikke «lekker» inn i panelkode.

**F10 [M] [kode] Tegnepipeline (SVG/PNG/GIF/PDF-sjekk) ligger i api.**
- `svg.rs` (459), `raster.rs` (369), `shapes.rs`, `export.rs` (262), `animate/` (427), `draw.rs` (860), `python_graphics.rs` (459): ca. 3000 linjer, og alle de tunge avhengighetene i `Cargo.toml` (`tiny-skia`, `ttf-parser`, `gif`, `epaint_default_fonts`, `lopdf`, `crc32fast`) hører bare til denne delen. ARCHITECTURE.md (linje 55) sier bevisst at api «lager tegnelistene og eksportene», så dette er [docs]-beslutning, men det er valgt uten at det er lagt et lag imellom.
- Forslag: eget crate `skolecas-render` (DrawList inn, bytes ut) uten `Session`; api beholder bare orkestreringen. `describe_png` (`export.rs:52`) som setter inn en iTXt-blokk for hånd med `splice(33..33, ...)` og `crc32fast`, kan bruke `png`-krateet (som `tiny-skia` allerede drar inn).
- Gevinst: api-krateet blir ca. 5% mindre og ikke avhengig av rasterbibliotekene; hurtigere inkrementell bygging av api-testene. Lav hastverk.

**F11 [L] [kode] Håndskrevet base64.** `base64.rs` (67 linjer) med `encode`/`decode`; `base64`-krateet er standard og har wasm-støtte. Gevinst ca. 60 linjer, men la være hvis dere bevisst unngår avhengigheter (webappen). Bare ett sted å bytte.

**F12 [L] [kode] `Cargo.toml` og eksport-flate.** `lib.rs` re-eksporterer ca. 140 navn; `PYTHON_MAX_POINTS` og `AnimationProgress` har null treff utenfor craten (grep i `src-tauri`, `skolecas-web`, `examples`, `tests`, `ui/src/generated`), andre bare ett (`MODEL_KINDS`, `ToolShelves`, `RowAt`, `FigureDto`, `HeaderDto`). Resten er sannsynligvis nødvendig for TS-kontrakten. Forslag: la kontrakttesten (`tests/contract`) liste hva som må være `pub`, og gjør resten `pub(crate)` så `unused`-lint fanger død kode. Gevinst: liten, men gjør død kode synlig (i dag skjuler `pub` den).

**F13 [L] [kode] Rå serde-boilerplate.** 159 `#[serde(rename_all = "camelCase")]` over api (62 i `dto.rs` alene) og ca. 70 `Deserialize`-argumentstrukturer i `rpc.rs:55-330` (`Slide`, `DragKnob`, `Move`, `Drag`, `Sweep`, ...) som hver brukes bare én gang. Forslag: bruk tupler/`#[derive(Deserialize)]` inne i match-armen (`#[derive]` i funksjonsscope) eller en makro `args!{}`. Gevinst ca. 120 linjer, lav verdi alene; naturlig å ta med F2.

**F14 [L] [kode] Andre lange funksjoner.** `a11y/speech.rs` `call` 189 linjer (egne kommandoer håndteres i en lang `if`-kjede på navnene `WHEN`, `"If"`, `ALL`, `Ode` ...); `calculator.rs` `calculate` ca. 170; `a11y.rs` `describe_value` ca. 165; `commands_help/complete.rs` `hint` 155 og `suggestions` 143; `hypothesis.rs` `run` 135; `cas_rows.rs` `collect_sources` 133. Forslag: del opp i grener per kommandotype. Gevinst: lesbarhet, ikke kode.

**F15 [L] [kode] Tre eller fire `number`/`field`-hjelpere som gjør nesten det samme.** `regression.rs:195` (`number(c, text) -> Result<Expr, ErrorDto>`), `table.rs:116` (`field`), `format.rs:70` (`field_value`), `hypothesis.rs:166` (`number`), `probability::unread` (143) og `find_decimal_comma` brukt fem steder (`hypothesis`, `regression`, `errors`, `probability`, `sheet/edit`). De leser alle «felt som tall eller uttrykk med desimalkomma-hint». Forslag: én `fields::read_number(c, text) -> Result<Expr, Message>` i `format.rs`. Gevinst ca. 60 linjer og lik feilmelding på tvers av paneler.

## Ikke undersøkt / ikke verifisert

- Ikke lest linje for linje: `a11y.rs`, `calculator.rs`, `hypothesis.rs`, `session/*` (bortsett fra `rows.rs`), `snapshot/`, `exam/`, `animate/`, `custom_tools`, `answers.rs`, `delivery.rs`. Funn F14 og F7 (17 felt i `Session`) bygger på grep/wc, ikke full lesing.
- Ikke kjørt noe (kun lesetilgang): at F6-oversetterne kan fjernes uten at TS-generatoren i `tests/contract/typescript.rs` krever to typer, er ikke sjekket. Tilsvarende for F2: jeg har ikke sjekket hvordan `src-tauri` bruker `READ_COMMANDS`/`WRITE_COMMANDS` (køen i skallet).
- F3: jeg så ikke om et objektnavn med tegnene `| ~ ^ *` kan oppstå (lexeren kan avvise dem); sjekk før «feilklasse» brukes som begrunnelse.
- Antall `unwrap`/`expect`: grep ga 170 treff utenom filer med «test» i navnet, men mange ligger i `#[cfg(test)]`-moduler inne i src-filer (`host.rs` 28, `guard.rs` 17). Ikke skilt fra produksjonsbruk, så ikke tatt med som funn.
- Tester i `crates/skolecas-api/tests/` (ca. 12 000 linjer) ikke gjennomgått for duplisering (`cas_*`-filene er mange: `cas_names`, `cas_tool_rows`, `cas_two_surfaces`, `cas_rows_unchanged`, `cas_every_object`).
- Gevinstanslagene er grove (wc/grep), ikke målt ved faktisk refaktorering.
