# Spor `cas2` (bølge 2)

Gren `t3/fix-cas2-algebra-cases`, worktree `t3-c6df4909-…`. Brief fra PL: E90; E46 (N4); E92; E33, E45, E58, E59,
E55, E63, E64 (1)–(5), (7), E62 (2)–(5), (7), E20a, E20b; E61 (3), (5), (7)–(11), E21 (2), (3); E51; B33; `KLøs` alle tall over ℂ.

## Avtaler med PL

### Til PL
- Sporet ui (2026-12-17) ba om E85 (3) (≈-knappen ved frie parametere og betingede svar, `result.rs::decimal_lines` og
  `cas/rows/compute.rs`), E40 (1) (`NLøsODE`/`Retningsfelt` uten navn, `cas/engine.rs`), E40 (2)/(7)
  (`cas/rows/compute.rs`, `figure_notes.rs`) og E38 (23) (`cas/rows/locals.rs`, `parse.rs`). De står ikke i briefen
  til cas2, så sporet tar dem bare hvis PL legger dem til. [kode] etter ui-sporet, ikke sjekket av cas2.
- `ui/src/components/math/InputError.tsx` (ui-sporet): rett-knappen må godta `parse.spacedProduct` som
  `parse.product`. Bedt om hos ui-sporet 2026-12-17.
- PL 2026-12-17: E85 (3), E40 (1), (2), (7) og E38 (23) er cas2 sine, sist i køen. `result.rs` eies nå av cas2.
- cas2 har rørt `setika-api/src/result.rs` og `a11y/speech.rs` (to linjer hver, for `AlleKomplekse`).

## Ferdig

- **E90** (galt svar) og **punkt 8** (`KLøs` over ℂ), commit `03a19f80`. `solve/parametric.rs`: `identity_cases` gir
  tilfellet også når likningen har definisjonskrav på den ukjente (løser likningen på nytt med parameterverdiene,
  `on_domain`), når det ikke finnes andre røtter, og når telleren ikke har den ukjente (`x/x = a`). Ny `everywhere`
  for «alle verdier» over ℝ og ℂ (over ℂ: `x ∈ ℂ når x ≠ 0`). `condition::ALL_COMPLEX` (`AlleKomplekse`) vises `x ∈ ℂ`;
  `command/run.rs::solve_exact` gjør `Alle` om for `KLøs`. Også `setika-api/src/result.rs` og `a11y/speech.rs`
  (to linjer, ingen eier) for den nye formen. Tester: `setika-cas::case_answers`
  `identities_on_the_domain_are_kept_without_other_roots`, `complex_solve_says_all_complex_numbers` (feilet før).
  Uendret etter brukerens valg om drøfting: når en rot finnes og betingelsene utelukker tilfellet
  (`sqrt(x)^2 = a x` gir `x = 0 når a ≠ 1`), står tilfellet ikke.
- **E90, nærliggende former**, commit `bcbc2821`. Identitetstilfellene følger forutsetningene: en
  parameterforutsetning som utelukker verdien fjerner tilfellet, og krav på den ukjente (`x > 0`) går inn i
  `on_domain`/`everywhere`. Med grenser (`-5 <= x <= 5`) legger `inequality/mod.rs::identity_in_window` til
  tilfellet. Test: `case_answers::identities_respect_assumptions_and_bounds` (feilet før).
  Uendret: `Løs(a x + b = 0, 0 <= x <= 3; x)` gir `cas.boundUndecided` som før.
- **E46 (N4)**, commit `83797ef5` (erstatter `552ef352`). Sjekken ligger i tolkeren
  (`setika-expr/src/decimal_comma.rs::mixed_solve`, kalt fra `parse_with`), så alle felt dekkes: blander leddene i
  `Løs`/`KLøs`/`LøsODE` likninger og rene aritmetiske uttrykk, og teksten har komma mellom sifre, gir
  `decimalComma` med forslaget (ikke `{}`). `Løs(3x = 1,5)` gir nå `decimalComma` i stedet for
  `cas.solveInterval`. Tester: `setika-api::it school::a_decimal_comma_in_solve_is_an_error_with_the_fix`, enhetstest
  i `decimal_comma.rs`.
