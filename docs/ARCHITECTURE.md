# Setika – arkitektur

Mål: én desktop-app for matematikk i skolen som tar det beste fra to referanseapper
(GeoGebra Classic 6 og GeoGebra Calculator Suite), med **backend i Rust**.

- Fra *Calculator Suite*: moderne, enkel UI, app-velger, matematisk tastatur, verditabell,
  eksamensmodus. Delappene i dag er CAS (med grafikk og geometri i én flate), 3D, Regneark, Python,
  Sannsynlighet og Kalkulator (`APPS` i `crates/setika-api/src/settings.rs`).
- Fra *Classic 6*: kraften – flere visninger samtidig, regneark, CAS-visning med
  rader, full verktøylinje for konstruksjon, inntastingsfelt med kommandoer, egenskapsdialog.

## Clean room

Vi kopierer **ingen** kode, tekst, ikoner, navn eller ressurser fra referanseappene. Vi bygger fra
funksjonsbeskrivelser (docs/study/) og egen matematikk. Eget navn, egen visuell profil, eget filformat.
Kommandospråket er vårt eget (norsk + engelske aliaser), men skal være kjent for brukere av slike verktøy.

## Stack

- **Tauri 2** desktop-skall. All logikk (parsing, CAS, geometri, numerikk, dokumentmodell, lagring) i Rust.
- **Frontend** (`ui/`): TypeScript + Vite + SolidJS. Kun rendering og input. Tegner grafikk på
  Canvas 2D fra ferdige primitive tegnelister som backend leverer; 3D via WebGL (three.js).
  Matte-visning med KaTeX (LaTeX produseres av Rust); CAS-feltet er MathLive (se B15 under).
- Kommunikasjon: Tauri-kommandoer (`invoke`) med serde-JSON-typer definert i `setika-api`.
- Lisens: Apache-2.0 med `NOTICE` (kreditering og navnet). Om-dialogen (`ui/src/components/app/AboutDialog.tsx`)
  viser `NOTICE`, `LICENSE` og tredjepartslisensene i `docs/lisenser-*.md` og `docs/lisenser/`, pluss
  pakkelisten `ui/src/generated/licenses.json` fra låste pnpm- og cargo-pakker (lages med
  `python3 ui/scripts/licenses.py` etter endringer i avhengigheter).

## Cargo-workspace

```
crates/
  setika-expr       Lexer, parser, AST, pretty-print (tekst + LaTeX), den felles evaluatoren,
                    tallformateringen, meldingskodene, kommandoregisteret og utmultipliseringen av
                    polynomer med flyttallskoeffisienter.
  setika-num        Numerikk: adaptiv funksjonssampling m/ diskontinuiteter, implisitte kurver,
                    rotfinning (ett søk: `roots_in_checked`), numerisk integrasjon, differensiallikninger,
                    regresjon, statistikk (`summarize`: den ene flyttallsregningen for Sum, Maks, Snitt,
                    Median, kvartiler m.fl., og `exact`: nøyaktige summer for regnearket) og
                    sannsynlighetsfordelinger (`interval`: haler, kvantiler og standardgrenser for
                    sannsynlighetspanelet) og brøker med liten nevner (`fraction`).
  setika-cas        Symbolsk motor: eksakte rasjonale tall (num-bigint/num-rational), forenkle,
                    expand, faktoriser, løs, derivere, integrere, grenser, summer, ODE og matriser.
                    `reduce` er den eksakte regningen for Sum, Produkt, Min, Maks, Snitt, Median,
                    kvartiler, variasjonsbredde, varians og standardavvik av flere ledd.
                    Numerisk fallback går gjennom setika-num.
  setika-sheet      Regneark: celler, referanser, formler og omregning.
  setika-space      3D: flater, kurver og 3D-geometri med tegnelister for 3D-visningen.
  setika-geo        Geometrikjernen og objektmodellen: objektgraf (DAG) med avhengigheter,
                    konstruksjonsverktøy, drag, angre/gjør om. Eier også regnearket og 3D-objektene
                    i et dokument. `simplify`: linjeforenkling (Douglas–Peucker) av polylinjer.
  setika-doc        Dokumentmodell og lagring i eget format (.setika = zip med JSON), grenser for
                    filinnhold, sikker skriving og listen over nylige filer.
  setika-api        Serde-DTO-er, fasaden `Session`, appverten `Host` og kommandotolken `rpc`.
                    Lager tegnelistene og eksportene (SVG, PNG, GIF, Markdown, CSV). Svaret
                    på `draw_list` sendes med forenklede kurver (`draw::slim`); eksport,
                    spor og skjermleser bruker de fulle.
  setika-web        Motoren som WebAssembly for webappen (wasm-bindgen): `call` og `call_file` over
                    JSON rundt `setika_api::rpc`. Se «Webappen» under.
src-tauri/          Tauri-appen: motortråd, vindu, filvelgere og meny rundt `setika_api::rpc`,
                    PDF-utskrift (`pdf.rs`), eksamenspolicy og Python-selvtesten.
ui/                 Frontend.
```

Avhengighetsretning (`a ← b` betyr at `b` avhenger av `a`; dette er nøyaktig det `Cargo.toml`-ene
sier):

- `expr` avhenger ikke av andre crates i arbeidsområdet.
- `expr ← doc`: doc bruker expr til feilmeldingene.
- `expr ← num ← cas`: num kjenner ikke den symbolske motoren, og cas bruker num til alt numerisk.
- `expr, num ← sheet` (regnearket regner flyttall med `setika_num::exact` og leser medianer og kvartiler fra num); `expr ← space`.
- `expr, num, cas, sheet, space ← geo`.
- `expr, cas, num, geo, space, doc ← api ← src-tauri`. Regnearket når api gjennom geo.
- `api, doc ← web` (bare for målet `wasm32`; på andre mål er craten tom).

### Kart over `setika-api/src/`

Modulene er gruppert etter ansvar. Kartet går ned til mapper; hver fil har en `//!`-linje øverst
som sier hva den eier, og det er kartet på filnivå i alle cratene
(`grep -m1 -H '^//!' crates/setika-api/src/cas/rows/*.rs`).

- `render/`: draw, svg, raster, outside (hva som er synlig i utsnittet), grid, labels, camera, conic, region, shapes, trace, vector_form, export, space (3D-scenen, og `space_fit`: terningen rundt alt i rommet, til «Vis alt» og første åpning av 3D), base64, animate (bilder, scener og eksport) og `view_fit` (rammen om objekter: figuren i besvarelsen og «Vis alt», kommandoen `view_fit` som svarer med utsnitt og målestokk loddrett per vannrett (`Fitted`); aksene får ulik målestokk bare når innholdet ellers blir en stripe, se `docs/besvarelse.md`; grafenes særpunkter kommer fra `setika_geo::Construction::graph_frame`).
- `storage/`: files, backup, appdata, preserved, document, host, deep (filer og appens data).
- `panels/`: sheet, table, stats, regression, python, python_graphics, calculator.
- `assignments/`: exam, tasks, subtasks, answers, delivery (oppgaveflyt, besvarelse og eksamen).
- `cas/`: CAS-radene og motoren bak dem: koblingen til den symbolske motoren, navn, eksakte punkter,
  følger og klikk på svar; `cas/rows/` er gjennomgangen av radene (lesing, utregning, gjenbruk og
  synkronisering med figuren).
- Igjen på toppnivå: session (og `session/`), rpc, contract, dto, errors, commands, wire, settings, settings_rpc, snapshot, a11y, custom_tools, dynamics, protocol, props, object, result, format, templates, toolbox, flow, solve_note, guard, perf, latex_input, probability, hypothesis, exam_policy, commands_help.

### Kart over `setika-geo/src/` (mapper)

| Mappe/fil | Ansvar |
| --- | --- |
| `construction/` | Konstruksjonen: `mod.rs` (objektene og avhengighetsgrafen), `state.rs` (`GeoObject`, `State`, utregning av ett objekt), `edit.rs` (add, redefine, rename, delete, utseende), `drag.rs` (hva som kan flyttes), `history.rs` (angrelogg, transaksjoner) |
| `input/` | Fra tolket uttrykk til objekter: `entry.rs` (`input`, klassifisering, kommandoer), `shape.rs` (navn, definisjon, glidere, utseende), `edit.rs` (redigere og kopiere), `suggest.rs` (nullpunkt, ekstremalpunkt og skjæringer som forslag) |
| `graph/` | Grafer, kurver og områder: `source.rs` (`Graph`, grafen bak et objekt), `curves.rs` (polylinjer og treff), `features.rs` (`GraphFeatures`), `roots.rs` (nullpunkter og topp/bunn), `intersect.rs` (skjæringer), `answer.rs` (`Answer` og deling av søk) |
| `expression/` | Uttrykk som viser til objekter: `check.rs` (validering), `env.rs` (`GeoEnv`, evaluatorens syn på konstruksjonen), `hooks.rs` (målefunksjonene `x(A)`, `Distance`), `parts.rs` (deler av `Kurve`/`Tekst`, formspørsmål), `tests.rs` |

### Kart over `ui/src/`

`state/index.ts` er fasaden: kallerne importerer tilstanden derfra.

| Mappe | Ansvar |
| --- | --- |
| `backend/` | Veien til motoren: `transport.ts` (Tauri, WebAssembly eller HTTP), `api.ts` og `*Api.ts` (typede kommandoer), `queue.ts` (rekkefølge mot motoren) |
| `state/` | Delt tilstand. `index.ts` (fasade), `content.ts` (signalene), `snapshot.ts` (henting og flette), `change.ts` og `drag.ts` (endringer og dra), `animation.ts`, `recovery.ts` (motoren stopper), `held.ts`, `fail.ts`; i tillegg `layout.ts` (delapper og paneler), `viewport.ts` (smal skjerm), `prefs.ts`, `theme.ts`, `choices.ts` (valg i nettleseren), `viewstate.ts`, `selection.ts`, `outside.ts` (nye objekter som ikke har vært synlige), `flow.ts`, `toast.ts`, `commands.ts` (dialoger som er framme), `documentScope.ts`, `listChanges.ts`, `exam.ts`, `flags.ts`, `calm.ts` |
| `document/` | Dokumentkommandoer: `files.ts` (nytt, åpne, lagre), `tasks.ts` (oppgavefaner), `exporting.ts` (bilder), `appdata.ts` (meldinger om filer som ikke kan leses) |
| `answers/` | Besvarelsen: `answers.ts` (svar per deloppgave), `draft.ts` (ubekreftede utkast), `header.ts` (toppteksten), `delivery.ts` (PDF-levering), `paginate.ts` (deling i A4-sider) |
| `sheet/` | Regneark og regresjon sett fra UI: `sheet.ts`, `regression.ts`, `dataView.ts` (måledata til grafikk) |
| `probability/` | Sannsynlighetspanelet: `probability.ts` (typer og tilstand), `tabs.ts` (fanene per deloppgave), `image.ts` (bildet til besvarelsen) |
| `toolbox/` | Verktøy: `tools.ts` (aktivt verktøy), `geometryTools.ts` (verktøyhode, Alle verktøy), `workTools.ts` og `objectActions.ts` (handlinger ved CAS-rader og objekter), `sliders.ts`, `customTools.ts` |
| `cas/` | Mattefeltet og inntasting: `drafts.ts` (rader som ikke er regnet ut, og hva som sies om dem ved lagring og lukking), `field.ts`, `mathlive.ts`, `latexBridge.ts` (LaTeX til motortekst), `keyboard.ts` (skjermtastatur), `help.ts` (autoforslag og kommandohjelp), `linearCas.ts`, `lists.ts`, `mathBreak.ts` (linjebrudd i svar) |
| `canvas/` | Felles for 2D og 3D: `render.ts` (tegnelister på Canvas 2D), `canvas.ts` (farger, oppløsning, bilde), `canvasGestures.ts` og `canvasKeys.ts` |
| `shared/` | Småhjelpere uten eget område: `a11y.ts`, `aria.ts`, `focus.ts`, `popup.ts`, `shortcuts.ts`, `windowFocus.ts`, `crash.ts` og `alive.ts` (feil som stopper grensesnittet), `cover.ts`, `color.ts`, `arrays.ts`, `wording.ts`, `glidestil.ts` |
| `components/answers/` | Besvarelsesflaten og PDF-sidene: `AnswerSheet` (flaten), `DeliveryPages` (sidene som skrives ut), `AnswerParts` (bladene begge viser), `TextAnswer` |
| `components/app/` | Skallet: `Header`, `Workspace`, `TaskTabs`, `FileMenu`, `ExamBanner`/`ExamDialogs`, og dialoger for lukking, gjenoppretting, endret fil, om og kommandohjelp |
| `components/cas/` | CAS-panelet og radene (`CasPanel`, `CasRow*`, `CasComposer`, `CasLog`, `CasController`, `CasTools`), `CalculatorPanel`, notater og forslag |
| `components/common/` | Delte byggeklosser: `Dialog`, `ContextMenu`, `Icon` (og `Glyph`), `Avkrysning` (`Check`, `RadioGroup`), `Splitter`, `Panelhode`, `Toasts`, `Formula`, `Clip`, `LoadGuard` og `RetryMessage` (deler som ikke lar seg laste), `LetterList` og `SubtaskBar` (deloppgaver) |
| `components/math/` | Matteinndata: `MathField`, `MathKeyboard`, `Komponist`, `DecimalInput`, `DecimalSuggestion`, `CompletionLayer`, `InputError`, `KeyboardToggle` |
| `components/probability/` | Sannsynlighetspanelet: fordeling, diagram, tabell, tester, bryter |
| `components/python/` | Python-delappen: panel, editor, konsoll, figur og skilpadde, feilkort, sendedialog, og editorens hjelpefiler (`python*.ts`, `pythonHelp.json`, `pythonMembers.json`) |
| `components/settings/` | Egenskaper, innstillinger, eksport og utskrift (`Settings*`) |
| `components/sheet/` | Regneark og tabell: `SheetPanel`, `SheetGrid`, `sheet*.ts` (utklipp, redigering, tastatur, peker, utsnitt), `TablePanel`, `RegressionPanel`, `SheetStatsDialog` |
| `components/toolbar/` | Verktøykolonnen: `ToolColumn`, `AllTools`, `ToolGuide`, `ToolValueDialog`, `CustomToolDialogs` |
| `components/view/` | Grafikk og 3D: `GraphicsView`, `SpaceView`, `ViewCorner`, `ViewMenu`, `OutsideNotice`, `ProtocolPanel`, `SliderControl`, `TraceControls`, `AdjustFigure`, `AnimationExportDialog`, tekster og navn |

Mapper som ikke ble flyttet: `graphics/` (2D: peker, taster, kamera, innhold), `space/` (3D), `python/` (Pyodide-løperen i Web Worker), `web/` (webmotoren), `i18n/`, `generated/` (skrives av `contract`-testen, aldri for hånd), `design/` og `styles/` (CSS), `selftest/`.

## Kjernekontrakter

