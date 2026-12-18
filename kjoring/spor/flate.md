# Spor `flate` (langkjøringen 2026-12-18)

Gren: `t3/revise-toolbox-row-menus`. Punkter i rekkefølge: (1) radmenyen og menyene (K2, C2, K4,
F2, F3), (2) Skjæring med y-aksen og Vinkel med to vektorer, (3) verktøylinja, (4) vektorgruppa
(Q57, F1), (5) Q60-bryteren. Tillegg fra PL: S1 (ekte minustegn i `cas.undefinedAt` o.l.), S2
(ikke overstreket øye på rader som ikke kan ha graf).

## Ferdig (commit «flate: radmeny, Flere, S1, S2, Q60, y-aksen og Vinkel»)
- Punkt 1: «Neste steg» fjernet (`CasNextSteps.tsx` slettet). Radmenyen (`casRowMenuItems` i
  `CasRowExtras.tsx`, `ContextMenu` i `CasPanel.tsx`) åpnes med høyreklikk, Shift+F10 og langt
  trykk (`CasRow.tsx`). Hjelpeknappene ved inntastingen i `CasComposerHelpers.tsx`, «Flere» =
  Forenkle, Utvid, Deriver, Bytt. Forslag, Dupliser og Kopier som tekst fjernet i UI, API, RPC og
  kontrakten. E2e skrevet om (subagent), ikke kjørt ennå.
- S1: `setika_expr::display_text` (ekte minus) i `cas.undefinedAt`, `dist.notWhole` og
  `cas.inequalityParameterSign`. Tester: `display_text_uses_a_true_minus`,
  `domain::undefined_at_shows_a_true_minus`, `written_definition::an_undefined_value_says_where`.
- S2: DTO-feltet `no_graph` (var `number_only`); test `rows_without_a_graph_have_nothing_to_show`.
- Q60: bryteren «Vis med sentrum og radius» i `SettingsProperties.tsx`.
- Punkt 2: Vinkel tar to vektorer (`slots.rs`, test `the_angle_tool_takes_two_vectors`).
  Skjæring tar y-aksen før/etter grafen eller ved klikk på skjæringspunktet (`pointer.ts`
  `onYAxis`, `CasTools.ts` `chooseGraph`), gir `SkjæringYAkse(f)`. E2e i `cas-tools.test.mjs`.
- Kontroller: nextest for api/geo/num/cas/expr grønn, clippy workspace, check, doc, build, unit.

## Ferdig etter det
- `023b7c6a`, `6a985f55`, `fbada295`: radmenyen tar høyreklikk før mattefeltet; S2 bare for
  uttrykk uten navn (K1); e2e for punkt 1–2 kjørt grønt (logger under `.git/testkjor/`).
- `7defbcbd` punkt 3: grupper i `toolbarGroups.ts` (full: Flytt | Punkt, Linje, Vektor, Figur,
  Mål | Graf | Løs, Algebra, Kalkulus; kompakt: Konstruer + Mål), `CORE_2D`/`CORE_3D` i
  `geometryTools.ts`, Graf = Nullpunkter, Ekstremalpunkt, Vendepunkt (ny `cas:inflection`),
  Skjæring, Tangent (`graphTangent` = `Tool::GraphTangent`, ett klikk på funksjonsgraf; R1), Verditabell.
  Halen i `ToolbarTail.tsx` (Grader, Regresjon, Vis grafikken). Steg for steg er bryter i
  `ViewMenu.tsx` og står i «Alle verktøy» med Regresjon. CSS i `styles/verktoy.css`, måling med
  `scrollWidth` i `ToolColumn.tsx`. Unit `toolbar-groups.test.ts`. README Verktoykolonne.