- **E92**, commit `cd89c5e0` og `83797ef5`. `cas/names.rs::object_value`: LaTeX lages fra definisjonsuttrykket
  (`definition_expr`), ikke fra teksten tolket uten kontekst. Test:
  `school::words_in_object_definitions_stay_whole_in_latex`.

- **E45**, commit `6132e1ee`. `analysis.rs::scan`: eksakte røtter slås bare sammen når verdiene er like
  (1e-12), ikke innen 1e-6 absolutt; `side_sign` ser naboer ned til 1e-12. `Toppunkt(x^3/3 - x^2/4000000)` gir
  `(0, 0)`, ikke `{}`. Test: `n8_analysis::close_extrema_are_kept_apart` (feilet før). `integrate/abs.rs`
  (1e-6 i kontrollen av at alle røtter er kjent) er ikke endret: røttene der er eksakte, og 1e-6 brukes bare til å
  se om søket fant en ukjent rot.
- **E58 (2)**, commit `0783bec4`. `inequality/sign_chart.rs::end_expr` merker en grense funnet ved søk som
  tilnærming, så raden vises med «≈» og appens sifre (`Løs(e^x > x^2)`). Dekker også E58 (3) for ulikheter. Test:
  `solve_wrong_answers::searched_inequality_bounds_are_approximations` (feilet før).
- **E58 (5)**, commit `1d5e21ef`. Ny `inequality/parametric.rs`: lineær ulikhet med parametre. Fortegnet fra
  antakelsen gir retningen (`a x > 1, a > 0` gir `x > 1/a`). Uten antakelse og med én parameter drøftes
  tilfellene (`a > 0`, `a < 0`, `a = 0`), som for likninger. Med flere parametre gir den ny kode
  `cas.inequalityParameterSign`, som sier at eleven kan skrive fortegnet. Test:
  `solve_wrong_answers::linear_inequalities_with_a_parameter`.

- **E33 (L2-C-8 og asin(sin))**, commit `0f06d57d`. `setika-geo/src/angles.rs`: `Arg` gir en vinkel og følger
  gradmodus som `atan` (`Arg(1 + i)` = 45). `node/functions.rs::inverse_of_own`: `asin(sin(u))`, `acos(cos(u))`,
  `atan(tan(u))` for tall `u` gir hovedgrenen (`asin(sin(140))` = 40 i grader, `asin(sin(2))` = π − 2). Tester:
  `beta_r1_cas::arg_follows_the_angle_unit`, `an_inverse_of_its_own_function_gives_the_principal_angle`.
  `numbers.rs` og `beta_r2.rs` justert: `asin(sin(40))` er nå eksakt, og `acos(cos(10^-8))` gir 10^-8.
- **Produktgruppen** (brukerens regel Q2/Q11/Q14/Q16 står), commit `1ea59e21`. `ke` med glideren k er k·e (Q11;
  et ukjent ord som `be = 5` beholder `be := 5`). Unntaket for variabelen `Løs` løser for gjelder bare inni kallet
  (E59 F4). `axsin(x)` gir `parse.product` med `a*x*sin` (E55 K4). Ny kode `parse.spacedProduct` når mellomrom står
  der gangetegnet mangler (`b t`, `x 2^x`, L2-C-11), med samme forslag. Uendret etter regelen: `xf(x)`, `v_0 t`,
  `t Vektor(A, B)`, `x f(x)` gir feil med forslag om gangetegn (E55 K4, E58 (7), E61 (5), E63 (8)). Test:
  `domain::products_without_a_sign_get_the_rule_and_a_suggestion`.

- **E33, resten**: `9bb41ebd` `e^(qπi)` med eksakte vinkler gir cos + i sin (`node/powers.rs::euler`, test
  `beta_r1_cas::euler_gives_exact_values`). `a87429a0` grenser mot ±∞ prøver x = ±1/t² og konjugatsetningen før
  tallsøket (`calculus.rs`; `x²(1−cos(1/x))` gav før «ingen grense», nå 1/2; test
  `g10_limits::limits_at_infinity_through_the_reciprocal_and_the_conjugate`). `42a54bd6` en likning som holder på et
  stykke gir stykket også med grenser (`Løs(abs(x) = x, -5 <= x <= 5; x)` = `{0 <= x and x <= 5}`; test
  `solve_wrong_answers::a_stretch_with_bounds_is_the_answer`). `8e13bc85` en periodisk familie der bare noen medlemmer
  er i definisjonsmengden deles i restklasser (`solve/candidates.rs::residue_classes`; `Løs(cos(x)/(1 + sin(x)) = 0)`
  gir π/2 + 2kπ i stedet for `cas.veryManySolutions`; test `solve_wrong_answers::families_with_excluded_members_keep_the_rest`).

