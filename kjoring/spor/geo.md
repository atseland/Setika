# Spor `geo` (bølge 1)

Gren `t3/fix-geo-overlap-errors`, worktree `~/.t3/worktrees/SkoleCAS/t3-504608c5-80f8795d40f33756`.

## Oppdrag (fra PL)
E34 (6) siste ledd først, så E61 (9b), E34 (1)–(5), resten av E34 (6), E61, E22, E21 (1)–(4), E57, E64 (6), E38 (18), E83.

## Ferdig
- E34 (6) siste ledd og resten: `e276ed66` (like forskrifter skjærer bare der begge er definert; ett felles punkt gir punktet, `x, x <= 0` mot `x, x >= 0` gir (0, 0); kalte funksjoner med vilkår gjør `coincide` usann), `57386026` (cherry-pick av cas `3f481357`, `GraphPoints::stretch`), `3a1bab4c` (stretch gir `geo.graphsOverlap` for `x` mot `x, 0 <= x <= 1`, graf langs sirkel; `Nullpunkt` på null-strekning gir `cas.zeroOnInterval`). Tester: `crates/setika-geo/tests/graph_search.rs` `equal_formulas_meet_only_where_both_are_defined`, `a_called_function_brings_its_domain`, `graphs_that_coincide_on_a_bounded_stretch_say_so`, `a_graph_along_a_circle_coincides_with_it`.
- E61 (9b) geo-siden: commit (se git log, «Plan med en likning»), `space/command.rs` `check` gir `space.planeEquation`; test `setika-api` `space_shapes::a_plane_needs_a_first_degree_equation`. Inline i måling venter på cas (test `a_sphere_equation_is_not_a_plane_in_a_measure`, `#[ignore]`).

## Pågår
- E34 (1)–(5).

## Avtaler med PL
- Avtalt direkte med sporet `cas` (melding 22:4x): `3f481357` `GraphPoints::stretch` levert og plukket inn. Bedt om: (A) `space_exact.rs` `shape` godtar bare `Shape::Plane` i `Plan(likning)`; (B) `defined_everywhere(0^x)` = false. Venter på hash.

## Forkastet

## Neste