- `setika_expr::Expr` – AST (tall, symbol, binær/unær op, funksjonskall, liste, likning, ulikhet, punkt/vektor-tuppel).
- `setika_expr::parse(&str) -> Result<Expr, ParseError>` og `to_latex(&Expr) -> String`.
- `setika_expr::{eval_f64, Env, BindVar, EmptyEnv, EvalError, gamma}` er den **eneste**
  flyttallsevaluatoren. Andre crates utvider den via `Env`, aldri med egne evaluatorer.
  Celler og verditabellen regner strengt (`Env::strict`): en mellomregning uten endelig svar er
  udefinert, og ren avrundingsrest er 0. Grafene beholder `±∞` og resten.
- `setika_geo::Construction` er det **eneste** lageret for objekter (tall, glidere, funksjoner,
  likninger, lister, tekst, geometri). Et dokument har to flater ([to-flater.md](to-flater.md)):
  `Session` holder én `Construction` per flate (`session/surface.rs`), 2D (`Dimension::Plane`) og 3D
  (`Dimension::Space`), hver med egen CAS-logg og angrehistorikk, og én «ulagret»-teller for
  dokumentet. Rommet avgjør hvordan et uttrykk tolkes (`space::gate`). Hvert kall fra grensesnittet
  bærer flaten sin (`surface`); `set_surface` styrer bare visningen. Regneark, Python, statistikk og
  tabell hører til 2D (`rpc::is_plane_command`). Angreloggen og gruppene står i
  `construction/history.rs`, dragingen i `construction/drag.rs`.
- `Session` har metodene bak kommandoene, blant annet `draw_list`, `undo`/`redo`,
  `cas_eval` og `cas_delete` (CAS-raden er det eneste inngangspunktet for å lage og slette objekter;
  `session/rows.rs`), `tool_click` (`session/tools.rs`) og `save_to`/`open`
  (`session/storage.rs`).
- Navnet objektet har, står også i CAS-raden (`setika-api/src/cas/names.rs`), uansett om navnelappen
  vises i grafikken (raden ser ikke på `style.label_visible`; brukerens valg 2026-12-10, «navnelappen
  eksisterer i CAS uansett»). En rad uten navn som lager synlige, tegnbare objekter (hovedobjektet og
  objektene den lager i tillegg, `cas/rows/groups.rs`) svarer `→ A = (1, 2)` og setter `defines`; inndataen skrives ikke om. Ligninger
  (linjer, kjeglesnitt, funksjoner) bruker kolonformen: `c: x^2 + y^2 = 4`, `g: y = 2x - 2`. En
  mangekant svarer med arealet, og sidene holdes utenfor raden (D25). I en trekant heter sidene etter hjørnet overfor (`a` overfor A, `b`, `c`; er navnet tatt, `a_1`), og navnene vises i figuren; mangekanter med flere hjørner beholder tegnerekkefølgen (`Construction::insert_sides`, `setika-geo/src/input/shape.rs`, brukerens valg 2026-12-15, B22 A6). Navnene settes ved lesing i `Session::rows_of` etter `row_memo`, så
  hurtigbufferen er fortsatt innholdsbasert. Gjelder begge flater og raden `cas_move_to_space` flytter.
- Skjæringspunkter, nullpunkter og ekstremalpunkter i 2D får eksakt svar i CAS-raden
  (`setika-api/src/cas/points.rs`, brukerens valg 2026-12-10): ligningene bygges fra definisjonene
  og løses med `setika_cas::solve`. Sirkler, linjer og punkter leses med de samme funksjonene som
  radene som viser dem (`rows/circle.rs`, `rows::exact_line`, `rows::plane_point`), ikke fra
  f64-verdiene: er likningen i raden eksakt, er skjæringen det også. Bare et punkt uten eksakt form
  gir ≈. I gradmodus leses alt som er skrevet
  (ligninger, koordinater, radius) i grader (`rows::defined`). Hver løsning vurderes for seg:
  bare `Solution::Values { exact: true, conditions: [] }` uten desimaltall teller som eksakt, vist
  tekst tolkes aldri, og de andre får ≈. Et punkt kobles til nærmeste eksakte løsning når den ligger
  innenfor f64-avrundingen pluss `1e-6` (ikke relativt til størrelsen) og høyst en fjerdedel av
  avstanden til nærmeste andre gren, også de numeriske; løsninger som ikke kan skilles som f64 gir ≈.
  Er lista ikke komplett, gjelder bare f64-avrundingen. Hver løsning hører til ett sted i figuren, det
  nærmeste; bare punkter på nøyaktig samme sted (dobbeltrot) deler den. Har figuren færre punkter enn
  det er løsninger ved et sted, får raden `cas.searchedPoints` når den ber om alle. Et punkt viser `A = (-1, 0)` når det
  er koblet, ellers `A ≈ (...)`, også for punktet raden har navnet på (`P := Skjæring(c, l, 1)`).
  Hvert punkt har én linje; en uhåndterlig eksakt verdi får ≈ i tillegg, og en lang står bare med ≈ (D81, `cas/names.rs::point_lines`), og
  knappen (D337) bytter alle punktene i raden. Når punktene står i stedet for svarlinja, avgjør
  `cas/point_answer.rs` (D383): hver løsning må ha sitt eget synlige punkt i raden.
  Raden regnet numerisk (Ctrl/Cmd+Enter) eller i desimalform viser punktene som desimaltall. Oppslaget
  (derivasjonen til `Ekstremalpunkt` inkludert) har 200 ms (`setika_cas::with_time_limit`, der den
  korteste av nøstede grenser gjelder og grensen settes tilbake også ved panic). Går tiden ut, står ≈
  nå, og oppslaget prøves på nytt først etter 10 s: utløpet er maskinlast, ikke et svar om likningene.
  Geometriobjektene beholder f64 og grafikken er uendret. 3D-`Skjæring` (`Op::Space`) er ikke berørt,
  og registeret (`commands.rs`) er uendret.