- **E55 K2 og O11**, commit `60606e5c` (`parser/mod.rs`). Et ord av bare kjente navn (`ab` med glidere a og b)
  foreslår produktet `a*b`, også for `ab =` (før `ab := 6` og et tomt forslag); tre punkter `ABC` foreslår
  `Mangekant(A, B, C)` (før `Avstand(A, B)`). Test `domain::words_of_known_names_suggest_what_they_are`.
  K5 og K6 er ikke gjenskapt på denne grenen: `u = [1/3, 2]`, `2u` gir `[2/3, 4]`; `Løs(x+y=2, x-y=0; x, y; 1)`
  gir `parse.semicolonOnce` uten forslag.
- **E62 (5)**, commit `7ca02420`: `Standardform` sjekker sifferantallet før verdien. Test
  `missing_commands::standard_form_errors_are_codes`.
- **E64 (2)**, commit `3eca97c7`: `sin_table`/`tan_table` har π/12 og 5π/12 (`sin(π/12)` = `sqrt(6)/4 - sqrt(2)/4`,
  `tan(π/12)` = `2 - sqrt(3)`, også i grader). Røtter fra det numeriske søket som er en brøk med nevner ≤ 12 og gir
  null ved eksakt innsetting, vises eksakt uten ≈ (`solve/nsolve.rs::simple_fraction`, brukt også i
  `candidates.rs::search`): `Løs(acos(x) - 2 asin(x) = π)` = `-1/2`. Tester
  `beta_r1_cas::fifteen_degrees_has_root_values`, `solve_wrong_answers::searched_roots_that_are_simple_fractions_are_exact`.
- **E64 (4)**, commit `1828de74`: `Utvid(sin(x + 30))` i grader gir `cos(x)/2 + sqrt(3)*sin(x)/2`
  (`combine.rs::expand_trig_sums` deler gradtegnet på leddene). Test `beta_r1_cas::expand_splits_angle_sums_in_degrees`.
  `Forenkle(ln(x) + ln(y))` står urørt med vilje: `ln(x·y)` gjelder ikke for negative x og y.
- **E62 (2)**, commit `9a47e13c`: `Asymptote(tan(x))` = `x = π/2 + k·π (k ∈ ℤ)`; også `cot`, `sec`, `csc` og nevnere
  med `sin`/`cos` (`1/(1 + sin(x))`). Hvert medlem k = −2..2 prøves med ensidige grenser; blandet (`x/sin(x)`) gir
  fortsatt `cas.asymptotePeriodic` med ny tekst. Grensemotoren (`calculus.rs::pole_side`) gir nå ±∞ for tall/0 med
  dobbel rot i nevneren (`Grense(1/(1 + sin(x)); x, -π/2)` ga «ingen grense»). Tester
  `missing_commands::periodic_asymptotes_are_families`, `a_double_pole_has_a_signed_infinite_limit`.
  `docs/inntasting.md` oppdatert.

- **E64 (1)**, commit `80d328ed`: tredjegradslikninger med tre irrasjonale reelle røtter gis eksakt på cosinusform i
  `Løs`/`KLøs`/`Nullpunkt` (`solve/polynomials.rs::three_real_cubic_roots`, kontrollert mot `verify::real_roots`).
  Bare i disse kommandoene (`with_cubic_form` i `command/run.rs`), så integraler beholder korte desimaler. Test
  `solve_wrong_answers::cubics_with_three_irrational_roots_are_exact`; `solve_exact_first`, `decimals` og
  `searched_inequality_bounds_are_approximations` justert.
- **E63 (6)**, commit `cdc3b36b`: innebygde funksjoner av en liste regnes ledd for ledd (`ln({1, 2})`,
  `vector.rs::node`). Test `missing_commands::builtin_functions_of_a_list_act_on_each_item`.
