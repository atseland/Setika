# Spor `geo` (bølge 1)

Gren `t3/fix-geo-overlap-errors`, worktree `~/.t3/worktrees/SkoleCAS/t3-504608c5-80f8795d40f33756`.

## Oppdrag (fra PL)
E34 (6) siste ledd først, så E61 (9b), E34 (1)–(5), resten av E34 (6), E61, E22, E21 (1)–(4), E57, E64 (6), E38 (18), E83. Lagt til av PL senere: (a) E24 `Histogram(rådata, grenser)` i `setika-geo` `paths.rs`, etter de gale svarene; (b) `DistributionCommand::flag_error` fra `stat` kalles i `expression/check.rs`, etter at `stat` er flettet til main (PL sier fra).

## Ferdig
- E34 (6): `e276ed66`, `57386026` (cherry-pick cas `3f481357`), `3a1bab4c`, `05662ca4` (cherry-pick cas `ff7a8602`), `19964c43`. Tester i `crates/setika-geo/tests/graph_search.rs`: `equal_formulas_meet_only_where_both_are_defined`, `a_called_function_brings_its_domain`, `graphs_that_coincide_on_a_bounded_stretch_say_so`, `a_graph_along_a_circle_coincides_with_it`, `graphs_are_equal_only_with_the_same_domain`.
- E61 (9b): `f9b51606` (geo: `space.planeEquation`), `05662ca4` (cas-siden), `19964c43` (test `a_sphere_equation_is_not_a_plane_in_a_measure` aktiv). Test `space_shapes::a_plane_needs_a_first_degree_equation`.
- E34 (1): `32ed2409`. Var allerede riktig etter en-flate: arealraden får `geo.polygonCrosses` etter draing, mangekanten beholder verdien. Test `exact_measure::the_area_tool_explains_a_polygon_dragged_to_cross_itself`.
- E34 (2): `6243f05d`. Vinkelverktøyet tar to linjer, lager `Vinkel(l, m)`; vinkelbue i skjæringspunktet (`expression/hooks.rs` `lines_arc`). Tester `tools::the_angle_tool_takes_two_lines`, `cas_all_tools` (nytt tilfelle).
- E34 (3): `f489f086` sirkel gjennom tre punkter eksakt. Test `every_circle_keeps_the_touch_points`.
- E34 (4): `35d2de12` (avgjort søk gir `geo.noPoints`); radmerknad for sirkel/linje og parallelle linjer gjort av `cas` i `f2114439` (gren `t3/fix-cas-command-edge-cases`).
- E34 (5): `4e533e04`. Test `geom::tests::repeated_turns_land_on_the_axes`.
- E22: `65d95732` (`CornerEnv::call`), `c7728cb7` (L3-G-5 toleranse i `geom::circle_circle`, test `circles_touch_only_within_rounding`; L3-C-7 allerede rettet, test `space_definitions_keep_the_written_command_names`).
- E64 (6): `e722b5b8`. Test `exact_measure::distance_from_a_point_to_a_circle`.
- E38 (18): `5d01cc43`, `4c6ca8b2`. Test `space_shapes::segments_in_space_alone_do_not_give_the_smaller_angle`.
- E61 (1): `5970839c`. Avstand mellom kuleflate og punkt, linje, plan og kule; eksakt når det er skrevet inn. Test `space_shapes::distances_to_spheres`.
- E61 (2): `0358ed05`. `Skjæring(linje, kule)` gir eksakte punkter. Test `space_shapes::a_line_meets_a_sphere_in_exact_points`.
- E61 (4), geo-delen: `3d4d360b`. `Midtpunkt(kule)` og `Midtpunkt(sirkel i rommet)` gir sentrum som punkt. Test `space::the_midpoint_of_a_sphere_or_circle_in_space_is_its_centre`. Avtale med PL: alias `Sentrum` på Space-raden i registeret og at radlaget lar romkall med objekter gå til geo, er gitt til `cas`.

## Utelatt (foreløpig)
- E22 L3-G-3 (smal topp, tett sinus): ligger i `crates/setika-num/src/sample.rs`, som `stat` eier. Begge reviewerne godtok det som mindre.
- E34 (3) andre kjeglesnitt fra verktøy (ellipse, hyperbel, parabel, fem punkter) bruker flyttallskoeffisienter.
- E61 (2) rest: radien i sirkelen plan–kule vises som desimaltall (`render/space.rs` `value_text`); krever en eksakt visningsform.
- E61 (3): meldingen for `Stigning` av loddrett linje må gis i radlaget (`run.rs`, `cas`).
- E61 (5) parseren (`setika-expr`), (7), (8), (11) `cas/rows/parse.rs` `parameter_line`, (9) `cas/names.rs`, (10) `setika-cas`: ikke geo sine filer.
- E61 (6): ikke prøvd (ingen kjent feil).

## Pågår
- E57, E83, E21, så PLs (a) og (b).

## Forkastet

## Neste
E57, E83, E21, (a), (b), docs, merge main, tester, cargo clean, rapport.
