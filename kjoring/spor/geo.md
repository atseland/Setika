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
- Rettingsrunde fra PL (G1–G7):
  - G1 `358395e7`: Histogram uten ord leses etter formen (`reading_by_shape`), og ordet skrives bare når lesningen avviker fra formen, så CAS-raden fortsatt følger objektet. Test `values::a_histogram_keeps_its_reading_when_a_slider_breaks_the_form`.
  - G2 `361fa681`: punkt på graf står like innenfor en åpen ende. Test `graph_points::a_point_moves_to_the_end_when_the_domain_shrinks_past_it`.
  - G3 `284706df`: avstand til kule under flyttallsstøy avgjøres eksakt. Tester i `space_shapes::distances_to_spheres`.
  - G4 `cff9a992`: zoom i 3D regner skalaen fra kameraet i oppdateringen. Unit-test i `ui/unit/space-zoom.test.ts`.
  - G5 `997e6498`, `87e1ea18`: `Skjæring(plan, kule)` gir eksakt sentrum og radius (`M = (0, 0, 1), r = sqrt(3)`), og linje mot kule med rot i radien gir eksakte punkter. Test `space_shapes::a_line_meets_a_sphere_in_exact_points`. Rører `cas/rows/mod.rs` (ett navn i en re-eksport).
  - G6 `7ad31a6f`, `41a60a58`: ellipse, hyperbel og parabel fra brennpunkt (og styrelinje) får eksakt likning i `graph/intersect.rs` (`focal_equation`, `directrix_equation`), vaktet av `fits` (likningen må gå gjennom kurven). Test `graph_search::a_conic_from_its_foci_keeps_the_touch_points`.
  - G7 `0f0ea472`: `sample.rs` tar to prøver utenfor rutenettet (andel √5 − 2) før et grunnintervall godtas som flatt. Tester `sample::tests::a_narrow_peak_is_drawn_wherever_it_stands`, `a_dense_sine_is_not_drawn_flat`. Kostnad: glatte kurver bruker dobbelt så mange evalueringer (sin(x) 801 → 1601, x² 1065 → 1273, sin(1/x) 2378 → 3123, tan 4302 → 4860); antall punkter er det samme.
- Regresjonsrunden (Astra, PL): main `4075ff94` flettet inn (`64162815`).
  - P1 `2d4d1984`: G1 er erstattet. Et histogram uten ord er grupperte data, og velges rådata uten ord, legges `rådata` inn i definisjonen (`paths.rs` `histogram_input`, `reading_by_shape` fjernet). Lesningen står når listene endrer lengde; passer de ikke, er histogrammet udefinert. `cas/rows/source.rs` (`follows_text`, utenfor briefen, 3 linjer) sammenligner også mot objektet uten lesningsord (`setika_geo::without_reading_words`), så en CAS-rad uten ord følger objektet. `docs/inntasting.md` oppdatert. Test `values::a_histogram_keeps_its_reading_when_a_slider_breaks_the_form` (P1-blokken feiler uten rettingen).
  - P2 `dbd543ee`: toleransen i `circle_circle` er `64·ε·skala`. Test `geom::tests::circles_touch_only_within_rounding`.
- (b) `45bb30a4`: et tall der `kumulativ` står, gir `dist.flagInterval`/`flagNumber`/`flagTruth` i algebrafeltet og grafikken (`expression/check.rs`). `Binomisk(10, 0.5, 3, 0)` avvises nå som i CAS. Test `distributions::tests::a_number_as_the_cumulative_flag_says_what_to_write`.

## Utelatt (foreløpig)
- G6 rest: brennpunkter eller punkt med rot i koordinatene er lagret som desimaltall, og da gjelder flyttallene: berøringspunktet kan bli forskjøvet (ca. 1e-8), og `Hyperbel((-2, 0), (2, 0), (sqrt(3), 0))` mot asymptoten `x/sqrt(3)` gir to falske punkter ved x ≈ ±7.7e7. Krever eksakte punktkoordinater i geo-tilstanden. Roterte sirkler med vinkler som ikke er hele kvarte omdreininger: E34 (5). Kjeglesnitt gjennom fem punkter bruker flyttall, men tilfellet med brøkpunkter traff.
- G7 rest: en topp smalere enn ca. 0,5 piksler som står mer enn 0,26 piksler fra en prøve, kan fortsatt gå tapt; ingen prøvetaking kan garantere det.
- `pan` i `ui/src/space/motion.ts` har samme mønster som G4 (skala fra forrige bilde); ikke rettet («ikke rett noe annet»).
- E61 (3): meldingen for `Stigning` av loddrett linje må gis i radlaget (`run.rs`, `cas`).
- E61 (5) parseren (`setika-expr`), (7), (8), (11) `cas/rows/parse.rs` `parameter_line`, (9) `cas/names.rs`, (10) `setika-cas`: ikke geo sine filer.
- E61 (6): PL bestemte utelatt; tas med E88 i et eget spor.
- E61 resten (3), (5), (7)–(11): til CAS-sporet i bølge 2 (PL).
- E21 (2): implisitte kurver kan ikke bære punkt med én parameter; trenger lagret posisjon og projeksjon.
- E21 (3): tangent fra punkt utenfor grafen er CAS-kommandoen `Tangent` (`setika-cas`).

## Pågår
Ingenting.

## Forkastet
- P1: ordet alltid i definisjonen (CAS-utdata viste `, frekvenser`), og å fjerne ordet i `object_rows.rs` (regnearkets kopi skal skrive `frekvenser`).

## Neste
Rapportert til PL; venter på fletting.

## Siste kjøring (på `2d4d1984`, main `4075ff94` flettet inn)
- nextest geo, api, num, expr 2012/2012, doc-tester grønne, clippy workspace grønn.
- e2e (28 filer fra `affected`) 299/299 (`testkjor/3b70e794d29e7ff1/f44a960e23cc`), `smoke` 11/11 (`…/2a034654da95`). `e2e:app` ikke kjørt i denne runden (ingen 3D eller src-tauri).
- Merknader: CAS-utdata viser ord i en objektdefinisjon som enkeltbokstaver (`r \cdot \text{å} d a t a`), fra `setika_cas::display_latex`; fantes for `frekvenser` før, nå også for rådata uten ord. Ikke rettet (ikke geo sine filer).

## Forrige kjøring (på `45bb30a4`, main `f5ef404d` flettet inn)
- nextest geo, api, num, expr, space: 2048/2049; feilen `setika-expr::messages every_code_in_the_source_has_a_text_with_the_same_parameters` (`cell.rangeOutsideFunction` i `setika-sheet`) finnes på main.
- doc-tester grønne, clippy workspace grønn, `pnpm -C ui build` ok, `unit` 105/105.
- e2e (28 filer fra `affected`) 299/299, `smoke` 11/11, `e2e:app` 44/44.