- **E58 (8)**, commit `8c68d091`: grenser på den ukjente blir et vilkår på parameteren når roten har én parameter
  (`inequality/window.rs::bounds_on_parameter`; `Løs(5x - 2y = -2, 0 <= x <= 4; x)` gir `x = 2y/5 - 2/5 når
  1 <= y <= 11`). Test `solve_wrong_answers::bounds_on_the_unknown_become_a_condition_on_the_parameter`.
  `x^2 = a` med grenser gir fortsatt `cas.boundUndecided` (to røtter).
- **LIMITATIONS**, commit `0aef83d3`: cosinusform, gjenkjente brøkrøtter, asymptotefamilier og parametervilkår.
- **E61 (3)**, commit `465b59ea`: `Stigning` av en loddrett linje gir `cas.slopeVertical`, av en linje i rommet
  `cas.slopeSpace` (før et tall eller en uklar feil). Test `space_shapes::vertical_and_space_lines_have_no_slope`.
- **E61 (8)**, commit `fb3af9d4`: `(1, 2) + t*[1, 1]` i planet blir linja `y = x + 1` (før bare i rommet), med
  `Stigning` og `Skjæring` (`cas/rows/parse.rs::parameter_line`). Test
  `space_shapes::a_parameter_line_in_the_plane_is_a_line`. Med navngitte punkt og vektor vises
  `m = Linje(B, B + u)`.

- **E61 (9)**, commit `b4d96564` og `sync_rewritten`-commiten: en rad med en automatisk navngitt linje skrevet om til
  en punktsum (`(1, 1, 1) + [1, 1, 1]`) tar linjen bort (`cas/rows/sync.rs::sync_rewritten`). Bare raden som
  skrives om; en rad med feil, en rad som trenger glidere og en rad på feil flate beholder objektet som før.
  Bygger andre rader på linjen, blir den stående skjult (`withdraw`). Én linje i `session/rows.rs` (ikke cas2 sin):
  `write_row` kaller `sync_rewritten`. Test `space_shapes::a_line_row_rewritten_to_a_point_sum_drops_the_line`.
- **E21 (2), tangent**, commit `54e07873`: `Tangent(P, c)` for en kurve gitt ved en likning i x og y bruker
  gradienten (`run.rs::implicit_tangent`); nye koder `cas.tangentOffCurve`, `cas.tangentSingular`. Navngitte
  sirkler gir nå eksakt svar i et punkt på sirkelen. Test `missing_commands::tangents_to_implicit_curves`.
- **E21 (3)**, commit `74feaf0a`: `Tangent(P, f)` fra et punkt utenfor grafen gir tangentene gjennom punktet
  (`run.rs::tangents_through`), `Tangent(P, f, n)` tangent nr. n (registeret: 2 til 3 argumenter). Geometrien deler
  dem i én linje hver (`symbolic::numbered_tangents`, `input/entry.rs`), også fra tangentverktøyet. Nye koder
  `cas.tangentsFromPoint`, `cas.noTangentFromPoint`, `cas.tangentNumber`; `cas.tangentOffGraph` er fjernet. Tester
  `missing_commands::tangents_through_a_point_off_the_graph`, `space_shapes::tangents_through_a_point_are_one_line_each`,
  `graph_points::tangent_tool_from_a_point_off_the_graph_gives_each_tangent_or_nothing`; eldre tester justert.

- **E51**, commit `6310e71e`: et skjult glidernavn (`a_r1`) hopper over navn som står som helt ord i en rad
  (`row_sliders.rs::hidden_name`), og gir eleven et objekt navnet til en radglider i Egenskaper, får glideren et nytt
  skjult navn først (`setika-geo/src/construction/edit.rs::rename`). Test
  `row_sliders::hidden_slider_names_leave_the_students_names_alone`.
- **B33**, commit `496ef067`: `a := 2` er felles, radglidere hører til raden; låst med
  `row_sliders::a_written_slider_is_global_and_a_made_one_belongs_to_its_row` og skrevet i `en-flate.md`.
- **E40 (1)**, commit `7e4f7fbc`, `3c9f5c0d`: `NLøsODE`/`Retningsfelt` uten navn står som skrevet og tegnes
  (`cas/engine.rs::compute`); koden `tool.drawnInGraphics` er fjernet. Test
  `cas_buttons::the_commands_that_only_draw_are_drawn_under_every_spelling`.
