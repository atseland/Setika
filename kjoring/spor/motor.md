# Spor `motor` (langkjøringen 2026-12-18)

Gren: `t3/setika-motor-answer-logic`. Punkter i rekkefølge: T38, T35, T36, T34, D345, D344 K1.

## Ferdig
- **T38** minustegn foran brøken: `fraction`/`without_minus` i `crates/setika-expr/src/latex.rs`
  (test `latex::tests::minus_before_fraction`); fasiten `cas_rows_golden.json` skrevet på nytt
  (bare LaTeX endret: `\frac{-1}{3}` → `-\frac{1}{3}` o.l.). C3 (definisjon som skrevet) kommer med H1 i D345.

- **T35** commit `a4055360` (meldt PL): `line_function` i `crates/setika-geo/src/symbolic/mod.rs`
  (`evaluate`): en funksjonsdefinisjon med én parameter som gir `y = uttrykk` er `uttrykk`. Dekker
  `t(x):=Tangent(4,f)`, `Tangent((4,3),f)`, `t(x):=$n` (Tangent-rad) og `g(x) := y = 2x+1`.
  Test `cas_function_rows::a_line_equation_defines_the_function_on_its_right_side`.
- **T36** standardform i likningsrader: `conic_answer` (`cas/rows/figure_answer.rs`) bruker formen
  objektet har (standard til generell velges), motorens svar bare når eksakt form mangler; navnet
  foran beholdes (`compute.rs`). Test `cas_function_rows::a_conic_row_answers_in_standard_form_until_general_is_chosen`.

- **T34** ny feilkode `cas.rowIsSubtaskMarker` («Rad 1 er deloppgavemerket a) og har ingen verdi.», nb/nn/en)
  for `$n` (`missing_row` i `compute.rs`) og `#n` (`copy_outputs` i `references.rs`). Test
  `cas_function_rows::a_reference_to_a_subtask_marker_says_so`.

- **D345** commits `8b9b76aa` og `a323cf16`:
  - H1: en definisjon der forenklingen tok bort et krav, vises slik den er skrevet
    (`run_rounded` i `cas/rows/run.rs`); andre definisjoner forenkles som før (agentens forslag; en
    bredere «Behold»-vei brøt `a := 3; f(x) := a x^2` → `3*x^2` og ble forkastet).
  - Meldinger: `cas.undefinedAt` «Ikke definert for x = −1.», `cas.undefined` «Ikke definert.»
    (`symbolic/evaluator.rs`, `piecewise.rs`). `fn.outsideDomain` og `cas.domainLost` er fjernet (B1).
  - B2: test `written_definition::conditions_in_the_answer_stay`.
  - Hull: `setika_cas::holes` (eksakte nullpunkter i nevnerne, endelig grense) → åpen ring i
    `graph::ends` (`setika-geo/src/graph/curves.rs`, husket per uttrykk). Tegnes av den samme
    `Marker Ring` som lerretet og PDF-en alt har; ingen UI-endring trengtes. Tester
    `constraint::hole_tests`, `piecewise_graph::a_hole_*`, `written_definition::the_graph_has_an_open_ring_in_the_hole`.
- **D344 K1** commit `9b4b077a`: `may_draw` (`cas/rows/sync.rs`) tegner ikke et regneuttrykk med en
  udefinert variabel i en rad uten navn; rader med navn (`a := x + 1`) som før (agentens forslag).
  En delt forskrift uten navn vises som bitene (`setika-expr` text/latex). Test
  `cas_names::functions_planes_and_spheres_get_their_name_in_the_form_a_definition_has`.

T35-hash: a4055360

## Pågår
- Ingenting. Sluttrapport sendt til PL.

- e2e: `cas-tools.test.mjs:483` og `cas.test.mjs:287` rettet for K1 (PL sa ja). Berørte e2e (13 filer)
  grønne etter rettingen; `e2e:app` 50/50 grønn. Skjermbilder i `kjoring/skjermbilder/{D345,D344-K1,T38,T36}/`
  (webappen, lyst tema).

## Avtaler med PL
- T35-hashen skrives her straks den finnes (sporet `flate` trenger den).

## Forkastede veier
- T35 i `setika-cas/src/map_parts.rs`: definisjoner går ikke den veien (geo `symbolic::evaluate`).
- Ikke gjort (fantes før, annen årsak): `l(x):=Linje(A,B)`, `Parallell(...)` og `l(x):=$n` der rad n
  er en geometrilinje gir `cas.notPoint`; geometrikommandoer regnes ikke ut symbolsk i definisjoner.

## Neste handling
- Vent på PL (review/rettingsrunde).
