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
- E61 (4), PLs bestilling: `cbcc05e0`. `Sentrum`/`Center` gjør bare krav for kule og sirkel i rommet; ellers `geo.arguments`. Test `space::command::tests::centre_is_told_from_midpoint_by_name`.
- E57: `88e3c783`, `070b77a3` (en skjæring langt ute strekker ikke rammen; `GraphFrame.crossings`, `CROSSING_FACTOR = 50`, test `view_fit::a_crossing_far_out_does_not_stretch_the_frame`), `a39c98fc` (zoom mot pekeren i 3D, `ui/src/space/camera.ts` `zoomToward`, unit-test `ui/unit/space-zoom.test.ts`).
- E83: `fc062f8b`, `6485de8e`. Bildeteksten gjentar ikke y-aksens tekst og står til høyre for aksen. Test `curve_labels::a_caption_is_not_repeated_by_the_axis_and_stays_right_of_it`.
- E21 (4): `e6982000`. Punkt på graf står ved enden når definisjonsmengden krymper forbi det, og går tilbake når den vokser. Endrer en tidligere implementers valg (punktet ble udefinert); begrunnelse: punktet forsvant og alt bygget på det ble udefinert. Test `graph_points::a_point_moves_to_the_end_when_the_domain_shrinks_past_it`.
- E21 (1): `71f4f35f`. Punkt på graf kan animeres og drive et geometrisk sted. Test `graph_points::a_point_on_a_graph_moves_and_drives_a_locus`.
- Docs: `ea1ffeab` (ARCHITECTURE, kjeglesnitt-og-3d).
- (a) E24: `3bffd8a5`. `Histogram(rådata; grenser)`, ordet `rådata`/`data` eller `frekvenser` (geo-forslag) etter komma (`Layout::After(1)`, ikke to semikolon som i PLs eksempel), `geo.histogramAmbiguous`, `geo.histogramOutside`. Test `values::a_histogram_reads_raw_data_with_class_limits_and_never_guesses`, `beta_r2_stat::histogram_rows_explain_what_is_wrong`, `sheet_charts::a_sent_histogram_says_that_the_second_list_is_frequencies`. Utenfor egne filer (meldt PL): `setika-num/src/lib.rs` (re-eksport av `histogram`), `panels/sheet/graphics.rs` (kopien skriver `frekvenser`), `commands_help`, `docs/inntasting.md`, tekst i `error.histogram.forms`.

## Utelatt (foreløpig)
- E22 L3-G-3 (smal topp, tett sinus): ligger i `crates/setika-num/src/sample.rs`, som `stat` eier. Begge reviewerne godtok det som mindre.
- E34 (3) andre kjeglesnitt fra verktøy (ellipse, hyperbel, parabel, fem punkter) bruker flyttallskoeffisienter.
- E61 (2) rest: radien i sirkelen plan–kule vises som desimaltall (`render/space.rs` `value_text`); krever en eksakt visningsform.
- E61 (3): meldingen for `Stigning` av loddrett linje må gis i radlaget (`run.rs`, `cas`).
- E61 (5) parseren (`setika-expr`), (7), (8), (11) `cas/rows/parse.rs` `parameter_line`, (9) `cas/names.rs`, (10) `setika-cas`: ikke geo sine filer.
- E61 (6): PL bestemte utelatt; tas med E88 i et eget spor.
- E61 resten (3), (5), (7)–(11): til CAS-sporet i bølge 2 (PL).
- E21 (2): implisitte kurver kan ikke bære punkt med én parameter; trenger lagret posisjon og projeksjon.
- E21 (3): tangent fra punkt utenfor grafen er CAS-kommandoen `Tangent` (`setika-cas`).

## Pågår
- (b) venter på at `stat` er flettet og PL sier fra.

## Forkastet

## Neste
(b) når PL sier fra; merge main, clippy/nextest/build, berørte e2e og `e2e:app` (3D-zoom), cargo clean, rapport.