- **E40 (7)**, commit `f46a5e9f` og rettingsrunden `4621b378`: en vist rad (funksjon, punkt, sirkel) skrevet om med et
  navn som mangler, skjuler objektet (beholdes for angre og avhengige) og står uvist (`sync.rs::sync_where`,
  `compute.rs` sin `shown`). «Lag glidere» viser den nye definisjonen (`row_sliders.rs::make_sliders`), og en rettet rad
  vises igjen (`sync.rs::sync_rewritten` får radene før omskrivingen); et objekt skjult i Egenskaper står skjult.
  Tester `row_sliders::a_shown_row_rewritten_with_a_missing_name_is_not_shown_until_sliders_are_made`,
  `row_sliders::a_row_waiting_for_names_is_shown_again_once_fixed`. Fasiten `cas_rows_golden.json` (scenario «avvist
  omskriving») er oppdatert. Utenfor cas2: `session/rows.rs` (`sync_rewritten(c, rows, row, &old_rows)`) og en kommentar
  i `session/tests.rs`. `withdraw` for punkter ble prøvd og forkastet (se Forkastet).
- **E85 (3)**, commit `701f43f7` og rettingsrunden `4621b378`: svar med frie navn, betingelser eller perioder har en
  desimalform (`result.rs::symbolic_decimal`) når et tall blir desimaltall; betingelsen står i verdien, så den snudde
  raden beholder den i lagret svar, opplesing og eksport. I et dokument med desimalsvar står slike svar som desimaltall
  fra starten (sporets valg). Tester `answer_form::answers_with_parameters_and_conditions_have_a_decimal_form`,
  `answer_form::a_flipped_conditional_answer_keeps_its_condition`, `answer_form::a_decimal_document_shows_parameters_with_decimals`;
  fasiten får `alternate` på `Nullpunkt`/`Ekstremalpunkt` av `sin` (`x = k·π`). `inntasting.md` beskriver det.

## Utelatt (med grunn)

- E21 (2), punkt på en implisitt kurve: ikke bygget. `PunktPå(c, 1)` gir `geo.arguments`, `P := Punkt(c)` vist gir
  `geo.vectorRequired` (også for en sirkel `k` skrevet som likning). `Definition::PointOnObject` lagrer én parameter
  (`f64`); en implisitt kurve har flere grener og ingen naturlig parameter. Det krever en ny definisjon (startpunkt
  og Newton langs gradienten, endret filformat) eller sampling som et sted (avhenger av utsnittet), og draing i UI.
  PL 2026-12-17: går til bølge 3. [kode]
- Restene i LIMITATIONS: se «Rettingsrunde, LIMITATIONS-rester» under.

## Rettingsrunde (PL 2026-12-17)

### PLs avgjørelser
- E40 (2) og E38 (23) er godtatt (ikke feil) og fjernes fra `docs/gjenstar.md` av PL.
- E21 (2) (punkt på en implisitt kurve) går til bølge 3.
- Godtatt utenfor cas2 sitt eierskap: `session/rows.rs`, `session/tests.rs`, `a11y/speech.rs`, `cas_rows_golden.json`.

### Ferdig (hver test feilet på kilden før rettingen; sjekket ved å sette tilbake `HEAD~1` av kildefilene)
- **F1 (E62 (2), blandede familier)**, `8dcac608`. `asymptote.rs::periodic_families` avgjør hvert medlem: periodedelen
  må gjenta seg (`repeats`, strukturelt; `same_value` kan ikke vise `sin(x + 2π) = sin(x)`), og en algebraisk
  faktor (`split_periodic`) kan bare ha eksakte røtter uten parameter. Medlemmer der en slik rot treffer, prøves med
  grenser og blir unntak `k ≠ n`: `Asymptote((x - 3π)/sin(x))` = `x = k·π (k ∈ ℤ, k ≠ 3)`, `x/sin(x)` gir `k ≠ 0`,
  `ln(cos(x))` gir familien. Ellers `cas.asymptotePeriodic` med råd om avgrenset definisjonsmengde (summer som
  `x/sin(x) - 3π/sin(x)`, `ln(x) tan(x)`). Grensemotoren merker svar som numeriske selv når grensen er eksakt, så
  flagget settes tilbake rundt grenser og røtter; det rettet også `Asymptote(tan(x) + x)` og `x/sin(x)` på et
  intervall, som viste desimaltall. `angle.rs`: periode 1 skrives `k`, ikke `k·1`. Test
  `missing_commands::periodic_asymptote_families_list_their_exceptions`. LIMITATIONS, `inntasting.md` og
  feilteksten (nb, nn, en) oppdatert.
