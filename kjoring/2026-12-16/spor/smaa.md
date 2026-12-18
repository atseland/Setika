# Spor smaa (bølge 4)

Worktree fra `main` c0498f34. Eier: `cas/rows/{object_rows,curve_points,surface,sync,point_rows}.rs`, `setika-geo/`, `setika-cas/`, feilkodene, egne tester. Én linje i `session.rs` (`move_point`) og vinkelblokka i `compute.rs` etter avtale med PL. `figure_notes.rs` (E108) var ikke tildelt noen.

## Ferdig
- **E111** (draing av `PunktPå`-punkt skriver ny parameter i raden):
  - `setika-geo/src/construction/drag.rs`: `Construction::drag_point_within(id, x, y, tolerance)` runder parameteren (`PunktPå(c, t)`) og ankeret (`PunktPå(k, x, y)`) av til færrest desimaler som holder punktet innenfor `tolerance`. `drag_point` er samme med toleranse 0.
  - `cas/rows/point_rows.rs`: `PointRow` dekker `PointOnObject` og `PointOnImplicit` når raden skriver tall som parametre (en glider `PunktPå(c, a)` eller en rad uten parameter står urørt).
  - `session.rs` `move_point`: `drag_point_within(…, units_per_px / 2.0)` (egen commit, PL sa ja).
  - Tester: `point_rows::tests::a_dragged_point_on_an_object_writes_its_parameter` (sirkel, linje, graf, implisitt kurve, ny kjøring av raden flytter ikke punktet, angre), feilet uten rettingen; `setika-geo/tests/graph_points.rs` `a_point_dragged_within_a_tolerance_gets_a_short_parameter`.
  - Etter review fra advisor: også punkt på en kurve skrevet rett inn (`PunktPå(y = x + 1, 2)`, `Definition::Inline`; `InlineDef::point_parameter`, `inline::place`). Testen sjekker nå linjestykke, at draing av et annet punkt ikke rører `PunktPå`-radene, korte tall i ankeret, og at svarene (rader som leser punktene og `$n`) er like en ny økt med samme radtekster. Sjekket for hånd: gradmodus (`PunktPå(c, 30°)`), klemt parameter (linjestykke, graf med definisjonsmengde) og mangekant skrives ikke om ved urelatert draing.
  - `drag_object` på et punkt går fortsatt via `drag_point` uten toleranse; UI bruker `movePoint` for punkter (`GraphicsView.tsx` `moveBy`), så veien nås ikke for punkter.
  - Valg: to avrundinger med samme regel finnes nå, `object_rows::round_parameter` (verktøy i CAS, via `edit_input`) og geo `drag.rs` `round_parameter` (draing, direkte på definisjonen). Ikke slått sammen: den første går gjennom konstruksjonens innlesing, den andre må være billig ved hver drabevegelse.

- **E113** (radianmodus, `Vinkel(u, [2, -1])` ga ekko): gjenskapt med gap_runner (også `Vinkel(u, [3, 1])`, `Vinkel(2u, …)`; gradmodus ga 90°). Årsak: `cas/rows/compute.rs` satte inn navngitte vektorer (`angles::with_written_vectors`) bare i gradmodus. Nå i begge modi; `radian_form` bare i grader. Commit 105e380f (egen commit, PL sa ja; bare vinkelblokka).
  - Tester i `tests/it/vectors.rs`: radiansaker i `angles_between_points_of_two_parameters`, og `an_angle_with_a_named_vector_follows_a_rewritten_vector_in_radians` (u skrives om, svaret følger). Begge feilet uten rettingen.
  - Valg (godtatt av PL): `Vinkel(u, v)` med to navngitte vektorer gir nå eksakt `π/2` i radianmodus i stedet for `1.570796327`, likt gradmodus.
- **E108** (`cas.sliderOfPoint` får rett-knapp): `figure_notes.rs` `slider_of_curve_point` legger `rewrite` med hele raden (`v := Tangentvektor(r, A)`), og `surface.rs` `offer_of` gir `RowOfferDto::Rewrite` for koden. Ingen DTO-endring; knappen i `CasRow.tsx` er generisk. Test: `tests/it/curve_graphics.rs` `a_tangent_vector_at_another_rows_slider_points_to_the_point` sjekker tilbudet; feilet uten. Commit 8c6ab53a. Merk: `figure_notes.rs` sto ikke i eierlista; ingen andre grener rører fila.

## Avtaler med PL
- Én linje i `session.rs` `move_point`, egen commit; etter fletting av main kjøres hele `setika-api` (med `cas_differential`).
- `docs/gjenstar.md` eies av PL: E108, E111 og E113 meldes, ikke fjernet av sporet.
- E113: vinkelblokka i `compute.rs`, egen commit; test for at raden følger når `u` skrives om.

## Forkastet
- Avrunde bare i radteksten og la konstruksjonen beholde den eksakte parameteren: raden og objektet ville vært uenige, og neste `sync` ville flyttet punktet.

## Rettingsrunde (Astra, PLs triage)
- **S1**: `PunktPå(k, 2)` på en implisitt kurve sammenlignes nå med ankeret `x = 2` gir (`Construction::implicit_anchor_at_x`). Etter draing skrives ankeret med begge koordinatene (`PunktPå(k, x, y)`), avrundet. Draing av et annet punkt rører ikke raden, og angre gir `PunktPå(k, 2)`. `PointRow::written` er nå tall (`Option<f64>`). Test: `point_rows::tests::a_dragged_point_on_an_implicit_curve_by_x_writes_its_anchor`, feilet uten.
- **S2**: `move_point` runder ikke av stedet for et punkt der geo runder parameteren (`Construction::rounds_parameter`), så punktet projiseres fra slippstedet og står innenfor en halv piksel av det. Frie punkter rundes som før. Session-endringen ligger i egen commit. Test: `a_point_on_an_object_lands_within_half_a_pixel_of_the_drop` (linjestykke til (1.012, 0), slipp i 0.5149), feilet uten.
- Sjekker: clippy (workspace), nextest api+geo 1897 bestått (med `cas_differential`), doc-tester, build, e2e-filene fra `affected` 135 ok.

## Pågår
- Ingenting.

## Sjekker (siste kode)
- fmt, clippy (workspace), `cargo check --workspace --all-targets`, `cargo nextest run -p setika-api -p setika-geo` (1895 bestått), doc-tester, `pnpm -C ui build`, e2e-filene fra `affected` (135 ok), `smoke` (11 ok). `e2e:app` ikke kjørt: ingen endring i `src-tauri/` eller WKWebView.

## Neste
- Rapport til PL. Etter at draing er flettet: kjør `cargo nextest run -p setika-api` på nytt (avtalt for E111 og E113).