- Oppsummeringene (`Sum`, `Produkt`, `Min`, `Maks`, `Snitt`, `Median`, `Kvartil1`/`Kvartil3`, `Variasjonsbredde`,
  `Varians`, `Standardavvik`, `Antall`) er `ListOp`-radene i registeret. `Varians` og `Standardavvik` deler på n,
  `VariansUtvalg` og `UtvalgStandardavvik` (engelsk `SampleVariance`, `SampleSD`) på n − 1. I regnearket deler
  Excel-navnene uten endelse (`VARIANS`, `STDAV`) på n − 1 og `VARIANS.P`/`STDAV.P` på n, som i Excel (#131). De tar én liste eller flere
  ledd og betyr det samme i CAS-raden og kalkulatoren, uansett store og små
  bokstaver (`max` er et alias). Eksakt regning er `setika_cas::reduce`, flyttall er
  `setika_num::summarize`; regnearket har egne Excel-navn og former (`SheetOp`) og deler bare
  regnemåten. Kallet med feil form (`Maks(x^2, x, 0, 2)`, `Median()`) gir en feilmelding.
  Rekken skrives med semikolon, `Sum(k^2; k, 1, 10)` (`commands::series_arguments`); `Sum(k^2, k, 1, 10)`
  med komma er fire ledd og gir en melding om `;` (`series_with_commas`), og en oppsummering i
  funksjonsform (`Maks(x^2, x, 0, 2)`) avvises av `looks_like_function_form` (docs/inntasting.md).
  `Lengde` er bare geometrisk lengde.
- `DrawList` – liste av primitiver (`DrawItem`: polylinje, punkt, tekst, polygon, sirkel, markør,
  tekstboks) i verdenskoordinater med stil; frontend transformerer til skjerm. Aksenavnene er
  `DrawItem::Text` med feltet `axis`; lerretet hopper over dem, og UI tegner dem som redigerbare
  bokser (`ui/src/components/view/AxisNames.tsx`). Eksport (SVG, PNG, GIF) tegner dem som vanlig tekst.
  Tomt aksenavn i `GraphicsView` betyr standardnavnet x eller y.

**Oppgaver (B9 fase 1, filformat 3.0).** Et dokument har én eller flere oppgaver
(`setika_doc::Task`), vist som faner under toppfeltet (`ui/src/components/app/TaskTabs.tsx`). Hver
oppgave har sitt eget innhold: 2D og 3D med CAS-logg og angring, regneark, Python-programmet,
sannsynlighet, dynamikk, egne verktøy og layout. `Host` eier listen (`setika-api/src/assignments/tasks.rs`,
`Tasks`): den valgte oppgaven er `host.session`, de andre ligger parkert som egne `Session`-er.
Felles for hele dokumentet er toppteksten (`Header`), dokumentets valg (avrunding, svarform,
vinkelenhet, etiketter), appvalg, verktøybibliotek, kalkulatorhistorikk,
utklippet (følger med ved bytte) og sikkerhetskopien. Hver økt har sitt eget
`document_generation`, så et oppgavebytte bygger arbeidsflaten på nytt som ved «Åpne»; lagring,
ulagret-status og «Lagre som» gjelder hele dokumentet (`Host::dirty`, `document_revision`,
`whole_document`). Den sist slettede oppgaven kan gis tilbake med `task_restore` til dokumentet
byttes ut; den siste oppgaven kan ikke slettes.

**Visningsvalg per oppgave (E80, brukerens valg 2026-12-16, Q50 O1, filformat 3.11).** Det som
bestemmer hvordan en figur ser ut, hører til oppgaven (`Task::views`): aksenavn, målestokk og lås,
akser, tall, rutenett og bakgrunn i Grafikk, navnene på 3D-aksene, utsnittet og
kameraet. `set_settings` tar alle valgene for den valgte oppgaven (`DocSettings`), og
`Host::sync_document_settings` gir bare dokumentets valg videre til de andre
(`DocSettings::take_shared`, der et nytt felt må plasseres). En ny oppgave får appens standardvisning.
Et angresteg tar bare tilbake den delen det endret (`SettingsStep`), så angring av et aksenavn ikke
tar med en vinkelenhet som er valgt i en annen oppgave siden; hver del har sitt eget nummer i
`document_revision` (`settings_id`, `views_id`). Filer i format 2.x avvises (`file.formatTooOld`).
Oppgave-id-ene brukes aldri på nytt mens appen kjører. Grensesnittet sender id-en til oppgaven som
vises, med hvert kall som `task` (`ui/src/backend/transport.ts`, holdt fast gjennom køene som `surface`), og
`rpc::check_task` avviser et kall med en annen id enn den valgte oppgavens (`task.notActive`), også
en fra et dokument som er byttet ut: et kall som var underveis da oppgaven eller dokumentet ble
byttet, treffer ikke det nye. Etter nytt, åpne, gjenoppretting og eksamensstart henter grensesnittet
derfor den nye id-en (`followTasks` i `ui/src/state/snapshot.ts`) før det sender noe annet. Grensesnittet
bytter én oppgave om gangen, med arbeidsflaten `inert` til den nye vises (`ui/src/document/tasks.ts`), og
CAS-utkastene står per oppgave og flate. Utkastet følger raden sin når rader settes inn eller slettes, i samme
oppdatering som radene (`beforeRows` i `snapshot.ts`); ellers viser feltet et øyeblikk en annen rads tekst. Felt utenfor arbeidsflaten (besvarelsen) tar ikke imot
tekst mens et bytte pågår (`whileLeaving` i `ui/src/state/documentScope.ts`).

**Deloppgavemerker (B9 fase 2).** En CAS-rad med bare `b)` er et merke (`setika-api/src/assignments/subtasks.rs`
eier regelen, grupperingen og neste bokstav). Merket er vanlig inndata: `cas/rows/compute.rs` tolker
det ikke, gir det ikke svar og setter `CasRowDto::subtask` (og `note` `cas.subtaskAgain` når bokstaven
alt står over i loggen); `check_row` slipper det gjennom. Skrives en rad med objekt om til et merke,
tar `write_row` bort objektet ut fra den gamle teksten; bygger andre på det, står det skjult, og
merket holder på det (`Row::parked`, mens `Row::object` er tom for et merke), så raden tar det igjen
når den skrives tilbake til samme navn. `Session::subtasks` grupperer radene i begge logger (2D før
3D) og gir neste bokstav; den følger med `ui_snapshot` til knappen «Start deloppgave ▾» og
<kbd>Alt</kbd>+<kbd>D</kbd> (`event.code === "KeyD"`), som åpner bokstavlista (`LetterList`, D347).
Valget går til `CasController.newSubtask(letter)`, som kaller `cas_add_subtask` med bokstaven:
motoren legger merket nederst, og grensesnittet sender ikke noe radnummer.

**Besvarelsen (B9 fase 3, filformat 3.1).** `setika-api/src/assignments/answers.rs` eier visningen
(`answer_view`: grupperingen fra `subtasks` med radene slik CAS viser dem), svarene per bokstav
(`Task::answers`, utenfor angreloggen som Python), «mangler svar» (`TaskDto::missing`, regnet for
alle oppgaver, også parkerte) og figuren per deloppgave (`answer_figure`: objektene radene som er med
lager i 2D, utvidet med `Construction::lineage`, tegnet med eget `DrawCache` i et utsnitt tilpasset
objektene eller lagret i `Task::figures`). ●/○ er `CasRow::included` (tomt: regelen
`included_by_rule`, rader med feil er ute) og lagres i radens tagg som `*1`/`*0`, så det angres
som en radendring (`cas_include`). I grensesnittet eier `ui/src/answers/answers.ts` utkastene: de sendes
etter en kort pause og alltid før dokumentet byttes (`onPendingEdits`), og et avvist utkast
stopper byttet. Besvarelsen er én redigerbar flate uten sider (D341,
`components/answers/AnswerSheet.tsx`): bryteren ved oppgavefanene (`deliveryMode` i
`ui/src/answers/delivery.ts`) legger den over arbeidsflaten, som står urørt og `inert` under, og den
bygges på nytt med dokumentet.

**3D og vedlegg i besvarelsen (B9, filformat 3.3).** Brukeren valgte at figuren følger
inkluderte 3D-rader per deloppgave og oppgavens kamera. `answer_scene` henter scenen fra
riktig oppgave, også når den er parkert. `space/snapshot.ts` tegner bildet med etiketter.
Kameraet inngår i PDF-revisjonen. `answer_attachments` lagrer brukerens to uavhengige
valg i `Task::attach_sheet` og `Task::attach_python`. Uten valgene leveres ingen av disse
vedleggene. `delivery_view` leser celleverdier og kildekode direkte fra hver oppgave.

**Besvarelsen som PDF (B9 fase 4, filformat 3.2).** `setika-api/src/assignments/delivery.rs` gir det som
leveres (`delivery_view`: oppgavene i rekkefølge med radene som er med, figur og svar, svar uten
deloppgave, og hele CAS-loggen når den er lagt ved), toppteksten (`Document::header`) og valget om
vedlegg (`cas_log_attached`); begge endrer revisjonen og gjør dokumentet ulagret. `export_pdf` er en
filkommando (`storage/files.rs`) som ber skallet skrive ut (`FileChooser::print_pdf`, `src-tauri/src/pdf.rs`:
WKWebView på macOS, WebView2 `PrintToPdf` på Windows, `WebKitPrintOperation` på Linux) og skriver fila selv, etter å ha sjekket at
PDF-en har sidetallet grensesnittet la ut og tekst på hver side (`check_pdf`, `lopdf`). Grensesnittet eier sidene:
`ui/src/answers/delivery.ts` (utkast til topptekst, sendt før bytte som svarene, og eksporten) og
`components/answers/DeliveryPages.tsx` (deler i A4-sider med `answers/paginate.ts`; det er denne kopien som
skrives ut, `delivery.css`). Flaten og sidene viser de samme bladene (`AnswerParts.tsx`). Webbygget skriver ut med nettleseren. I Safe Exam Browser, som ikke kan
skrive ut, tegner grensesnittet hver side til et JPEG-bilde (`ui/src/web/pageImages.ts`), og
filkommandoen `export_pages_pdf` setter dem sammen til én A4-side per bilde (`pages_pdf` i
`render/export.rs`, [webapp.md](webapp.md)). Appens vei bruker ikke den kommandoen.

Delansvar i `Session` og `Host` som har egne invarianter, ligger bak egne typer med private felt:
klikkverktøyet som er i bruk (`session/active.rs`: høyst ett, og alle valg i planet går gjennom
`Session::plane_pick`), filen dokumentet hører til og hva som er lagret (`FileStatus` i
`session/storage.rs`) og sikkerhetskopien (`backup.rs`).

## Kommandotolken (rpc)

- Tauri-appen og e2e-testserveren (`crates/setika-api/examples/e2e_server.rs`) deler én
  kommandotolk, `setika_api::rpc`: JSON inn og ut. Kommandonavnene er blant annet
  `draw_list`, `ui_snapshot`, `tool_click`, `tool_value`, `tool_preview`, `cas_eval`, `undo`, `save`
  og `open`; hele listen står i `setika_api::contract`.
- Hvert kommandonavn står én gang i registeret `setika-api/src/commands.rs` med tilgangsklasse
  (`Access`: lese, skrive, intern) og modulen som utfører det (`Route`). `rpc::call` slår opp eksakt
  navn (ingen prefiks, ingen rekkefølge) og sender til modulens `rpc`; et ukjent navn gir
  `rpc.unknownCommand`. `contract::READ_COMMANDS`/`WRITE_COMMANDS` er de samme linjene.
- Argumentene leses og svaret pakkes med `wire::{arguments, reply}`; ingen modul har egne.
- Kommandoer som kan vise en filvelger, står én gang i tabellen i `storage/files.rs`, med hva de gjør med
  filen og hvem som utfører dem. `rpc::FILE_COMMANDS` leses derfra, og de kjøres med
  `rpc::call_file`. Blant dem er `export_graphic_pdf`, som lagrer 2D- eller 3D-grafikken som PDF
  med ett rasterbilde.

## Webappen (W1)

Webappen er det samme grensesnittet med motoren som WebAssembly i nettleseren: en statisk side uten
server, og dokumentene blir på maskinen. Bygging, kjøring, hva som virker og målinger:
[webapp.md](webapp.md).

- **Tre veier til motoren** (`ui/src/backend/transport.ts`): Tauri-kommandoer i appen (`inApp`), en Web
  Worker i webappen (`inWeb`: bygget med `vite build --mode web`) og ellers HTTP mot testserveren.
  Webveien lastes med en dynamisk import bak `import.meta.env.MODE === "web"`, så appen og
  testbygget ikke får den med. Kallene går i samme kø (`serial`) som HTTP-veien.
- **Motoren** er `crates/setika-web`: én `Host` i workeren, `call` (som `rpc::call_guarded`) og
  `call_file` (som `rpc::call_file`). Andre crates er endret bare der WebAssembly krever det:
  tid fra `web-time` (som er `std::time` utenfor WebAssembly), ingen tråder (`budget::run` og
  `deep::run` regner direkte; stakken er 64 MB, satt i `.cargo/config.toml`), prosess-id 0 i
  sikkerhetskopiens stempel.
- **Workeren** (`ui/src/web/engine.worker.ts`) eier motoren; `ui/src/web/engine.ts` er sidens
  halvdel. En panic stopper hele WebAssembly-instansen. Siden gir da kallene som var underveis
  `enginePanic` (samme melding som i appen) og starter en ny worker fra siste kopi av dokumentet og
  appvalgene (`snapshot`/`restore`, tatt 300 ms etter hver endring, også av visningen: utsnitt,
  kamera og paneler). Angrehistorikken og endringer
  fra de siste 300 ms er da borte. Oppgave-id-ene telles fra 1 i hver motor, så en id fra før kan
  peke på en annen oppgave i den nye: `web/engine.ts` avviser kall med `task` til `state/snapshot.ts` har
  hentet oppgavene på nytt (`followTasks`, etter hver stopp). Stopper motoren uten at noe kall
  venter, sier `onLost` fra.
- **Avbryt** (`cancel_calculation` i appen): siden skriver jobbnummeret i en `SharedArrayBuffer`
  (`webCancel`), og motoren leser det med `Atomics.load` gjennom `budget::set_cancel_probe`, når
  tiden kontrolleres (hver 200. arbeidsenhet; på skrivebordet ved hver). Valgt fordi det beholder
  dokumentet og angringen, i motsetning til å stoppe workeren, og fordi siden uansett må være
  cross-origin-isolert for Python. Uten isolering er avbryt slått av (`canCancel`).
- **Filer** (`setika-doc/src/web_files.rs`): motoren leser og skriver et minnelager i stedet for
  disken, så filkommandoene i `storage/files.rs` kjører uendret. En fil brukeren velger
  (`<input type=file>`, `ui/src/web/files.ts`) legges inn før kallet; det motoren skrev, kommer
  tilbake med svaret og lastes ned. `FILE_READS` (fra `storage/files.rs` gjennom kontrakten) sier hvilke
  kommandoer som viser velgeren først. `export_pdf` åpner nettleserens utskrift i stedet (i Safe Exam Browser brukes `export_pages_pdf`). Med File
  System Access (Chromium) går Lagre og Åpne av dokumentet gjennom nettleserens dialoger: siden
  holder filhåndtaket, motoren lagrer under filens navn, og siden skriver det motoren lagret, til
  filen (`saveToFile` i `ui/src/web/engine.ts`, [webapp.md](webapp.md)).
- **Ingen datamappe, men lagring per fane:** nylige filer og sikkerhetskopi på disk finnes ikke.
  Kopien motoren tar etter hver endring (dokument, appvalg, verktøybibliotek) legges i
  IndexedDB under id-en til fanen (`ui/src/web/persist.ts`, `sessionStorage` + Web Lock + en markør i
  `localStorage`), tas tilbake etter omlasting, tilbys som gjenoppretting etter krasj og slettes når
  fanen er lukket. I Safe Exam Browser («Safe Exam Browser» i [webapp.md](webapp.md)) tilbys ingen
  andres kopier, utskrift på papir gir en melding, og PDF av besvarelsen lages av sidebilder. Siden spør før den lukkes med ulagrede endringer (`beforeunload`) og tilbyr
  nedlasting hvis eleven blir stående. Begrunnelse, grenser og begrensninger: «Lagring per fane» i
  [webapp.md](webapp.md).

## LaTeX-inngangen (CAS-feltet i MathLive, B15)

Brukerens valg 2026-12-11 gjelder CAS først. `components/math/MathField.tsx` bruker MathLive med STIX
og appens eget `MathKeyboard`. Lagrede rader viser matematikk frem til redigering.
Ved skriving blir eleven i eksponent og brøk til hen går ut med pil eller mellomrom.
To tegn går ut av nevneren (brukerens valg Q7, 2026-12-23, #75): et komma på nevnerens øverste nivå
(`(3/5*10, 3/5*5)` blir et par) og en `)` uten partner i nevneren (`Utvid(x/(x-1))` lukker kallet).
Et komma eller en `)` inni en parentes i nevneren (`1/f(2,3)`) blir der, og `5*8/4*2` er
5·8/(4·2) som før. Regelen står i `cas/fractionExit.ts`.
I eksponenten (D92 og D101, eierens valg 2026-12-23, #60) går et siffer eller punktum rett etter
hoppet ut av en tom eksponent inn igjen (`3^14`, `2^1.5`), og en `)` som lukker parentesen
eksponenten startet med, går ut (`5^(11)+2`). Har eleven flyttet markøren etter hoppet, står
sifferet der det skrives, og `3^1` fulgt av `4` gir `latex.exponentDigit`; leseren gjetter ikke.
Regelen står i `cas/exponentExit.ts`, og skjermtastaturet bruker bare `)`-regelen.
Mellomrom etter `og` eller `eller` gjør ordet til `∧` eller `∨` (`cas/wordOperator.ts`, #286).
Ved kanten av eksponent, indeks, rot og absoluttverdi går pilen ut av boksen.
Høyrepil går fra slutten av telleren til nevneren og fra slutten av nevneren ut av brøken.
Opp og ned bytter mellom teller og nevner. Innlimt tekst og tekst fra motoren følger vanlig regnerekkefølge.

- Rust eier syntaksen. Feltet sender sin LaTeX til `latex_to_input {latex} -> {text}`, som gjør den
  om til dagens tekstsyntaks; teksten går så til `cas_eval` og lagres som før. Filformat og angre
  lagrer bare tekst. Ukjent eller ødelagt LaTeX gir en kodet feil (`latex.unknownCommand`,
  `latex.unbalanced`, `latex.incomplete`); leseren gjetter aldri. Ordsplitting (`ab` → `a b`) gjør
  dagens leser, ikke LaTeX-leseren.
- Veien andre retning: `CasRowDto.inputLatex: string | null` er LaTeX feltet kan redigere, og
  `input_to_latex {text} -> {latex: string | null}` gir det samme for vilkårlig tekst (utkast,
  innliming). `null` betyr at teksten ikke kan parses (også desimalkomma, som CAS avviser) eller ikke
  kommer uendret tilbake. Hva feltet da gjør, eier UI-et. `CasRowDto.inputViewLatex` er
  visnings-LaTeX (KaTeX, utskrift, besvarelse) og kan ikke leses tilbake.
- Skrivingen prøver først navn tett inntil hverandre (`ab`, som MathLive skriver), så med `\,`
  mellom, og velger den første som leses tilbake likt med navnene som er definert nå (agentens
  forslag). Defineres et navn senere, kan samme LaTeX bety noe annet.
- Kjernen er `setika_expr::latex_input`: `latex_to_input` (lesing) og `input_latex`/`editable_latex`
  (skriving). Skrivingen tar kildeteksten med for å beholde `:=`, `:` og `==`, og sjekker selv at
  lesingen gir samme `Expr` tilbake, ellers `None`. `$n` skrives `\$n`.
- Testene `crates/setika-expr/tests/latex_input.rs` går gjennom MathLive-korpuset fra spiken og
  inndataene i parserens tester (`tests/data/`).

## Feil og meldinger

En feil er en kode med parametre (`setika_expr::Message`, laget med `msg!`). Tekstene står bare i
`ui/src/i18n/errors/{nb,nn,en}.json` under `error.<kode>`; Rust bygger inn bokmålsfilen, som gir
`Display` og reserveteksten. Gjennom rpc har alle feil formen `ErrorDto { code, params, message }`,
også avviste kommandoer, filfeil og `enginePanic`; felt- og inntastingsfeil legger til `field`
eller `start`/`end`. Grensesnittet oversetter med `errorText` og viser `message` for en kode det
ikke kjenner. En parameter er data (et navn, et tall) eller en annen melding, aldri en tekst på et
språk. `crates/setika-expr/tests/messages.rs` sjekker kodene i kildekoden mot katalogen, at alle
språk har de samme parametrene, og at ingen tekster er ubrukte. Tekst fra biblioteker og
operativsystemet sendes som den er (`raw`).

Språkvalget er ett enum, `setika_doc::Language`, i dokumentet, appinnstillingene og alle
kommandoer som tar et språk. (`setika_expr::commands::Language` sier hvilket språk en
kommandoskrivemåte hører til.)

**Tekst motoren selv skriver** (bindeord i betingede svar, «sann»/«usann», «Uten navn», foreslåtte
filnavn, eksamensloggen, CAS-eksporten, README i filene) er meldingskoder, skrevet på språket i
appvalgene. `Host` gir det til økten (`Session::set_language`), og `Session::format_scope` setter
det for tråden (`setika_expr::language_scope`), så koden skriver med `Message::localized`; uten
omfang gjelder bokmål. Svar regnes ut av dokumentet ved hvert bilde og følger derfor et språkbytte.
Kalkulatorens historikk (`panels/calculator/history.rs`, hos `Host`) regnes ikke ut på nytt, så hvert
svar har med de andre ordlydene (`CalcDto::translations`). Filens språk bytter aldri brukerens.

**I grensesnittet** går all tekst gjennom `t()`; `unit/i18n-text.test.mjs` (`pnpm -C ui unit`) finner
tekst som står utenfor. Tekst som kan stå framme når språket byttes (varsler, forklaringer ved felt), lagres som en
funksjon (`Wording`, `ui/src/shared/wording.ts`), ikke som en ferdig streng.

## Frontend-struktur

- App-velger (Suite-stil) med et fast oppsett per delapp (`PRESETS` i `ui/src/state/layout.ts`); bredden på første panel kan dras.
- **Startdelapp: CAS.** Elever begynner å skrive i den første flaten de ser, så den første er den de
  leverer fra. Rekkefølgen i delapp-raden (CAS, 3D, Regneark, Python, Sannsynlighet, Kalkulator) er
  `APPS` i `setika-api/src/settings.rs` (kontrakten gir den til `ui/src/generated/contract.ts`).
  Graf og Geometri er fjernet (brukerens valg 2026-12-09): grafer, verktøy, verditabell og
  Forklaring brukes i CAS-fanen, ved siden av grafikken. Delapper har ingen
  nummererte hurtigtaster; raden nås med Tab og piltaster, så tastaturrekkefølgen følger den
  visuelle. Appen husker ikke siste delapp. Delappen kommer fra dokumentet: et dokument med lagret
  oppsett åpnes i den delappen, og et dokument uten (første
  oppstart, «Nytt», eksamen) får `DEFAULT_APP` (`showDefaultApp` i `loadView`, `ui/src/state/prefs.ts`).
  `Layout::sub_app` er `Cas` når feltet mangler.
- **Én henting per åpning og bytte.** Etter at dokumentet eller oppgaven er byttet i motoren, henter
  `loadView` (`ui/src/state/prefs.ts`) innholdet én gang, etter flatebyttet (`restoringSurface` i
  `ui/src/state/layout.ts`); den som kaller, henter ikke selv. Grafikken ber ikke om tegnelister mens
  `loadView` pågår (`drawingHeld` i `ui/src/state/held.ts`), og opplest matematikk samles i ett
  `a11y_speech`-kall (`ui/src/shared/a11y.ts`). `ui/e2e/ytelse.test.mjs` låser antall kall.
- **Algebrapanelet (panel-id `algebra`) finnes ikke** (fjernet i bølge 3, [en-flate.md](en-flate.md)). 3D har
  CAS-panelet ved siden av rommet, og romverktøyene gir én CAS-rad per handling (`as_cas_row`).
  Egenskaper åpnes alltid i en dialog (agentens forslag 2026-12-09: «nærmest planet»).
  Objekter uten rad (fra Python eller regnearket) får en rad når filen åpnes (`give_loaded_rows`).
  `Field::Algebra` er borte (brukerens valg 2026-12-14): kommandohjelpen har feltene CAS, Kalkulator
  og Regneark, og en skrivemåte som lager figurobjekter (`CONSTRUCTION`, kort `KF` i registeret) gjelder
  i CAS når kommandoen ikke har egen CAS-form (`Field::accepts`). Egne verktøy foreslås i CAS.
  i18n-nøklene `algebra.list`/`algebra.makeSlider*` beholder det interne navnet. Kommandokategorien
  «Algebra» er faget, ikke flaten, og står.
- Paneler (`PANELS` i `ui/src/state/layout.ts`): CAS, Verditabell,
  Regneark, Grafikk, 3D, Sannsynlighet, Kalkulator, Forklaring (`protocol`) og Python.
- **Python-delappen** (`python`) er en Python-editor med Pyodide i en Web
  Worker, lagret i dokumentet (`python/` i `.setika`) og med «Send til grafikk» som lager punktlister
  og `Polylinje`. Den krever at vinduet er cross-origin-isolert (COOP/COEP i `tauri.conf.json`,
  Vite og e2e-serveren). Se [python.md](python.md), [python-kjoring.md](python-kjoring.md) og
  [python-selvtest.md](python-selvtest.md).
- Verktøylinje med verktøygrupper, inntastingsfelt med autoforslag, matematisk tastatur.
- Språk: norsk bokmål (standard), nynorsk og engelsk via i18n-filer.
- **Vindusbytte sender ikke inn** (F3, brukerens valg): et felt som sender inn på `blur`, må spørre
  `leftWithWindow(event)` i `ui/src/shared/windowFocus.ts` og la teksten stå når vinduet mistet fokus.
  Tekstfelt som sender inn med `change`, er dekket av `holdChangeOnWindowSwitch()` (installert i
  `index.tsx`) uten endring. Målt i WKWebView: ved vindusbytte kommer `change`, `blur` på feltet og
  `blur` på `window`, og aktivt element er fortsatt feltet; ingen `focusout` eller `visibilitychange`.

## CI

CI er slått av til lansering (CLAUDE.md). Sjekket mot GitHub 2026-12-19: `ci.yml` (Rust-sjekkene på
macOS og Linux og e2e i Chromium og WebKit, ved push, pull request og for hånd) og `slow-tests.yml`
(ignorerte og tidsfølsomme tester i release, mandager og for hånd) er deaktivert. Aktive, og bare
startet for hånd: `python-selftest.yml` ([python-selvtest.md](python-selvtest.md)), som også bygger
Windows-appen `ui/e2e-app` kjøres mot i VM-en på hermes ([windows-test.md](windows-test.md)), og
`windows-installer.yml` (installasjonspakken til samme VM). Det som stopper en feil før den når
`origin`, er G3 i `.githooks/pre-push`. Hvilke tester som kjøres når: CLAUDE.md («Tester») og
[TESTING.md](TESTING.md).

## Kvalitetskrav

Sjekkene før commit og push står i AGENTS.md («Før commit», «Tester»). Lint i `ui/` er oxlint
(`ui/.oxlintrc.json`) fordi det har Solid 2-reglene og typebevisste regler på TS 7, som
typescript-eslint ikke støtter; Biome formaterer bare
([lint-kartlegging.md](https://github.com/atseland/Setika/blob/e60195824393c612020bab6903b85bbc5fa56c4f/docs/review/2026-12-11/lint-kartlegging.md)).

## Faste regler

- Navneoppløsning (`xy` → `x*y` vs. definert `xy`) gjøres med `ParseContext` fra api/`Session`,
  som kjenner definerte navn.
- All numerikk (rotsøk, ekstremalpunkter, Newtons metode, numerisk integrasjon, grenseanslag,
  eliminasjon) ligger i num og regner på `f64`-funksjoner; cas bygger på num, ikke omvendt. Det cas eier selv, er veien fra
  symbolsk uttrykk til pålitelig flyttall (`cas/src/numeric.rs`), arbeidsbudsjettet (gis til søkene
  som en `Charge`) og feilmeldingene. num har to søk med ulike garantier og én
  integrasjon, se modulkommentarene i `num/src/search` og `num/src/quadrature`.
- `.setika` lagrer hvert objekts kanoniske tekst (`to_text`) + stil/metadata, ikke serialisert AST
  (unngår serde-rekursjonsgrense; formatet blir lesbart og stabilt). Objektene spilles av i
  avhengighetsrekkefølge; `toolDefinition` holder variantnavn og argumenter.
- Felt appen ikke kjenner, skrives tilbake: nye strukturer i `setika-doc` har
  `unknown: UnknownFields`, og det api skriver på nytt av konstruksjonen, går gjennom
  `setika-api/src/storage/preserved.rs` (der reglene står).
- Objektfunksjoner (`x(A)`, `Distance(A,B)`, `Area(poly1)`) evalueres via `Env::call_expr`, som får
  uevaluerte argumenter før innebygde funksjoner. `ParseContext::define_point` gjør at `x(A)` blir
  et kall, mens `x(x+1)` og `x(a)` forblir multiplikasjon.
- Filer skrives kun til en sti brukeren har valgt, eller til appens datamappe (autolagring, nylige filer).
- Ingen sender syntetisk input til brukerens skrivebord. Grensesnittet verifiseres i headless
  nettleser mot ekte `Session` (`ui/e2e`, Chromium og WebKit), og i den ekte appen med WebDriver
  (`ui/e2e-app`, `pnpm -C ui e2e:app`). Featuren `e2e-webdriver` er bare for debug-bygg og skal aldri
  med i et bygg som sendes ut.

- **Én flate** (brukerens valg 2026-12-09, [en-flate.md](en-flate.md)): CAS-loggen eier objektene, og
  Utforsk, Graf og Geometri finnes ikke. Det som går mellom figuren og radene, skal være synlig:
  - Glidere lages bare eksplisitt. `Construction::input`/`edit_input` avviser navn som ikke er
    definert med `GeoError::UndefinedNames` (`geo.undefinedName(s)`, med navnene som liste), og
    `input_with`/`edit_input_with` med `Sliders::Create` lager dem i samme angresteg. Feilen er en
    tørrkjøring: den samme koden lager gliderne og rulles tilbake, så navnene er nøyaktig dem
    valget ville laget, og en feil som ellers ville kommet, kommer først. Grensesnittets knapp
    «Lag glidere a, b» viser raden på nytt med `createSliders` (`cas_show`). Filer, angre, sikkerhetskopi og egne verktøy går utenom `input`
    og er uberørt.
  - En CAS-rad som bruker navn hentet fra dokumentets objekter, merkes med
    `CasRowDto.from_figure` («Fra figuren: a = 1, b = 1»). Merket regnes ut av de samme oppslagene
    som svaret, og følger derfor verdiene.
  - **Rekursive følger** i CAS-rader (`a(n) := Følge(2a(n-1) + 3a(n-2), a(1) = 2, a(2) = 4; n >= 3)`, med
    `n >= k` valgfri, eller `a(1) := 2` og `a(n) := …` på hver sin rad). Skrivemåten eies av
    `setika_expr::sequence` (formen er `Expr::Assign` med en liste som verdi, og
    `Expr::Equation` for `a(1) := 2`; ingen egen AST-variant). `cas/sequences.rs` samler radene
    til én `Sequence` per navn i `Definitions`, og motoren (`geo/symbolic/sequence.rs`, via
    `Binding::Sequence`) regner leddene eksakt, ett om gangen, til og med `MAX_INDEX` (1 000; skolebruk trenger sjelden mer, og store ledd vokser kvadratisk i tid).
    Radene vises som de står og regnes først ut når `a(k)` brukes; rekursive følger vises ikke i grafikken.
  - **Eksplisitte følger** (`a(n) := Følge(2n + 1)`) er funksjoner med et ledd til i definisjonsmengden: `n` er et helt tall.
    Kravet lages og kjennes igjen bare av `setika_expr::domain` (`whole`, `as_whole`, `split_whole`), og er skrevet som
    en ulikhet (`floor(n) >= n`), så det settes inn, avgjøres og følger med som resten av mengden. `Løs` tar det ut og
    siler løsningene (`command/counts.rs`, felles med antall ledd i en sum), kommandoene for tallinja sier nei
    (`symbolic/whole.rs`), og grafen er ett punkt per ledd (`graph/terms.rs`). Leser du en definisjonsmengde som et
    intervall, må du også ta stilling til `Bounds::whole`.
  - Kalkulatoren (`Session::calculate`) er frakoblet og leser ikke dokumentets objekter: den regner
    på et tomt dokument med dokumentets vinkelenhet. `a + b` med glidere `a` og `b` i figuren
    gir det samme som uten dem (`a + b`, uten verdi). Det er CAS som regner med figuren.
    Svaret, tegnene (`=`, `≈`), sann eller usann og feilene kommer fra radens egen utregning
    (`cas/rows/alone.rs` kaller `run`), og `tests/it/same_answer.rs` krever likt svar på de to flatene.
    `CalcReuse` sier om et tidligere svar er tilnærmet, så `ans` gir `≈` videre. Et svar med desimaltall
    eleven skrev (`1.5/7`), regnes videre eksakt.
  - Et felt utenfor radene som tar et tall (verdien til et verktøy, feltene i Sannsynlighet), leses av
    `cas/rows/field.rs` som en ny rad nederst, så tall fra radene (`a := 2`) kan stå der (D400).
    Definisjon i Egenskaper leses som raden objektet har, med radene over den, og raden beholder navnene. Raden
    verktøyet lager, skriver navnet (`Sirkel(A, a)`); Sannsynlighet beholder teksten i feltet. Et tall
    bare CAS-en kan regne ut, og et antall hjørner fra figuren (#185), står i raden som tallet. Trenger en figur
    et slikt tall (`Sirkel(P, s)` med `s := Integral(…)`), gir `cas/rows/figure_numbers.rs` det, likt i rader,
    felt og verktøy (#255).
    Regnearket bruker det ikke.

Dette finnes ett sted og skal ikke kopieres:

- **Tall som tekst** og «pene» delesteg til rutenett: `setika_expr::format` (`nice_step`).
- **Farger skrevet som hex:** `setika_geo::{hex_digits, long_hex}` (`#rgb` eller `#rrggbb`,
  lagres langt).
- **Eksportpaletten** (`PALETTE` og `INK` i `setika-api/src/render/svg.rs`, brukt av både SVG og PNG)
  følger det lyse temaet i CSS-variablene; en test i `svg.rs` sammenligner dem.
- **Mål og faste verdier grensesnittet og motoren deler** (`POINT_LABEL_PX`, `SLIDER_PX`,
  `KNOB_PX`, visningene, delappene, temaene, språkene, menyvalgene, forstavelsen til egne verktøy):
  `setika_api::contract`, som skriver dem til `ui/src/generated/`.
- **Klikkverktøyene** (navnet grensesnittet sender, verktøyet i motoren og hva det spør om når
  klikkene er gjort): `setika-api/src/toolbox.rs`. Spørsmålet følger med `ToolResult.asks`, og
  navnene skrives til `ui/src/generated/` (`ToolId`).
- **Celleadresser brukeren skriver** tolkes i motoren (`sheet_address`). Grensesnittet lager bare
  navn til celler og områder det alt har som tall (`cellName`/`rangeName`), og sender områder
  videre som grenser, ikke som tekst det må tolke igjen.
- **Base64:** `setika-api/src/render/base64.rs`.

Det som varer lenger enn én kommando utenom dokumentet, har hver sin type med private felt:
eksamenstilstanden (`exam::Exam`), animasjonseksporten (`animate::Exporter`), kalkulatorens
historikk (`calculator::History`, som eksamensstart tømmer), regnearkutklippet
(`sheet::clipboard::Clipboard`), verktøyet i bruk (`session` → `ActiveTool`) og filen dokumentet
hører til (`FileStatus`). `Host` og `Session` kaller metodene deres og rører ikke innholdet.

## Arbeidsflyt og parallelt arbeid

Roller, worktrees, tester og fletting står i CLAUDE.md. I tillegg:

- Ny kode får egne moduler (`setika-api/src/<funksjon>.rs` med egen `impl Session`, `rpc` og en
  `Route` i `commands.rs`; `ui/src/components/`; `ui/src/styles/<funksjon>.css`) og egne tester. I
  delte filer endres bare det oppgaven trenger.
- Kommentarer og overskrifter beskriver innholdet. Ikke merk kode med grennavn, bølger eller
  funn-numre; det står i git-loggen.
- Nye avhengigheter i rotens `[workspace.dependencies]` avklares med orkestratoren.
- Konflikter i `Cargo.lock` løses ved å ta én side og kjøre `cargo build`; konflikter i
  `ui/src/generated/` ved å skrive filene på nytt (se kontrakten under).

## Eksamensmodus

Reglene håndheves i Rust; `docs/eksamensmodus.md` sier hva modusen gjør og ikke gjør.

- **Eksamensmodus er på i appen (D351).** Flagget er `contract::EXAM_MODE_ENABLED`. Webappen har eksamensprofilen (`?profil=`, `Host::set_exam_profile`). Se `docs/eksamensmodus.md`.
- **Hva eksamen tillater** står samlet i `setika-api/src/exam_policy.rs`: `ExamRules` (som også
  grensesnittet får, i `ExamStatus`) og vindusreglene i `exam_policy/window.rs`. Tilstanden og
  loggen ligger i `assignments/exam.rs`: tilstanden og overgangene i `assignments/exam/state.rs`,
  hendelsene og teksten i `assignments/exam/record.rs`. Motoren, `src-tauri/src/exam.rs` og grensesnittet spør reglene og
  avgjør ingenting selv; en ny begrensning føres inn der.
- **Ingen kommando som leser en fil, kjører under en eksamen**, og en eksamen kan ikke starte mens en
  filkommando pågår. En ny filkommando føres i tabellen i `storage/files.rs` som lesende eller skrivende;
  en ukjent regnes som lesende.
- **Fritekst fra før eksamen holdes utenfor** (aksetitler i appvalgene,
  verktøybiblioteket). Ny tekst som lagres utenfor dokumentet, må vurderes på samme måte
  (`Host::exam_hides_stored_text`).
- Dokumentet kan ikke lukkes under en eksamen; forsøket loggføres.

## Kommandoregisteret

`setika_expr::commands::COMMANDS` er den **eneste** tabellen over kommandonavn: operasjonen
(`Op`, som også sier hvilken motor som eier den), skrivemåtene med språk, antall argumenter,
parametertypene til konstruksjonsvariantene og signaturene CAS viser ved feil bruk. Den ligger i
expr fordi leksikalanalysen er den laveste som trenger den.

- Leksikalanalysen, CAS, geometrien (plan, rom, lister, vektorer, regresjon, handlinger med mer),
  fordelingene i num, regnearket og opplesningen slår opp der. En motor kobler `Op` til sin egen
  utregning med en uttømmende `match`.
- Deler flere eiere et navn (`Normal`, `Vektor`, `Median` …), sier `PRECEDENCE` hvem som spørres
  først; hver svarer ut fra argumentene, og i geometrien går valget gjennom
  `setika_geo::command::reaches`. `setika-geo/tests/shared_names.rs` har et tilfelle for hvert
  delt navn. Rekkefølgen motorene får et helt uttrykk i (symbolsk, rom, lister, vektorer, i
  `expression::check` og utregningen) står fortsatt i koden der, siden den også gjelder uttrykk uten
  kommandonavn.
- To skrivemåter som bare skiller seg i store og små bokstaver, betyr det samme (testet i `commands.rs`, `spellings_differing_only_in_case_mean_the_same`); `find` er nøyaktig og `find_any_case` ignorerer bokstavene. Brukerens egne navn går foran.
- Foran `(` leses et kommandonavn uten forskjell på store og små bokstaver og får den
  registrerte skrivemåten (`ParseContext::define_command`); finnes flere, vinner den første med stor
  forbokstav, så rekkefølgen i tabellen teller. Geometrien og fordelingene slår deretter opp
  nøyaktig, CAS og regnearket uten forskjell.
- Hjelpetekstene (`setika-api/src/commands_help/registry/`), en fil per seksjon, skriver navnene selv; testene der
  holder navn, signaturer og antall argumenter i takt med tabellen.
- `setika-expr/tests/single_source.rs` feiler hvis en kildefil skriver et norsk eller felles kommandonavn som
  egen streng. Unntakene (ord brukt i en annen betydning) står i testen.

Ny kommando: en rad i `COMMANDS` (og en variant i operasjonen), grenen i motoren, og en oppføring
med hjelpetekst i registeret.

De **innebygde funksjonene** (`sin`, `ln`, `nCr` …) er ikke kommandoer; de står i
`setika-expr/src/builtins.rs`. Hvilke som tar eller gir en vinkel (`takes_angle`, `gives_angle`),
leses derfra av evaluatoren og av `setika_geo::angles`.

Parseren i expr er delt etter ansvar: `lexer/` (navnekontekst, ord, tall og tekst, tegn, og
reglene for differensiallikninger) og `parser/` (presedenskjernen, operandene, funksjonskallene og
`definition.rs`, der alt som avgjør om noe er en tilordning, står). Regnearket, som må dele
formelteksten selv, bruker tegnklassene i `setika_expr::lexical`.

Polynomer med flyttallskoeffisienter ganges ut ett sted, `setika_expr::polynomial`: plan i 3D,
linjer, kjeglesnitt og polynomsøk bruker den. Et 3D-uttrykk er et plan bare når det, med
brukerfunksjonene satt inn, ganges ut til første grad i x, y, z; det prøves ikke i enkeltpunkter.
Hvilke likninger som får *typen* plan eller linje, avgjøres av gradreglene i geometriens
`polynomial.rs` (et plan skrives uten potenser og funksjonskall av koordinatene).

Andre ting geometrien har ett sted: hvem som tar et helt uttrykk (`engines.rs`: rom, vektor og liste,
i rekkefølgen i `commands::PRECEDENCE`; den symbolske motoren spørres først, og leser delte navn i
samme rekkefølge), polynomgrad og koeffisienter (`polynomial.rs`), gjennomgangene
av avhengighetsgrafen (`dependencies.rs`) og tilstandsmaskinen klikkverktøyene deler (`picks.rs`:
`Clicks` tar imot valgene, hvert verktøy svarer gjennom `Rules`, og et verktøy i bruk er en
`Session`). Verktøylinja og egne verktøy deler dessuten klikkgangen i planet (`PlaneRules`).
Verktøylinja i planet ligger i `tools/` (hva hvert verktøy tar imot, hva et klikk traff, og hva
valgene blir til). Typesjekk og
utregning av definisjonene går gjennom to uttømmende `match`-er i `compute.rs`, med en modul per
familie under `compute/`.

## Navngitte likninger og skrevne argumenter (inntastingsspråket i planet)

**Navn.** `navn: verdi` tolkes til `Expr::Assign` uten parametre, samme form som `:=` gir; det er
ingen egen AST-variant. Kanonisk tekst bruker kolon når verdien er en likning, ulikhet eller et
logisk uttrykk (`k: x^2 + y^2 = 4`), ellers `=`. Objektet lagrer fortsatt den nakne likningen som
definisjon. At brukeren har valgt navnet (ved inntasting eller navnebytte) står i
`GeoObject::named`; da skriver `definition_expr` navnet foran. I `.setika` bæres valget av
definisjonsteksten, så formatet er uendret.

**Skrevne argumenter.** Der en 2D-kommando venter et objekt, kan det stå et uttrykk: punkt, tall,
likning, funksjonsuttrykk eller en annen kommando. Da blir definisjonen
`Definition::Inline`: variantnavnet og argumentene slik de ville blitt lagret, med uttrykkene stående
på objektenes plasser. Det lages **ingen skjulte objekter**. For typesjekk og utregning bygges en
kladd av tilstanden (`setika_geo::inline`), der hvert uttrykk blir et midlertidig objekt, og de
vanlige reglene brukes der. Dermed:

- angre, sletting og navnebytte behandler objektet som alle andre; foreldrene er de navngitte
  objektene uttrykkene viser til;
- lagring skriver det vanlige verktøynavnet og argumenttekstene, og et argument som ikke er et navn
  på en objektplass gir `Inline` igjen ved lasting;
- skrevne punkter er ikke objekter og kan derfor ikke dras; `PunktPå` på en skrevet kurve kan
  dras langs den;
- en nøstet kommando må stå for én løsning. Den skrives tilbake med alle argumenter, også
  løsningsnummeret, så tolkningen ikke endrer seg når verdiene gjør det.

Målefunksjoner i tall (`2*Avstand((0, 0), A)`) tar de samme argumentene, men ikke inne i
funksjoner, der kladden måtte bygges for hver `x`. Kladden (`State::draft`) deler objekt- og
navnetabellen med tilstanden; de midlertidige objektene og navnene står ved siden av
(`object_table.rs`), så prisen ikke vokser med antall objekter. Tallene måles av
`setika-geo/tests/perf.rs`.


## Lister, vektorregning og regresjon

Ingen nye `Definition`- eller `ObjectKind`-varianter: alt er vanlige uttrykk (`Definition::Expression`),
så lagring, angring og navnebytte følger med.

- **Lister** (`setika_geo::lists`) virker på leddene som uttrykk, så `{A, B, g}` og kommandoer på den
  følger objektene. Den symbolske motoren bruker de samme reglene eksakt (CAS-rader). `Lengde`, `Sum`,
  `max` og de andre oppsummeringene er listekommandoer bare når argumentet er en liste.
- **Vektorregning** (`vectors`) skrives om til komponentuttrykk med `x(…)`/`y(…)`, i rommet også
  `z(…)`, og regnes ut av den felles evaluatoren. Antall komponenter følger konstruksjonens dimensjon
  (to i planet, tre i rommet), så `A + 2*[1, 1, 1]` og `r(t) := A + t*[1, 1, 1]` følger punktet i
  rommet som i planet (E88). Utregnede vektorer tegnes fra origo. Inne i en funksjon (`f(x) = …`) må
  vektorregningen stå i en kommando (`Skalarprodukt(u, v)`), ikke som `u·v`.
- **Regresjon** (`fit`) regnes ut av den symbolske motoren; svaret er funksjonen tilpasset punktene slik
  de står nå. Modellene ligger i `setika-num/src/regression/` (`linear_model`, `lm`, `sine`), koblingen
  til uttrykk og egen modell (`RegModell`, lineær i konstantene) i `setika-geo/src/fit.rs`.
  `regression/nonlinear.rs` (ekte minste kvadrater, Q14) er skyggekode med tester, ikke koblet inn.
  Kommandonavnene står i `COMMANDS` (`Op::Regression`).
- **Regresjonsvisningen** i CAS-panelet (`Drill` `regression`): tre steg (x/y-tabell, modellvalget `ModelPicker.tsx` og modellen),
  stiplet forhåndsvisning og «Velg denne modellen». Motorsiden er `setika-api/src/panels/regression.rs`
  (`regression_*`), som prøver modellene i en kopi av konstruksjonen; grensesnittet er
  `ui/src/components/sheet/RegressionPanel.tsx` og `ui/src/sheet/regression.ts`. Valg og det som er åpent:
  [regresjon.md](regresjon.md).
- **Diagram til grafikk** (`setika-api/src/panels/sheet/graphics.rs`): `sheet_chart_figure` gir
  punktene figuren rammes inn etter, eller hvorfor diagrammet ikke kan sendes;
  `sheet_chart_to_graphics` legger inn objektene og oppgavens visningsvalg (aksenavn, målestokk) som
  ett angresteg (`Construction::remember_document_in_last_step`). Har oppgaven 2D-objekter fra før
  (`Session::has_plane_figures`), står valgene. Histogrammet får bildeteksten som objektetikett, og
  `render/draw.rs` `caption` plasserer den for strekfigurer: ved det høyeste synlige punktet, til
  høyre for y-aksen når teksten får plass der, og ikke når y-aksen har samme navn
  (`drop_captions_repeating_the_axis`, agentens valg). Linjediagrammet er koblet til
  cellene, histogrammet er en kopi ([besvarelse.md](besvarelse.md) «Diagrammer og Excel»).
- **Ja/nei-svar** (`ErParallell`, `ErVinkelrett`) er tallet 1 eller 0, vist som sann/usann.
- **`Normal`** står i registeret to ganger og tolkes etter argumentene: med tall er det
  `Normalfordeling`, med geometri `Vinkelrett`. Slike dobbeltnavn må stå i `DISPATCHED` i
  `commands_help/tests.rs`.

## Differensiallikninger og matriser

- `LøsODE` ligger i `setika-cas` (`ode/`). Geometrilaget holder `y`, `y'`, `y''`, variabelen og
  kall som `y(0)` utenfor innsettingen av definisjoner.
- `NLøsODE` og `Retningsfelt` er vanlige uttrykk (`setika_geo::ode`); numerikken er i
  `setika_num::ode`. `Retningsfelt` og `NLøsODE` **uten sluttverdi** har typen kurve og samples
  over utsnittet (`solve_ivp`, polylinjer).
- `NLøsODE(y' = f(x, y); x0, y0, x1)` **med sluttverdi** er et sted (`ObjectKind::Locus`, verdien
  `GeoValue::Locus`), koblet på gjennom `setika_geo::paths` (`Source::Ode`, sjekket av
  `ode::ends`) og regnet ut i beregningssteget uavhengig av utsnittet (`solve_path`). Dermed gjelder
  `PunktPå`, dra langs, `Skjæring`, `Verdi(sted, x)` og `Punkter(sted)`.
  - Løseren er den samme adaptive Dormand–Prince 5(4). Mellom to skritt legges det inn punkter fra
    kubisk Hermite-interpolasjon, så mange som trengs for at ingen korde avviker synlig; antallet og
    toleransene står i `setika_num::ode` (`Effort`). Kurven stopper ved en singularitet eller når den
    vokser langt forbi startskalaen.
  - **Grov og fin:** under en bevegelse (`deferred.active`) regnes en grov løsning (løsere
    toleranse, færre skritt), objektet står i `pending` (`paths::mark_pending` fra
    `State::refresh`), og `catch_up` ved slipp regner den fine ut. Begge er begrenset av antall
    skritt, ikke av klokka, så den fine kurven avhenger bare av innholdet. Skrevet rett inn som
    argument (`Verdi(NLøsODE(…), x)`) regnes den alltid fint.
- Matriser har typen `ObjectKind::Matrix`; verdien regnes eksakt av den symbolske motoren
  (`setika_geo::matrices` avgjør typen).
- Tolken leser alltid `dy/dx` og `d^2y/dx^2` som `y'(x)` og `y''(x)` (med mindre `d`, `dy` eller `dx`
  er definert), og i uttrykk med `y'` er `y(0)` etter et komma en betingelse, mens `y (1 - y)` er et
  produkt.
- `ParseContext::read_numbered_names_as_factors` (satt av konstruksjonen) gjør `K0 (…)` til et
  produkt når `K0` ikke er en funksjon.

## Dynamisk geometri: steder, spor, forklaring og farger

- **Punkt på en graf** (`PunktPå(f, 1)`, verktøyene «Punkt» og «Punkt på objekt», `Definition::PointOnObject`; valgene under er forslag fra implementereren, ikke brukerens):
  en funksjon eller en likning som kan leses som `y = f(x)` er en bærer (`ObjectKind::is_path`;
  `graph::carries` avgjør at den er en graf, en implisitt likning er ikke det). Parameteren er `x`,
  og punktet er `(x, f(x))`; en endret `f` flytter punktet, og filformatet er uendret. Å dra
  projiserer loddrett (`x` fra pekeren, `graph::project`) og holder punktet innenfor
  definisjonsmengden: utenfor går det til nærmeste ende, ved en åpen ende like innenfor (blir
  stående når grafen vokser uten grense mot enden), og der
  grafen ikke har verdi uten oppgitt definisjonsmengde (`sqrt(x)` for negativ `x`) blir punktet
  stående. `compute::point_on` og `compute::project_on` er inngangen for alle bærere; de som
  trenger tilstanden (graf) og de som bare trenger verdien (kurver) skilles der. Tangentverktøyet
  på en graf (`tools/build.rs`) legger inn kommandoen `Tangent(punkt, f)` (CAS-motoren), så linjen
  følger både punktet og funksjonen. Krymper definisjonsmengden forbi punktet, står det ved
  nærmeste ende når den er med i mengden (`graph::point_at`), ellers er det udefinert; `x` beholdes, så punktet går tilbake når
  mengden blir stor nok igjen. Punktet kan animeres og drive `GeometriskSted`
  (`graph::span`): animasjonen går mellom endene av en lukket definisjonsmengde, ellers over
  utsnittet; stedet går over en lukket mengde, ellers over hele tallinja fra enden (`Domain::Positive`)
  eller fra null (`Domain::Unbounded`), så det ikke avhenger av utsnittet. En implisitt kurve (en
  likning som ikke er en graf, `x^3 + y^3 = 6x y`) bærer punkter med egen definisjon,
  `PointOnImplicit { object, x, y }` (`graph/implicit.rs`): `(x, y)` er et anker, og punktet er
  der Newton langs gradienten fra ankeret treffer kurven. Ankeret skrives bare når punktet settes
  eller dras (til punktet pekeren førte til), så punktet følger kurven når en glider endrer den og
  kommer tilbake når glideren gjør det; finner Newton ikke kurven, er punktet udefinert, og ved
  draing står det. Punktverktøyet og «Punkt på objekt» lager det; skrevet er det `PunktPå(k, a)`
  (punktet med `x = a` og `y` nærmest 0, ellers `geo.implicitPointNotFound`; uten fortegnsskift i `F`
  godtas et punkt bare når CAS finner det eksakt, for ingen terskel skiller et berøringspunkt fra et
  minimum nær null, #6) eller `PunktPå(k, x, y)`
  med ankeret, som er formen det lagres og vises i. Punktet animeres ikke og driver ikke
  `GeometriskSted` (`geo.locusImplicit`): kurven har ingen parameter å følge. `Punkt(c)` i CAS for
  en bane i planet (sirkel, kjeglesnitt, linje, graf, implisitt kurve) skrives om til
  `PunktPå(c, 0)` (`cas/rows/curve_points.rs`), som `Punkt(r)` for en kurvefunksjon blir
  `Punkt(r(a))`. Ligger det et punkt i figuren på stedet, eller mangler kurven verdi der, skrives et
  annet sted (`Construction::free_place`, #280; agentens forslag). Valgene i E21 (2) (x-frøet, `PunktPå(c, 0)` og at et punkt på en tallfunksjon
  `Punkt(f)` nå er et punkt på grafen) er forslag fra sporet `vektor` 2026-12-17. Om `P` ligger på kurven, avgjør `setika_cas::position` for
  både raden og figuren (`conic/place.rs`): tallene slik de er skrevet, og toleransen bare når et av dem er
  et desimaltall eller ikke er kjent eksakt. `Tangent(P, f)` med `P` utenfor grafen gir
  tangentene gjennom punktet (`command/run.rs::tangents_through` i setika-cas): røringspunktene `a`
  løser `f(a) + f'(a)·(x₀ − a) = y₀`, like linjer telles én gang, og bare et endelig sett røtter
  godtas (ellers `cas.tangentsFromPoint`).
  Valgene i E21 (1) og (4) er agentens (spor geo 2026-12-16).

- **Geometrisk sted** (`Definition::Locus`, `setika_geo::locus`) regnes ut av geometrikjernen og
  lagres som polylinjer i verdien. Samplingen skjer i en kladd med bare det punktet bygger på, med
  grafsøkenes deling slått av. Kurven huskes til noe den bygger på endres (driverens egen verdi teller
  ikke). Under en bevegelse samples den grovt og står i `pending`; slippet gir den fine kurven. Den
  fine kurven begrenses av antall utregninger (færre når kjeden går gjennom den symbolske motoren),
  ikke av klokka, så den avhenger bare av innholdet. Tidsgrensen er en nødbrems som forkaster hele
  kurven; den prøves én gang til, og deretter står stedet udefinert til noe det bygger på endres.
- **Et sted er en bane** (`setika_geo::polyline`): alt bygger på verdien `GeoValue::Locus`
  (`Vec<Vec<Point2>>`), ikke på kilden, så andre kilder som gir samme verdi får bane og skjæring med
  det samme. Punkt på stedet (`PunktPå`, dra langs) lagrer parameteren som andel 0 til 1 av samlet
  buelengde over alle grener (går rundt for en lukket gren), så den tåler ny sampling. Skjæringsnummeret
  (`Skjæring(sted, X, n)`, `Definition::Intersection`/`GraphIntersection`) er plasseringen etter `x`
  stigende, så `y`: nr. 1 er punktet lengst til venstre. Stedet kan ikke speiles, roteres osv.
- **Uttrykk som gir et sted** (`setika_geo::paths`): `Polylinje(liste)` er et vanlig uttrykk
  (`Definition::Expression`) med typen `ObjectKind::Locus` og verdien `GeoValue::Locus`, regnet ut
  i beregningssteget av foreldrene (ikke av utsnittet). Lagring, angring og navnebytte følger
  uttrykket. Et udefinert punkt i listen deler kurven i grener. En ny kilde (`NLøsODE` med
  sluttverdi er den andre) kobles på med en rad i registeret (`Op::Path`) om kommandoen ikke allerede
  står der, en variant i `paths::Source` og grenene `check`/`lines` der; `engines.rs` spør `paths` for alle uttrykk. Kommandoer som tar et
  sted (`Verdi`, `Punkter`) bruker `paths::check_locus`/`lines`, så navnet på et sted og en kilde
  skrevet rett inn virker likt.
- **`Verdi(sted, x)`** er y ved `x` med rett linje mellom nabopunktene (`polyline::value_at`), og
  regnes som en målefunksjon (også inne i `Følge`). Kurven er en **graf** når hver gren har
  strengt stigende eller strengt synkende x (ingen loddrette stykker) og grenenes x-områder ikke
  overlapper (de kan møtes i ett punkt med samme y). Ellers, og utenfor punktenes x-område, er
  verdien udefinert; inntasting og redigering sier hvorfor (`locus.notGraph`, `locus.noValue`),
  mens åpning av en fil aldri feiler på det. `x` kan ikke bruke funksjonsvariabelen
  (`f(x) = Verdi(s, x)` regnes ikke ut); lag jevne x-verdier med `Følge(Verdi(s, k); 0 <= k <= 4)`.
- **`Punkter(sted)`** er punktene til stedet som liste, alle grener etter hverandre (samme
  kommando som `Punkter(xer, yer)`). I den symbolske motoren står et sted for den samme listen,
  så `RegLin(Punkter(sted))` virker. Punktene fra en numerisk differensiallikning er ujevnt
  fordelt (tette der kurven krummer).
- **Spor** er en egenskap (`Look::trace`, angres og lagres), mens selve sporet ligger i
  `Session` (`setika-api/src/render/trace.rs`) utenfor angreloggen. Det fylles av kallene som flytter noe,
  ikke av tegningen, og lagres bare med «behold i fila».
- **Konstruksjonsforklaringen** (`protocol.rs`) følger `topological_order`. Hvilket steg grafikkfeltet
  viser, er visningstilstand; ny inntasting eller et verktøyklikk viser alt igjen. Verdien i hvert steg
  er svaret fra CAS-raden som viser objektet (`names::lines_in_rows`), ikke tallene i Egenskaper.
- **Dynamisk farge** (`Look::color_rule`) er uttrykk som regnes ut ved tegning, som synlighetsvilkåret
  ikke en avhengighet. `Farge`, `Vis`, `Skjul` og `SettVerdi` endrer objekter og lager ingen nye.
- **Tekster med verdier** (`setika_geo::text`): `%navn` og `%Funksjon(…)` i teksten gjør objektene
  til foreldre; tallene formateres i api-laget.
- **Dokumentets `dynamics`-felt** (beholdte spor) tolkes bare av api-laget. Objektenes egne valg
  (spor, stoppunkt, fargeuttrykk) står i `toolDefinition`.

## Egendefinerte verktøy og animasjonseksport

- **Verktøyet er en mal** (`setika_geo::macros`): inndata som plassholdere og leddene mellom
  inndata og utdata på lagringsformen (variantnavn og tekst, aldri serialisert AST). Inndata må
  skjære alle veier til frie punkter; andre frie objekter (tall, funksjoner) blir konstanter.
- **Bruk lager vanlige objekter.** Mellomleddene settes inn i utdataene som skrevne argumenter
  (`Definition::Inline`), uten skjulte objekter. Lar det seg ikke skrive (sted, tekst eller funksjon
  med mellomledd), eller gir den skrevne formen noe annet enn leddene hver for seg, lages
  mellomleddene som skjulte hjelpeobjekter. Dokumentet avhenger derfor aldri av at verktøyet finnes:
  å slette eller endre et verktøy rører ingen objekter. Ingen ny `Definition`-variant.
- **Kommandoformen** `M = Navn(A, B)` leses av api-laget før parseren; argumentene er objektnavn, og
  kallet må stå alene. Navnet kan ikke være en innebygd kommando. Verktøyene står ikke i
  `commands_help`-registeret; autoforslagene merker dem `tool`.
- **Lagring:** dokumentets verktøy i `customTools` i `.setika`, appens bibliotek i `tools.json` i
  datamappen, deling som `.setikaverktøy` (zip med `tools.json`). Dokumentets går foran bibliotekets.
  Verktøyendringer er ikke i angreloggen. Under eksamen er biblioteket skjult og import sperret.
- **Animasjonseksport** (`animate`, `raster`): tegnelisten rasteriseres i Rust med `tiny-skia` (uten
  SIMD) og medfølgende skrifter ([lisenser](lisenser-skrifter.md)); `raster.rs` og `svg.rs` er hver
  sin `Surface` i `shapes.rs`, der mål, punktformer og hvilke deler hvert tegneelement består av
  står ett sted. Motoren kjører én kommando om gangen, så eksporten er en jobb:
  `anim_start` tar et øyeblikksbilde, `anim_step` tegner noen bilder om gangen (framdrift og avbryt),
  `anim_save` skriver GIF eller PNG-zip dit brukeren velger. Spor tegnes ikke i animasjonen.

## Filer, grenser og appdata

- **Filformatet** står i `FormatVersion::CURRENT` (`setika-doc/src/model.rs`), med hva hver
  underversjon la til i doc-kommentaren der. Filer i 2.x avvises med en lesbar melding.
- **Python per deloppgave (B22 A5).** `Task::python` er et kart fra nøkkel til `PythonProgram`;
  nøkkelen er `""` (programmet uten deloppgave) eller en bokstav a–z. Koden ligger i arkivet
  (`python/<nr>/main.py` eller `python/<nr>/<bokstav>/main.py`); utskriften og et fingeravtrykk av
  koden den kom fra (`PythonRun`, FNV-1a 64) ligger i `document.json`, så de ikke kan skilles.
  «Utdatert» er avledet i Rust (`PythonProgram::outdated`), aldri et flagg fra panelet:
  fingeravtrykket i lagret kjøring er ulikt koden som står nå. `python_set_run` lagrer bare
  utskriften og fingeravtrykket av koden som ble kjørt, ikke koden, så en kjøring som er ferdig
  sent ikke overskriver ny skriving. Utskrift over 1 MiB avvises (`python.outputTooLarge`).
  **Bilder (B26):** `PythonRun::images` (`PythonImage`: bredde, høyde, alternativtekst) hører til
  kjøringen; PNG-bytene er `#[serde(skip)]` og ligger i arkivet som
  `python/<nr>[/<bokstav>]/figur-<i>.png` (lagret uten komprimering). Bredde og høyde leses fra
  PNG-hodet, id er fingeravtrykk av bytene. `python_set_run` tar utskrift og bilder samlet og
  avviser hele kjøringen over grensene (`MAX_PYTHON_IMAGES` 10, `MAX_PYTHON_IMAGE_BYTES` 8 MiB;
  en avvist kjøring gjør den forrige utdatert). `DeliveryPython::images` bærer bare metadata;
  bytene hentes med `answer_python_image` (kilde, bokstav, id; `python.imageGone` om kjøringen er
  byttet).
  Visningen kortes i Rust (`clip_output`: over 20 linjer gir 5 første, antall utelatt og 5 siste;
  lagret utskrift er hel). Bokstavene i Python-programmene teller som deloppgaver i `subtasks()`,
  og `rename_subtask` flytter programmet (angre flytter det tilbake; `python.mergeConflict` når
  begge har kode). `delivered()` leverer `DeliveryTask::python` (kode, kortet utskrift, utdatert)
  per bokstav for de oppgavene som har krysset av for Python.
- **Sannsynlighetspanelet har én fane per deloppgave (D346).** `Task::probability` er panelets
  tilstand som JSON: `Panel { selected, tabs: [Tab { letter, settings }] }` i
  `setika-api/src/probability/dto.rs`, sjekket av `Panel::check` (`probability.badTabs`) før den
  lagres. `probability_settings` gir panelet og `probability_save { panel }` lagrer det som ett
  angresteg. «Sett inn i besvarelsen» lager ingen CAS-rad: grensesnittet tegner grafikkfeltet som
  PNG (`ui/src/probability/image.ts`) og legger det inn med `answer_add_image` i deloppgaven fanen
  hører til (D341 Q26–27). Grafen fra Rust har områdene (`Chart::shades`) og klammene med
  sannsynligheten (`Chart::marks`); en hypotesetest gir fordelingen under H₀, grafen med området
  som gir p-verdien, og kommandoen som gir p-verdien i CAS.
- **Regnearkets formler leses med `setika_expr::parse_formula_with`**, uten e-notasjon i parseren:
  skanneren i regnearket (`Piece::Exponent`) avgjør om `2e-3` i en formel er tvetydig.

- **Alt som kan lagres, skal kunne åpnes.** Det brukeren skriver tolkes med `parse`/`parse_with`; tekst
  fra filer med `parse_stored`, som har romsligere grenser (lengde, tegnenheter, nøsting og høyden på
  syntakstreet; lange lister gjør treet bredt, ikke dypt). Før et dokument lagres til fil, tolkes
  alle tekstene på nytt (`document::check_saveable`); går det ikke, blir den gamle fila stående.
  Sikkerhetskopien skrives uten denne kontrollen (den ville kostet for mye hver gang). Kode som
  tolker lagret kanonisk tekst, skal bruke `parse_stored`.
- **Ressursgrenser** (`setika-doc/src/limits.rs`) gjelder både ved lesing og lagring.
- **Skriving:** all appdata og alle eksporter går gjennom `setika_doc::write_atomic`. En uleselig
  fil i datamappen flyttes til `*.damaged` og meldes til grensesnittet (`app_notices`); lar den seg
  ikke flytte, overskrives den ikke. Kan bare noe av en fil leses, flyttes originalen til side og
  det leselige skrives tilbake.
- En sikkerhetskopi fra forrige kjøring fjernes bare når brukeren har svart (`Host::recover`).
- **Hver økt har sin egen sikkerhetskopi** (`setika_doc::Autosave` i `setika-doc/src/recovery.rs`, eid av `storage/backup.rs`): `autosave-<id>.setika`
  i datamappen, eid av en lås (`autosave-<id>.lock`, `File::try_lock`) som operativsystemet slipper
  når økten slutter, også ved krasj. Ved oppstart er bare kopier der låsen kan tas, foreldreløse
  (`setika_doc::orphans`); den eldste overtas (feltet `pending` i `Backup`) og tilbys. Når eleven har svart
  («Forkast» eller «Gjenopprett»), tilbys den neste i samme økt (E26 (1)). Er arbeidet ulagret da,
  ber `RecoveryDialog` om å lagre det før neste gjenopprettes, så det ikke erstattes. Kopien som
  gjenopprettes, blir øktens egen; den forrige egne kopien blir foreldreløs og tilbys igjen. Dermed kan to økter mot samme datamappe aldri tilby eller slette
  hverandres kopi. På filsystemer uten låser (noen nettverksmapper) er en kopi foreldreløs bare når
  prosessen med PID-en i navnet bevislig er borte på denne maskinen, og det samme gjelder en kopi uten
  låsfil (`takeable`, `orphans`). En økt på en annen maskin mot samme mappe kan ikke sjekkes slik.
  En kopi som ikke kan overtas, blir liggende som `autosave-<id>.setika` i datamappen (`app_data_dir`:
  `~/Library/Application Support/no.setika.desktop/` på macOS, `%APPDATA%\no.setika.desktop\` på Windows,
  `~/.local/share/no.setika.desktop/` på Linux) og kan åpnes som en vanlig fil; den slettes aldri uten at
  brukeren har svart.
- **Gjenopprettet dokument husker mappen** (forslag fra implementereren, W18 / T1-C-3): kopien har
  feltet `recoveredFrom` (stien til fila dokumentet hadde, i `metadata`; bare i sikkerhetskopien).
  Etter «Gjenopprett» har dokumentet fortsatt ingen fil (`Host::path` er `None`), så Ctrl+S
  spør hvor, men velgeren starter i mappen til den gamle fila (`Host::save_dialog_dir`) og foreslår
  navnet. Ingenting skrives før brukeren har valgt, og feltet fjernes fra dokumentet ved gjenoppretting,
  så det ikke havner i filene som lagres. Ny og Åpne glemmer det.
- **Lagring skriver over uten å sjekke** om fila er endret utenfra siden den ble åpnet (Q22,
  brukerens valg 2026-12-15), i skrivebordsappen og i webappen.
- Dype trær behandles rekursivt, så åpning, lagring og eksport kjøres på en tråd med stor stakk
  (`setika-api/src/storage/deep.rs`).
- Ukjente felt fra en nyere underversjon beholdes, også nede i dokumentet (unntakene står i
  `setika-api/tests/it/file_compat.rs` og `storage/preserved.rs`), og brukeren får beskjed.

## Skallet: motorkø, panic og avslutning

- **Én kjørende kopi** (Q22, brukerens valg 2026-12-15, `src-tauri/src/instance.rs`).
  `tauri-plugin-single-instance` registreres først: startes appen igjen, gir den nye prosessen
  argumentene til den som kjører og avslutter før `setup`, så den rører verken appdata eller
  sikkerhetskopier. Windows og Linux tar eierskapet atomisk i pluginen. macOS gjør ikke det
  (sokkelen bindes etter kontrollen), så der avgjør en fillås i datamappen eieren før pluginen
  settes opp; taperen sender argumentene selv, i pluginens format (derfor er versjonen låst til
  2.5.5), og kommer aldri inn i pluginen. Både argumentene og `RunEvent::Opened` (macOS) går til
  `launch::arrived`, som tar vinduet fram; grensesnittet henter stien (`launched_file`) og åpner den
  som vanlig og erstatter dokumentet, med spørsmål om ulagret arbeid (Q43 O1, brukerens valg
  2026-12-16: ikke ny fane eller flere dokumenter). Er det fila som alt er åpen
  (`setika_api::same_file`), kommer bare vinduet fram. Uten sesjonsbuss på Linux kan flere kopier
  kjøre.
- **Utviklingsbygg har egen identitet** (`no.setika.desktop.dev`, og dermed egen datamappe), så de
  aldri gir filer til eller avslutter for den installerte appen (forslag fra implementereren). e2e og
  selvtesten registrerer ikke pluginen, unntatt med `SETIKA_E2E_INSTANCE`, som gir et eget navn.
- **Hovedtråden venter aldri på motoren.** Den leser eksamensflagget fra `AppState`, prøver låsen
  uten å vente (`rpc::try_lock`), og legger resten i motorens kø (`src-tauri/src/engine.rs`):
  kommandoer, eksamenshendelser (med tidspunktet de skjedde) og automatisk sikkerhetskopi.
- **Feiler sikkerhetskopien** mens dokumentet har ulagrede endringer, sender skallet `backup-failed`,
  og grensesnittet viser et varsel (`src-tauri/src/backup.rs`). Det kommer én gang, og igjen først når
  en kopi er tatt. Start og slutt på en eksamen laster grensesnittet på nytt, så da varsles det igjen.
- **Avbryt en treg utregning.** `cas_eval` tar en `request`-id. Tauri-kommandoen
  `cancel_calculation(request)` går utenom motorkøen og setter avbruddsflagget i
  `setika-cas/src/budget.rs`, så motoren kan stoppe midt i en utregning. Grensesnittet bruker
  den fra `ui/src/backend/transport.ts` («Avbryt» i komponisten).
- **Panic stopper ikke motoren.** Alt går gjennom `rpc::call_guarded`/`rpc::guarded` (også i
  testserveren) og `rpc::call_file`. Svaret er `enginePanic`, som grensesnittet oversetter.
  `Construction::edit` ruller selv tilbake en endring; i tillegg forkastes åpne grupper
  (transaksjoner og bevegelser går tilbake til der de begynte), påbegynte verktøy og eksporter.
  Kan dokumentet ikke skrives ut etterpå, røres ikke sikkerhetskopien. Tas en panic utenfor vernet,
  rydder neste `rpc::lock`. `test_panic` finnes bare i debug-bygg.
- **Filkommandoer går ikke i køen som jobber** (API-9). Da ville motoren stått stille mens
  filvelgeren er framme. I stedet kjøres de på en egen tråd med motorens stakk, etter at alt som alt
  står i køen er utført, og tar låsen i korte perioder. Byttes dokumentet mens velgeren står, avvises
  lagring og import (`Host::same_document`). Alternativet, å dele hver filkommando i jobber før og
  etter velgeren, er mulig senere, men krever at alle filkommandoene skrives om.
- **Avslutning:** vinduets lukkeknapp og menyvalget går gjennom `exam_policy::window::closing`. «Avslutt» i Dock
  og utlogging på macOS gir ingen Tauri-hendelse (`ExitRequested` uten kode kommer først når siste
  vindu er borte), så `quit_macos.rs` gir app-delegaten `applicationShouldTerminate:`, med samme
  beslutning.

## Søk på grafer

- `Nullpunkt(f)`, `Ekstremalpunkt(f)`, `Skjæring(f, g)` og forslagsknappene gjelder **hele
  tallinja**. CAS eier matematikken (`setika_cas::graph_points`, samme kode som kommandoene
  `Nullpunkt`/`Ekstremalpunkt`); geo, skjermleseren og CAS-visningen spør den og regner ikke selv.
  Lar likningen seg ikke løse for hele tallinja (uendelig mange, uløst), søkes det numerisk i
  definisjonsmengden (`f(x) := …, 0 <= x <= 5`) eller, uten domene, i **det synlige utsnittet**
  (`GraphPoints::needs_view`, `setika_cas::graph_points_in`, `Construction::set_search_view`),
  og punktene merkes (`ObjectDto::searched`). Utsnittet er ikke en redigering: det gir ingen
  revisjon og ingen angring (som `degrees`), og `set_view_state` svarer `ViewAck::refresh` når
  punkter flyttet seg. Dokumentet lagrer utsnittet i `views.graphics.viewport`, så punkter uten
  eksakt svar og uten domene (`sin(x)`) kan se annerledes ut når filen åpnes med et annet utsnitt.
  Eksakte svar og punkter på funksjoner med domene er uavhengige av utsnittet.
  Har likningen en **generell løsning med heltallsparameter** (`sin(x) = 0`, `cos(x) = 0` for
  topp og bunn), løser CAS den én gang for hele tallinja og svarer med familier
  (`GraphPoints::families`, `PointFamily`: `x(k)` lineær i `k`). Geo husker det svaret (som alle
  svar for hele tallinja) og setter inn heltallene som gir punkter i utsnittet
  (`GraphPoints::in_view`, ingen ny løsning per panorering). Punktene er eksakte, ikke merket
  tilnærmet, og utsnittet velger bare hvilke av dem som vises; høyst `MAX_FAMILY_POINTS` (100)
  punkter, de nærmest midten, og svaret er da uferdig. Et numerisk søk i utsnittet brukes bare
  uten eksakt form (`x + e^x`), eller når en familie ikke er lineær, `f'` også har endelige
  nullpunkter eller knekk (topp/bunn), eller definisjonsmengden gjør medlemmer udefinerte på en
  måte som ikke er en grense på `k` (`tan`).
  Med en lukket definisjonsmengde gir de samme familiene den endelige listen eksakt
  (`f(x) := sin(x), 0 <= x <= 2π` gir `{0, π, 2π}`). En halvåpen definisjonsmengde
  (`x >= 0`) gir familiene med en grense på heltallet (`PointFamily::low/high/except`, funnet av
  `solve/families.rs::family_limits`: medlemmene prøves, bare halvlinjer og få unntak godtas, og
  vilkårene må være vist uendret utenfor de prøvde medlemmene, `unchanged_beyond`), så grafen
  viser eksakte punkter bare der funksjonen er definert. Samme grense står i svaret
  (`x = k·π (k ∈ ℤ, k ≥ 0)`; `Root::conditions`, `Når(…, k >= 0, Heltall(k))`). Unntak fra
  nevnere gir `k ≠ 0`. `Løs(likning, x >= 0)` og `Løs({likning, x > 0}, x)` bruker det samme;
  med grenser på begge sider (`Løs({…, t >= 0, t <= 24}, t)`, også ulikheter) settes
  k-verdiene inn i vinduet (`interval::solve`) og svaret er eksakt. I CAS-visningen gir
  `Nullpunkt(sin(x))` den generelle løsningen på samme form som `Løs`, og `Ekstremalpunkt`,
  `Toppunkt` og `Bunnpunkt` gir `Toppunkt = (π/2 + k·2π, 1) ∨ Bunnpunkt = (3π/2 + k·2π, -1)
  (k ∈ ℤ)`. `Vendepunkt` og `Terrassepunkt` har ingen generell form. Kan ikke et punktsøk svare på
  hele tallinja, og den deriverte har en periode, avgjør søket i én periode
  (`analysis/periodic.rs::any_in_a_period`): `{}` når den ikke har noen, ellers
  `cas.infinitelyManyPoints`. Uten periode sier `cas.veryManyPoints` hvor definisjonsmengden legges.
  En periodisk ulikhet løses i `[0, periode)`, og bitene på hver side av skillet slås sammen
  (`inequality/window.rs::joined_across`).
  Svaret har ett tilnærmet-flagg (`GraphPoints::approximate`, `ObjectDto::approximate`).
  Sirkel og kjeglesnitt er geometri og søkes numerisk i geo med samme `roots_in_checked`.
- `Toppunkt(f)`, `Bunnpunkt(f)` og `Terrassepunkt(f)` (CAS, `setika-cas/src/analysis.rs`) klassifiserer
  etter fortegnet til `f'`; `Ekstremalpunkt(f)` gir bare topp og bunn i én liste merket med typen
  (`Toppunkt = (-1, 2)`); terrassepunkt er ikke ekstremalpunkt og finnes bare via `Terrassepunkt`,
  også i en knekk der `f'` går mot 0 fra begge sider (`x*abs(x)`). At grensen er 0, må vises symbolsk, også når
  knekken bare er kjent tilnærmet (`slope_at_kink`); ellers er svaret `cas.terraceUndecided`. Skjøtene i en delt forskrift avgjøres
  eksakt med grensene og `f'` like ved, likt i CAS og graf (`symbolic/piecewise.rs::seam_extrema`); kan en skjøt
  ikke avgjøres, gir svaret `fn.piecewiseUnsupported`. Kjeglesnittets endepunkter på aksene heter `Aksepunkt` (engelsk `AxisPoint`, variantnavnet `ConicVertex`);
  `Toppunkt` er bare maksimum for funksjoner, og `Toppunkt(k)` med et kjeglesnitt gir feilen `cas.conicAxisPoint`.
  Med en definert funksjon blir de fire, som `Ekstremalpunkt`, punkter i konstruksjonen:
  `Definition::Extremum { turn: Turn, .. }` (`setika-geo/src/definition.rs`), der `Turn` sier hvilken
  sort punkt og søkes i `graph/roots.rs::turning` (D382).
- Kan det numeriske søket ikke se alt (funksjonen svinger tettere enn det kan følge), sier det fra:
  `GraphPoints::complete` (num: `roots_in_checked`, over 1000 røtter er uferdig), `GeoObject::search_incomplete` og `incomplete` i
  DTO-ene.
- Et slikt punkt lagres uten intervall (`Nullpunkt(f, 2)`). Intervallformen
  (`Nullpunkt(f, a, b)`, også for `Ekstremalpunkt`, `Toppunkt`, `Bunnpunkt`, `Terrassepunkt` og
  `Vendepunkt`) er fjernet: definisjonsmengden hører til funksjonen. Skrives den, gir CAS-raden
  feilen `cas.intervalRemoved`. `Integral`, `NLøs`, `Løs` med intervall og `Sum` har
  fortsatt sine intervaller.
- **Tegnegrense for smale topper (E91, PL godtok 2026-12-17).** `setika_num::sample` prøver
  grafen på et rutenett på 2 piksler med to prøver utenfor (`PROBE`), så hullene er høyst omtrent
  0,5 piksel, og en topp som ligger helt i et hull, kan ikke ses av noen punktvis prøving. Toppene
  som går tapt, er smalere enn omtrent 0,2 piksler (målingene: commit `228eefd7`).
  `Ekstremalpunkt(f)` finner toppen uansett.

## Tall, vinkler og resultatform

Motoren bestemmer hvordan tall skrives og leses; grensesnittet viser ferdige strenger.

- **Desimaltegnet er punktum** i all inndata og visning. Komma skiller argumenter og listeledd.
  Ser et komma ut som et desimaltegn i tekst som ikke kan leses, svarer parseren «Bruk punktum
  som desimaltegn: 2.5» (`setika_expr::decimal_comma`, feilkode `decimalComma`). Kan teksten
  leses (`Sum(2,5, 4)` gir 11), beholdes svaret, og `decimal_suggestion` på raden bærer teksten
  med punktum. Den brukes først når eleven klikker forslaget (`components/math/DecimalSuggestion.tsx`, E31). Tallfelt i
  grensesnittet er tekstfelt som leses av motoren (`number_fields`, `components/math/DecimalInput.tsx`).
  Regnearket leser mellomrom som tusenskille. Tall med komma, punktum mellom tusener eller `kr` lagres
  som tekst, og en melding teller dem (`WrittenNumber`; `sheet_use_points` gjør dem om). Et tall med
  desimalkomma skrevet rett inn avvises.
- **Én formateringsmodul**, `setika_expr::format`: avrunding, tierpotens (utenfor
  `10^-7 ≤ |v| < 10^15`, skrevet `2.5·10^-12`, aldri med `e`; bare utklippstavlen i regnearket
  bruker `e`, så tallet kan limes inn i andre program), `?` og `∞`. E-notasjon i inndata (`2e-3`)
  leses av lexeren som samme tre som `2*10^(-3)` (B18). CAS-rader, regneark, tabeller, statistikk, sannsynlighet,
  eksport og opplesning går gjennom den. Ikke formater tall i TypeScript. Avrundingsregelen
  (skolens): siffer 5 eller mer runder opp, negative tall vekk fra null (`1/8` → `0.13`, `−2.5` →
  `−3`). Den ligger bare i `Digits` der og rundt tallets korteste desimaltekst, ikke i
  `format!("{:.n}")`, som runder halvt til partall. Nye flater bruker `number_text`,
  `fixed_text` eller `round_decimals_text`.
- **Avrunding av svar** (brukerens valg 2026-12-15, E38 (16) og (26)): standarden er tre
  desimaler (`DEFAULT_ROUNDING`, `RoundingMode::Standard`, `Precision::StandardDecimals`), og
  desimaltegnet er alltid punktum. Kan et desimalsvar ikke vises slik (det rundes til 0 selv om
  tallet ikke er 0), eller er |x| ≥ 100 000 (D5), står det på standardform med like mange
  gjeldende siffer som desimalene (`format::decimals_power_digits`; `1/3000` gir `3.33*10^-4`).
  Implementererens forslag, ikke brukerens valg: regelen gjelder bare desimalsvar (≈ og numerisk
  modus), mens eksakte svar og heltall ikke rundes (`2^20` står som `1048576`), og det eksakte
  svaret regnes videre. «Antall desimaler» n (`RoundingMode::Decimals`, `Precision::Decimals`) er
  et eget valg, også med n = 3, og gir n desimaler også fra 100 000 (eierens valg 2026-12-24,
  #91; 0 gir `246913` for `123456.7*2`, 3 gir `246913.578` for `123456.789*2`); bare et tall som
  rundes til 0, står på standardform med n gjeldende siffer (minst ett). PLs grense for
  riktighet, ikke eierens valg: et desimaltall som ville fått flere enn 15 gjeldende siffer, står
  på standardform, så ingen falske siffer vises; i CAS gjelder det alt et tall fra 10^10 med
  flere enn ti siffer, siden desimalsvar regnes med ti gjeldende siffer
  (`setika_cas::decimalize`). Der har standardformen n gjeldende siffer, minst tre som i D5
  (`LEAST_LARGE_DIGITS`, eierens valg 2026-12-24, #140) og høyst så mange som regningen bærer: 0 desimaler
  gir `1.23*10^11` for `123456789012.3`. Visningen rundes én gang, fra 15 siffer, også i
  gradmodus (E38 (29)). «Gjeldende siffer» er uendret, og ti siffer (`FULL_ROUNDING`) gir full visning; en rad som ber om
  siffer selv (`Numerisk(x; n)`) beholder dem. CAS-radene, sannsynlighetspanelet
  (`probability_text`) og kalkulatoren følger samme regel. En regnearkcelle med «Automatisk»
  følger Excels standardformat (eierens valg 2026-12-23, #67, D5): `Sheet::fitting_texts` gir
  skrivemåtene fra høyst tre desimaler uten grensen ved 100 000, via færre desimaler, til
  standardform med færre gjeldende siffer (`CellDto.fits`), og rutenettet viser den første som
  får plass i kolonnen, ellers `###`. Besvarelsen og PDF-en viser cellen på samme måte, målt mot
  kolonnebredden i arket (`DeliveryCell.fits` og `width`, `components/sheet/numberFit.ts`; eierens
  valg 2026-12-24, #132). Celleteksten (`text`) og alt annet som leser den, er uendret. Kjegleligninger (`render/conic.rs`) skrives med ti
  gjeldende siffer uavhengig av avrundingen, siden eleven skal kunne skrive dem inn igjen uten
  tap. En mantisse som alt står på standardform i svaret (`3.435973837*10^10` fra `decimalize`)
  rundes til n gjeldende siffer, ikke n desimaler (`3.44*10^10` ved tre; `format::round_standard_form`,
  sifferbasert, og 9.995 blir `1*10^6`, ikke 10); rader som ber om siffer selv beholder dem.
  Opplesningen følger visningen: `a11y_speech` tar `approximate` per tekst, og en rad som viser
  `≈` (svaret og hver ekstra `≈`-linje) leses «x er omtrent lik 0.682», eller «er omtrent lik
  0.841» for et tall uten likhet; tallet er det som vises, og eksakte svar leses som før
  (`a11y::speech::as_approximate`; brukes av CAS-radene, kalkulatoren og formelens etikett).
  Går eleven mellom CAS-radene med piltastene, bygger `a11y_row` hele setningen: inntastingen går
  gjennom samme taleomforming (`a11y::speech::speak_input`), tolket med navnene raden så da den ble
  regnet ut, og bindes til svaret etter tegnet.
  Regnearkets celler uten eget format følger avrundingen i dokumentet, som resten av appen
  (brukerens valg D331, standard tre desimaler; `panels::sheet::shown_text`). Arkets egne
  desimalknapper gjelder cellene de settes på. Sannsynlighet viser momenter, tilnærminger,
  avlesninger og testverdier med samme avrunding (`probability::text::value_text`). En fil uten
  `rounding` får `Rounding::DEFAULT` (tre desimaler), som er den eneste kilden til standarden.
- **Resultatlinjer**: `ObjectDto`, `CasRowDto` og `CalcDto` har `result: Vec<ResultLine>` med
  tegnet (`=`, `≈`, `→`, `✓`) og verdien. Eksakt er standard. Regelen for når `≈` står i tillegg
  ligger i `setika_api::result` (modulkommentaren) og testes i `setika-api/tests/it/numbers.rs`.
- **Desimaltall i en CAS-rad gir desimalsvar** (brukerens valg 2026-12-07: oppgaver med
  desimalkoeffisienter er praktiske oppgaver med målte tall). Står et desimaltall i raden, eller
  i en definisjon raden bruker, skrives svaret med desimaler (`setika_cas::decimalize`, kalt i
  `setika_api::cas::rows::run`) og får tegnet `≈` når verdien er avrundet. Heltall,
  heltallseksponenter og røtter står som de er; `Deriver(0.5x^2, x)` gir `x`. Det raden gir videre
  (`$n`, `ans` og navnet den definerer), er den eksakte verdien med tallene merket som desimaltall
  (`from_decimals`), så regelen følger den videre uten at sifre går tapt: `1.5/7` og så `$1*7` gir
  `= 1.5`. `≈` arves bare fra en verdi som selv er tilnærmet (`Trace::inexact`). Et mål (`Avstand(A, l)`, `Areal(c)`)
  gjør det samme når noe det er tatt av, er skrevet med desimaltall. En koordinat av et konstruert
  punkt (`x(M)`) følger tallene den er regnet av: midtpunktet mellom (2, 2) og (-1, 0.5) har
  x = 1/2 og y = 1.25 (agentens forslag; navngitte punkter svarte slik fra før). Rader uten
  desimaltall regnes og vises eksakt som før. Motoren regner likevel eksakt inni: et desimaltall
  er et eksakt tall, og flyttall ville gitt falske nullpunkter og feil fortegn i `Ekstremalpunkt`
  og `Løs`. Bare leddene i `Sum` med desimaltall regnes som flyttall
  (`geo::symbolic::evaluator::series`). Kan svaret ikke skrives med desimaler, står det eksakte
  svaret. Eksponentialfunksjoner med store eksponenttall (`e^(-0.368t)`, `e^(-60k)`) er én
  generator i `mpoly` (`Gens::unit`), ikke et polynom av grad 46 eller 60.
- **Regresjon** skjer bare i regresjonsvisningen i CAS (`panels/regression.rs`); statistikkdialogen i
  regnearket sender tallparene dit med «Regresjon …» (`stats_pairs`, D348).
- **Én vinkelenhet per dokument** (`DocSettings::angle_unit`) for CAS med grafikken, 3D,
  Kalkulator, tabeller og regneark. `standard` regner i radianer og viser målte vinkler i grader;
  `radians` viser også vinklene i radianer; `degrees` regner i grader. Den symbolske motoren
  regner alltid i radianer, og oversettingen ligger bare i `setika_geo::angles`
  (`radian_form` inn, `read_back` og `decimal` ut).
  Det en figur er laget av, leses gjennom `rows::defined` én gang, og de eksakte formene i
  `cas/rows` er i radianer til de vises (`rows::readable`) eller gis tilbake til figuren (`rows::as_read`).
  En vinkel i **Grader overalt** vises alltid med gradtegn (brukerens valg D360 Q2, E146): `asin(1/2)` gir
  `30°`, også `30°` skrevet inn, `Vinkel(…)` og svar fra `Løs`. Om svaret er en vinkel, avgjøres av det
  eleven skrev (`cas::degree_answer`; agentens forslag, presisert av PL i rettingsrunden): det ytterste
  kallet avgjør om et kall er en vinkelfunksjon, alt med gradtegn er en vinkel, en sum er en vinkel bare
  når alle ledd er vinkler (`asin(1/2) + 1` står uten gradtegn), en vinkel ganger eller delt på et tall er en vinkel,
  og en vinkel delt på en vinkel er et tall. `$n` og navn er vinkler når raden de kommer fra, var det.
  Bare visningen merkes (`Når(30, Grader())`, vist `30°`); radene under regner med tallet. Kalkulatoren
  bruker samme regel og gir svaret videre som `30°`, og et tallobjekt fra algebrafeltet (`a = asin(1/2)`)
  vises med gradtegn etter samme regel (`object.rs`). I **Standard** står vinkelen mellom vektorer, linjer
  og plan i grader som andre målte vinkler (E138 (e)): eksakt når den er en brøkdel av π, ellers som
  desimaltall med `≈`. En `Vinkel` uten objekt (`Vinkel([1, 2], [3, 1])`) svarer med tallet i radianer.
- **Vinkelen i `PunktPå` og `PunktIAvstand`** (E114; stedfortrederens forslag 2026-12-17, ikke
  eierens valg): definisjonen lagrer vinkelen i radianer. Et tall uten enhet leses i gjeldende
  vinkelenhet, slik `sin(30)` gjør, og `30°` er alltid grader (`command::read_angle`). For
  `PunktPå` gjelder det bare bærere med vinkelparameter: sirkel, ellipse, hyperbel og linjepar fra
  et kjeglesnitt (`command::angle_parameter`, avgjort av verdien); linjer, linjestykker, grafer,
  parabler, buer, mangekanter og steder har en annen parameter og leses som før. Det koden
  skriver, har alltid eksplisitt enhet, i begge modusene: parseren har bare `°`, så
  `command::angle_literal` skriver `°` for kommandoformen, lagret fil, draing, verktøyet,
  animasjonen, stedet og `LinjestykkeMedLengde`, og draing og verktøyet runder av i grader (R4,
  stedfortrederens avgjørelse 2026-12-17). Et modusbytte flytter derfor aldri et punkt eleven har
  plassert. Det eleven skrev, står som eleven skrev det, også i kurver og kommandoer skrevet rett
  inn (`command::written_angle`). Ved bytte av vinkelenhet leses tall uten enhet i radene med
  navn på nytt (`command::follow_angle_unit` fra `Construction::sync_mode`), så raden og punktet
  sier det samme; raden som står for punktet, er den første med navnet der vinkelen gir punktet,
  så en avvist omdefinering lenger ned (R-a) ikke styrer det. Et tall uten enhet skrevet rett inn
  (`PunktPå(Sirkel((0, 0), 2), 30)`, også nøstet) leses i den nye enheten når kurven bygges. En
  rad uten navn (`PunktPå(c, 30)`) leses ikke på nytt.

## Grensesnittets tilstand og kontrakten mot Rust

- **Modultilstand som hører til ett dokument** (utkast, merking, åpne dialoger, valg som ikke
  lagres i Rust) **skal melde seg med `onNewDocument`** (`ui/src/state/documentScope.ts`), som nullstiller
  den når et annet dokument tar over. Holder modulen endringer i kø, melder den seg også med
  `onPendingEdits`, så de sendes før dokumentet byttes. Tilstand i en komponent trenger ingenting:
  arbeidsflaten bygges opp på nytt.
- **Kontrakten genereres.** `ui/src/generated/` skrives fra Rust og redigeres aldri for hånd. En ny
  rpc-kommando føres i registeret `setika-api/src/commands.rs` (lese eller skrive; `contract` gir
  listene videre), eventuelt også i `SUPERSEDABLE_COMMANDS`/`SUPERSEDABLE_READS`/`SHELL_COMMANDS` i `contract`, og lesekommandoer får eksempelargumenter i
  `tests/contract/commands.rs`. En ny DTO føres i `TYPES` i `tests/contract/main.rs`; et svar skrives som en type
  med `Serialize`, ikke med `json!`, og et felt med faste verdier som en enum. Skriv filene
  med `UPDATE_TS=1 cargo test -p setika-api --test contract`; testen feiler ved drift.
  **Argumenter og svar per kommando** står i `tests/contract/signatures.rs` (én rad per kommando i
  `Command`; en test krever at tabellen dekker nøyaktig kommandolistene). Argumentene er structen
  handleren leser (kildefil og navn, feltene skrives ut), svaret er Rust-typen. Det gir
  `ui/src/generated/commands.ts` (`Commands`), og `call(command, args)` i `backend/transport.ts` er typet etter
  det: `tsc` feiler når ui sender noe annet enn Rust leser, eller leser svaret som noe annet. En ny
  kommando må ha en rad der. Grenen skriver svartypen (`reply::<CasResult>(…)`), og filkommandoene har
  den i raden sin i `FILES` (`file!("save", Writes, save => Done)`): kompilatoren sjekker at handleren
  svarer med typen, og kontrakttesten at det er typen i tabellen. Skallkommandoene
  (`SHELL_COMMANDS`) svares av skallet og sjekkes ikke slik. Filkommandoene har ingen gren å sjekke
  argumentene mot.
- **Én henting per endring.** `ui_snapshot` gir objektene, dokumenttilstanden og listene som er
  endret (CAS-rader, egne verktøy). Tilstand som alle paneler trenger, legges der framfor som en ny
  henting per revisjon. Grensesnittet sender merkene fra forrige svar (`Known`). `objects` og
  `casRows` kommer som endringer (`kind: "changes"`: nye og endrede elementer, id-ene som er borte
  og rekkefølgen når den er ny; radene etter plass og lengde) når merket stemmer med det motoren
  sendte sist (`Host::sent`) og omfanget er det samme (dokument, oppgave, flate, angre og gjøre
  om). Ellers, og første gang, kommer hele lista (`kind: "all"`). `subtasks` og `tools` sendes
  bare når de er endret. Merkene er tellere for kjøringen, ikke hasher av innholdet, så et tapt
  svar eller et kall uten merker gir hele lista neste gang. Flettingen i grensesnittet står i
  `ui/src/state/listChanges.ts`; passer endringene ikke, hentes alt på nytt.
- **Bevegelse.** Verdier som dras sendes med `dragSender` og avsluttes med `release` (`state/drag.ts`).
  Henting som ikke trenger å følge hvert bilde (forslag, opplesning, utklipp) abonnerer på
  `calmRevision`, ikke `revision`. `ui/e2e/ytelse.test.mjs` fester hvilke kall et dragsteg gir.
  Draing på 2D-lerretet følger `pointerrawupdate` der nettleseren har den (Chromium, WebView2), så
  steget ikke venter på neste bilde før det sendes. Tegnelistene følger `drawRevision`, som ved en
  ren flytting øker før øyeblikksbildet hentes, så `draw_list` sendes rett etter `ui_snapshot`.
  `state/snapshot.ts` beholder objektene, radene og oppgavene som er uendret i et nytt øyeblikksbilde (samme
  referanse), så bare det som er endret, regnes ut på nytt i grensesnittet. For endringer gjør
  flettingen det; den dype sammenligningen (`kept`) brukes bare på hele lister og oppgavene.
  Verdiene regnes i motoren: knotten dras med pekerens plass på sporet (`drag_slider`), og en
  animert glider får tiden bildene har tatt (`sweep_slider`; farten og vendingen står i
  `session/slider.rs`). Grensesnittet eier bare bildetakten, også de rolige hoppene.
- **Grafikkvisningene.** `components/view/GraphicsView.tsx` og `components/view/SpaceView.tsx` setter sammen hver sine moduler i
  `ui/src/graphics/` og `ui/src/space/` (pekere, taster, innhold). Det 2D og 3D gjør likt, står
  ett sted: hjul, klyp og klikkterskel i `canvas/canvasGestures.ts`, de felles tastene og hakket et punkt
  flyttes med i `canvas/canvasKeys.ts`, hjørneknappene i `components/view/ViewCorner.tsx`.
- **Rekkefølge mot motoren:** bruk `serial`, `coalescing` eller `newest` fra `ui/src/backend/queue.ts`.
- **Valg som huskes i nettleseren** står i `ui/src/state/choices.ts`.