- **F2**, `25a86385`. `KLøs(1/sin(x) = 1/sin(x); x)` gav `{x ∈ ℂ}`; nå `{x ∈ ℂ når sin(x) ≠ 0}`. `everywhere`
  lister røttene til kravet når de er eksakte og uten parameter (`x ≠ a`), ellers står kravet (`x^5 + x + 1 ≠ 0`).
  `Løs` med parametre gikk rett til «alle x» og gjør nå det samme (`Løs((x^2 - a^2)/(x - a) = x + a; x)` =
  `{x ∈ ℝ når x ≠ a}`). Test `case_answers::identities_keep_exceptions_that_cannot_be_listed`.
- **F3, F4**, `48be9c89`. `implicit_tangent` avgjør null eksakt (`decide`) før toleransen 1e-9
  (`Tangent((0, 0), x + y/10000000000 = 0)` gav `x = 0`); `tangents_through` teller like linjer én gang
  (`Tangent((0, 0), (x^2 - 1)^2)` gav `y = 0 ∨ y = 0`). Tester i `missing_commands`.
- **E59 F6**, `3d792e00`. En tallrot som rundes av til ti siffer utenfor definisjonsmengden, rundes mot innsiden
  (`command/run.rs::rounded_inside`): `Løs(ln(x^2 - 2) + 27 + x = 0, 0 <= x <= 3; x)` = `x = 1.414213563`, ikke
  `1.414213562` (under √2). Heltall rundes ikke (E58 (3), pol ved 1, beholder alle siffer). Test
  `case_answers::a_root_next_to_the_domain_edge_is_rounded_inwards`; `numeric_leftovers` justert.
- **E58 (4)**, `31e5224c`. Hintet teller `;` for seg (`commands_help/complete.rs`): etter komma `<Antakelse>`,
  etter semikolon `<Variabel>`. Tester i `commands_help/tests.rs`.
- **E61 (7)/(8)**, `1b0fae1f`. En navngitt parameterlinje vises som den uten navn, med parameteren eleven skrev
  (`cas/names.rs::with_parameter`, tekstbytte av `t` fordi midtprikken ikke tolkes): `m := (0, 0, 0) + s*[0, 0, 1]`
  = `m = (0, 0, 0) + s·[0, 0, 1]`; i planet `l: y = x + 1`. `Linje(P, v)` er uendret. Tester i `space_shapes`;
  `inntasting.md` oppdatert.
- **ARCHITECTURE**, `a72ed953`: tangent fra et punkt utenfor grafen er beskrevet.
- **E64 (3)**, `6d19af56` (funnet under LIMITATIONS-sjekken). `Avstand(Midtpunkt(A, B), (0, 0))` og
  `d := Avstand(Midtpunkt(Linjestykke(A, B)), (0, 0))` stod som ekko uten verdi, mens LIMITATIONS lovet desimaltall.
  En figurrad uten eget objekt viser nå tallet konstruksjonen regner (`figure_answer.rs::figure_outcome`), merket ≈
  og med navnet foran. Bare tallmål (`Avstand`, `Areal`, `Omkrets`, `Stigning`, `Lengde`, `Radius`, `Volum`,
  `Overflate`, valgt i registeret): `ErParallell(…)` ville ellers vist `0` for usann, og vinkler har grader
  (`6d19af56`, innsnevret i commiten etter). Tester `exact_measure::a_measure_of_a_point_built_in_the_row_shows_the_figure_value`,
  `a_yes_no_question_built_in_the_row_is_not_shown_as_a_number`.