- `dc6bafd8` punkt 4: `Tool::UnitVector`, `Projection`, `PointVector`; `SpaceTool::CrossProduct`,
  `PointVector`. Motoren: `Projeksjon(u, l)` på rette linjer og `Kryssprodukt(u, v)` i rommet
  (`vectors.rs`). Tester: `the_vector_tools_in_the_plane`, `the_vector_tools_in_space`,
  `projection_onto_a_straight_line_follows_the_line`, `tangent_tool_takes_one_click_on_the_graph`,
  `tangent_tool_waits_for_a_point_after_an_implicit_curve`, roundtrip med de nye id-ene.

## Ferdig etter punkt 3–4 (e2e, skjermbilder, fletting)
- `9dff8e31`, `81ed334f`: kompakt linje får plass ved 800 px (tettere skillestreker, «°» i stedet
  for «Grader» i kompakt form, `AngleBadge.tsx`); pila 24×24 (WCAG 2.5.8, a11y-axe). Tangent fra
  Graf i CAS: punktet på grafen får egen rad over tangenten (`own_row_part` i
  `cas/rows/object_rows.rs`; før: `Tangent(PunktPå(f, 1), f)` ga `unknownFunction`). Test
  `cas_tool_rows::the_graph_tangent_takes_one_click_on_a_function_row`.
- E2e etter D344 i `cas-tools` (én rad og halen innenfor vinduet ved 900/800 px med og uten Grader,
  kompakt form, Steg for steg i Visning, Regresjon i halen, nye: «Tangent fra Graf med ett klikk»,
  «Gjør om til punkt/vektor»), `regresjon`, `to-flater`, `harness.mjs` (Verditabell og Steg for
  steg via `tool`), `e2e-app/verktoylinje` (tips på Regresjon).
- `9e5102ef`: skjermbilder fra den ekte appen i `kjoring/skjermbilder/D344/verktoylinje/` og
  `D344/radmeny/`, S1 og S2 i `D345/ekte-minus-app.png` og `D344-K1/uttrykk-uten-navn-app.png`.
  `UI_REVIEW_SET=radmeny` i `ui-review.mjs`. README Verktoykolonne, hurtigtaster.md.
- `cd71c340`: main flettet inn (i18n, ui-review, autocomplete, generert commands.ts).
- Etter flettingen: clippy, nextest api/geo/space/expr (2164), doc, build, unit (165), e2e 21 filer
  i to kjøringer (370 tester), `e2e:app` 51/51. Logger under `.git/testkjor/546afe78b3da528c/`.

- `1ffe73bd`: full form fra 1024 px på bokmål også med «Grader» (gap 2 px, skillestrek 12 px,
  venstremarg 6 px). Målt i Chromium før: 1032 px med Grader; engelsk trenger ca. 40 px mer.
  Angring av Tangent fra Graf i CAS testet. Resten av `affected` (19 filer), `smoke` og
  `e2e:app` 51/51 kjørt grønt på denne koden (logger `.git/testkjor/1dfa5af13237892f/`).

## Rettingsrunden (R1–R4) og V1–V3
- R1 `28162c90`: ny `Tool::GraphTangent` (`graphTangent`); bare den har ett klikk på en
  funksjonsgraf (`slots.rs`, `build.rs`). Under Linje gir graf og så punkt utenfor grafen
  tangentene gjennom punktet igjen; testene fra `f2bbcf59` er tilbake i `graph_points.rs`, og de
  feiler med ettklikksregelen på `Tangents` (sjekket). `roundtrip.rs` bruker `graphTangent`.
- R2 `d1a72717`: `CasRow.tsx` stopper klikket etter et fullført langt trykk (capture,
  `swallowClick`). E2e i `cas-rows` (øyet og Slett, kort trykk virker).
- R3 `d1a72717`/`47eb3713`: `ToolColumn.tsx` setter kompakt form under 1024 px vindusbredde før
  målingen. E2e i `cas-tools`: 3D ved 1023 px kompakt, 1024 full. (Ved 1000 px fikk full form ikke
  plass i Chromium, så testen fanget ikke feilen der.)
- R4 `d1a72717`: `toolsOf("cas")` har `cas:regression`, så `recent()` viser den. E2e i T19-testen.
- R2–R4 feiler uten rettingen (sjekket med filene fra `28162c90`, logger
  `.git/testkjor/0b47008b6487ff94/` og `ae8bec6e6a3dd2e7/`).
