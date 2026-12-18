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

T35-hash: a4055360

## Pågår
- D345

## Avtaler med PL
- T35-hashen skrives her straks den finnes (sporet `flate` trenger den).

## Forkastede veier
- T35 i `setika-cas/src/map_parts.rs`: definisjoner går ikke den veien (geo `symbolic::evaluate`).
- Ikke gjort (fantes før, annen årsak): `l(x):=Linje(A,B)`, `Parallell(...)` og `l(x):=$n` der rad n
  er en geometrilinje gir `cas.notPoint`; geometrikommandoer regnes ikke ut symbolsk i definisjoner.

## Neste handling
- T34, så D345 og K1.