### Valg sporet tok
- E59: runder mot innsiden med appens ti siffer, unntatt når avrundingen gir et heltall (der gjelder E58 (3)).
- E61: parameternavnet settes inn med tekstbytte i den viste teksten og LaTeX-en.
- F1: konservativ regel; alt den ikke kan avgjøre gir feilkoden med råd, aldri en familie som kan være feil.
- F2: krav som ikke kan listes, står som `n ≠ 0` i svaret.

### Funn (ikke rettet)
- `d := Avstand(Midtpunkt(A, B), (0, 0))` viser nå `d ≈ 3.807886553`, men en rad under som bruker `d`
  (`d + 1`) gir `cas.notPoint`, også når `M := Midtpunkt(A, B)` står på egen CAS-rad (fantes på main; der stod
  `d`-raden som ekko). Står i LIMITATIONS. [kode]
- Tre LIMITATIONS-rester oppfyller ikke kravet (riktig svar, ≈ eller feilkode med råd): E20a (lista kan mangle en
  rot eller topp), E61 (10) (`Avstand`-raden står som ekko) og E63 (4) (`Sum(n/2^n; n, 1, N)` står uregnet). [kode]
- `Tangent((0, 0), x^2 + y^2 = 1)` (punkt inni en sirkel skrevet som likning) står som ekko uten svar eller
  feilkode. Ikke i cas2 sin liste. [kode]

### Rettingsrunde, LIMITATIONS-rester
Hver linje: (a) hva eleven ser nå, (b) hvorfor matematikken eller motoren ikke gir mer. Sjekket med `gap_runner` på
grenen. E20a, E61 (10) og E63 (4) oppfyller ikke kravet (se Funn).
- E63 (1): (a) ubestemt `Integral(sqrt(x^2 - 5x^4); x)` gir `cas.cannotIntegrate`; det bestemte gir riktig verdi.
  (b) Antideriverte er `abs(x)·(…)/x`, som er 0/0 i x = 0; en form uten deling krever deling i fortegnsintervaller.
- E63 (2): (a) `Integral(e^(-x^2/(2 s^2)); x, -inf, inf)` = `sqrt(2)·sqrt(π)·abs(s)`, som er riktig for alle s ≠ 0.
  (b) `abs(s)` er riktig svar uten forutsetning; antakelser fra en annen rad leses ikke, og en antakelse inni
  `Integral` gir `parse.optionsMain`.
- E63 (3): (a) `cas.improperUnknown` med råd. (b) `1/(1 + x^4)` har en elementær antiderivert, men motoren
  faktoriserer ikke over irrasjonale tall (`x^4 + 1 = (x^2 + √2 x + 1)(x^2 - √2 x + 1)`); `sin(x)` på [0, ∞)
  divergerer.
- E63 (4): (a) `Sum(1/n^3; …, inf)` og `Sum(1/(n^2 + 1); …)` gir `cas.noClosedForm`; `Sum(n/2^n; n, 1, N)` står
  uregnet. (b) ζ(3) har ingen lukket form; summen med `n^2 + 1` krever hyperbolske funksjoner; symbolsk N krever
  summasjon av n·xⁿ, som ikke er bygget.
- E63 (5): (a) `Toppunkt(a x^2 + x)` gir `cas.parameterSign` med råd om å skrive fortegnet. (b) Typen avhenger av
  fortegnet til a, og svaret har ikke betingelser (brukerens valg Q8).
- E63 (7): (a) `Sum(1/n^2; n, 400, inf)` gir `cas.noClosedForm`. (b) Halen er ζ(2) minus 399 ledd; `MAX_TERMS`
  (300) i `rational_series.rs` stopper utregningen.
- E62 (3): (a) `NedreTrappesum(sin(10x); 0, 10, 20)` gir et eksakt uttrykk, kontrollert numerisk (−9,9703); mange
  topper gir `cas.stepSumExtrema`. (b) Minste verdi i hver del krever alle stasjonære punkter; maks 1000 deler.
- E62 (4): (a) `SumUnder(…; …)` gir `parse.noOptions`; ukjente navn gir ukjent kommando. (b) Navnene er
  agentgjetninger, ikke kommandoer; areal mellom grafer uten grenser er ikke bygget.
- E62 (7): (a) `NedreTrappesum(x^2; 0, 1, 3)` = `5/27`; med desimaltall vises ti siffer. (b) Riktig svar; fasiten
  er rundet.