- V1: «Linjer» / «Linjer» / «Lines».
- V2: `ConicDto.standard` (`radius`, `semiAxes`, `vertex`, `other`), test
  `the_standard_form_is_named_by_the_kind_of_conic`; tekstene `props.conicStandard.*`.
- V3: ikke en feil fra grenen. Under 900 px stables panelene (`shell.css`, fra 2026-12-08):
  grafikken står under CAS-panelet og nås ved å rulle, så knappen viser riktig tilstand. Ikke sett
  i appen ved å rulle.
- Main flettet inn (`461b3f72`): eneste konflikt `ui/src/generated/commands.ts`, generert på nytt.
- Sjekket: clippy, nextest workspace 2833, doc-tester, build, unit 167, e2e 9 filer 172/174
  (2 hoppet over) `.git/testkjor/c14cebde22bca46d/`, cas-tools+conics 37/37 etter siste endring,
  `e2e:app` 51/51 `.git/testkjor/01110943d6ae83e9/6d630963bb88`. Skjermbilder 40–45 og 50–53 tatt
  på nytt.

## Fletting av main etter `sannsynlighet` og V2b
- `1d9c04cf`: main `d4cbf412` er flettet inn. Konflikter: `compute.rs` og CASrad-README (posten
  fra Sannsynlighet er borte, mains side), `CasRow.tsx` («Neste steg» er fortsatt borte, min side),
  `i18n-text.test.mjs` (begge: `SkjæringYAkse` og `Var`) og `commands.ts` (generert på nytt).
  `post: None` er fjernet i `object_rows.rs`.
- `616e4385`: V2b, med test `the_standard_form_is_named_by_the_kind_of_conic`.
- V3-sjekk i den ekte appen ved 800×700: grafikkpanelet starter ved y=728 under CAS-panelet
  (167–727). Etter rulling (scrollTop 561) fyller grafikken flaten med grafene synlige.
- Sjekket: clippy, nextest api+num 1634, build, unit 182, e2e 38 filer 476/479 ok, 0 feil
  `.git/testkjor/a274342917fd5af3/e3a24bd7b5bd`, smoke 11/11, `e2e:app` 51/51
  `.git/testkjor/a274342917fd5af3/6d630963bb88`.

## Avtaler med PL
- Q1: en rad uten objekt åpner ingen meny (PLs valg, i CASrad-README).
- Q2: halen flyttes til `ui/src/components/toolbar/`; i `Workspace.tsx` bare `trailing` ut og
  `SharedActions`, `DrillButton`, `ICON` fjernet. `ui/src/state/layout.ts` (`PRESETS`) er min.

## Forkastet
- Statustekst for y-aksen i «work.function»/«work.second»: står i `Workspace.tsx` (ikke min), og
  dagens tekster passer.

## Avvik (til rapporten)
- Ett klikk fra Graf gjelder funksjonsgrafer; en implisitt kurve venter på punktet som før.
- V2b: bryteren vises bare når standardform og generell form gir ulik likning (`ConicDto.standard`
  er `None` ellers; stedfortrederens presisering). Navnene «Vis faktorisert» (linjepar), «Vis med
  punktet» og «Vis som tom mengde» er agentens forslag. Punktet i origo får ingen bryter.
- `Workspace.tsx` utover Q2: `Glyph` → `ToolIcon` i `Header`, importrydding, `inflection` i
  `work-pick`-lista.

## Utelatt (til rapporten)
- Geo-motorens `suggest.rs`, `Construction::duplicate` står igjen, bare brukt av geo-tester.
- x-aksen i Skjæring (Nullpunkter dekker det).
- Kommentaren i `App.tsx` sier fortsatt «1–5 (3D)»; 3D har 7 grupper. `App.tsx` er ikke min.

## Neste handling
Rapport til PL for rettingsrunden, så `cargo clean`.
