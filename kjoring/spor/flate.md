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
  Skjæring, Tangent (`graphTangent` = `Tool::Tangents`, ett klikk på funksjonsgraf), Verditabell.
  Halen i `ToolbarTail.tsx` (Grader, Regresjon, Vis grafikken). Steg for steg er bryter i
  `ViewMenu.tsx` og står i «Alle verktøy» med Regresjon. CSS i `styles/verktoy.css`, måling med
  `scrollWidth` i `ToolColumn.tsx`. Unit `toolbar-groups.test.ts`. README Verktoykolonne.
- `dc6bafd8` punkt 4: `Tool::UnitVector`, `Projection`, `PointVector`; `SpaceTool::CrossProduct`,
  `PointVector`. Motoren: `Projeksjon(u, l)` på rette linjer og `Kryssprodukt(u, v)` i rommet
  (`vectors.rs`). Tester: `the_vector_tools_in_the_plane`, `the_vector_tools_in_space`,
  `projection_onto_a_straight_line_follows_the_line`, `tangent_tool_takes_one_click_on_the_graph`,
  `tangent_tool_waits_for_a_point_after_an_implicit_curve`, roundtrip med de nye id-ene.

## Pågår
- E2e for punkt 3–4 er IKKE oppdatert eller kjørt. Filer som rører knappene som flyttet:
  cas-rows, autocomplete, besvarelse-pdf, a11y-axe, cas-tools, layout-ux, geometry-dynamics,
  skjermbilder, sheet, harness (`casView("Steg for steg")`), cas, regresjon, to-flater,
  document-state, web, pupil-ux, app, a11y-scenarios, screenshot, e2e-app/verktoylinje.
- Linja er ikke sett ennå: skjermbilder ved 1280/1024/900/800 px, nb og en.

## Avtaler med PL
- Q1: en rad uten objekt åpner ingen meny (PLs valg, i CASrad-README).
- Q2: halen flyttes til `ui/src/components/toolbar/`; i `Workspace.tsx` bare `trailing` ut og
  `SharedActions`, `DrillButton`, `ICON` fjernet. `ui/src/state/layout.ts` (`PRESETS`) er min.

## Forkastet
- Statustekst for y-aksen i «work.function»/«work.second»: står i `Workspace.tsx` (ikke min), og
  dagens tekster passer.

## Avvik (til rapporten)
- Tangenter under Linje: graf først, så punkt utenfor grafen, virker ikke lenger (graf først gir
  tangenten der). Punkt først, så graf, gir fortsatt tangentene gjennom punktet (E21 (3)).
- Ett klikk gjelder funksjonsgrafer; en implisitt kurve venter på punktet som før.
- `Workspace.tsx` utover Q2: `Glyph` → `ToolIcon` i `Header`, importrydding, `inflection` i
  `work-pick`-lista.

## Utelatt (til rapporten)
- Geo-motorens `suggest.rs`, `Construction::duplicate` står igjen, bare brukt av geo-tester.
- x-aksen i Skjæring (Nullpunkter dekker det).

## Neste handling
Se linja (skjermbilder), oppdater e2e for punkt 3–4, kjør dem, skjermbilder til kjoring/skjermbilder.