- E64 (3): rettet (over). Et punkt som er dratt, gir desimaltall med ≈, fordi verdien bare finnes i figuren.
- E64 (5): (a) `Binomisk(10, 0.3, 4)` og med `3/10` gir `0.200120949` (≈). (b) Nevneren 10¹⁰ er over
  `EXACT_DENOMINATOR` (1000); svaret er riktig avrundet.
- E64 (7): (a) Desimalsvar med ≈ der fasiten er numerisk. (b) Ingen feil: de fleste av sakene har fasit i numerisk
  modus.
- E20a: (a) Røtter og topper fra det numeriske søket vises med ≈; en smal topp eller rot uten fortegnsskifte mellom
  prøvepunktene kan overses, så lista kan mangle et punkt. Eksakte former finnes for polynomer (også tre irrasjonale
  røtter, `2·cos(…)`). (b) Et søk på et endelig rutenett kan ikke garantere alle røtter i en generell funksjon.
- E20b: (a) Ikke gjenskapt: et utvidet produkt av to fjerdegradsfaktorer uten rasjonale røtter og et produkt av to
  femtegradsfaktorer faktoriseres riktig. Finner søket ingen deling, står uttrykket urørt (riktig, men ikke delt).
  (b) Søket etter faktorer er begrenset i antall kandidater og grad; det kan ikke garantere at alt deles.
- E61 (5): (a) `t Vektor(A, B)` gir `parse.spacedProduct` med forslaget `t*Vektor(A, B)`. (b) Brukerens regel om
  gangetegn (Q2/Q11).
- E61 (10): (a) `l: (1, 0, 0) + t*[1, a, 0]` med ukjent a gir `cas.notPoint`, og en `Avstand`-rad til den står som
  ekko uten svar. (b) Retningen er ukjent, så linja kan ikke bygges i figuren; `Løs(Avstand(…) = 2; a)` med
  punktene skrevet inn gir eksakt svar.
- E61 (11): (a) `r(t) := P + t*[v]` gir punktfunksjonen `(2t + 1, 2, t + 3)`. (b) Etter design: en funksjon med
  parameterliste er en funksjon, ikke en linje.

## Pågår

- Ingenting. Sluttsjekk etter rettingsrunden, med main `cd1259cc` flettet inn: `cargo nextest run` for de fem cratene
  2420 bestått, doc-tester, clippy, fmt, `cargo check --workspace --all-targets`, kontrakttesten (ingen endring) og
  `pnpm -C ui build` grønne. `pnpm -C ui e2e:files` (28 filer fra `affected`) feilet på én test av 360:
  `autocomplete.test.mjs` låste det gamle hintet (`<Variabel>` etter komma). Testen er oppdatert (utenfor cas2, følger
  E58 (4)), og bare den fila er kjørt på nytt og består, logg `.git/testkjor/582cf79db956ed63/69093dd51bac/logg.txt`; hele kjøringen
  `.git/testkjor/27e47a0b383d67df/6c9e1926ce99/logg.txt`. `pnpm -C ui smoke` 11 ok, logg
  `.git/testkjor/586fbaafc3988551/2a034654da95/logg.txt`. Etter innsnevringen av E64 (3): `cargo nextest run -p
  setika-api -p setika-expr -p setika-cas` 1847 bestått, clippy rent, ni CAS-, figur- og flatefiler i e2e 117 ok,
  logg `.git/testkjor/493e5d07af96a34b/14aafd7c4e35/logg.txt`. `e2e:app` ikke kjørt (ingen endring i `src-tauri/`).

## Forkastet

- E40 (7) med `withdraw` for andre objekter enn funksjoner: når en annen rad bygger på punktet, blir det skjulte objektet
  stående med navnet, og raden leses som likningen `A == (b, 2)` uten «Lag glidere». Erstattet av skjuling for alle slag.
- E40 (7) med et felt i `Row` for «venter på navn»: radene leses fra dokumentet ved hvert kall, så feltet måtte lagres i
  radens tag (`storage/document.rs`, sporet `fil` sitt). Erstattet av sammenligning med radene før omskrivingen.

## Neste handling

- Rapport til PL om rettingsrunden. Venter på fletting.
