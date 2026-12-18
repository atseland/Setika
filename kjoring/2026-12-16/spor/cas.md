# Spor `cas` (bølge 1)

Gren `t3/fix-cas-command-edge-cases`, worktree `t3-7c53abed-…`. Brief fra PL: E65 (1)–(3), E43, E35 (1), (2), (5), (6), (7), E85 (1), E42, E38 (7), (16), (20), (27), (29). Lagt til av PL:
E62 (6), E37 (3), `Hvis` med avgjort sannhetsverdi, E61 (4) (Sentrum-aliaset for geo), KLøs-vilkår.

## Avtaler med PL

- PL svarte ja: `cas` eier `crates/setika-geo/src/symbolic/` og `crates/setika-geo/src/lists.rs` i bølge 1, og tar også
  E62 (6). Sporet `geo` får ikke de filene.
- Sporet `geo` har fått små tillegg i `setika-cas` etter forespørsel (se Ferdig); hashene er sendt dem og PL.
- E61 (4): PL valgte (a): aliaset committes nå; `space_shapes::a_one_argument_centre_is_an_error_for_lines_and_circles_in_space`
  er rød på denne grenen alene til geos begrensning («Sentrum» bare for kule og sirkel) er flettet. PL kjører den da.
- Endrede agentvalg: E85 (1) («Forenkle utvider … som i andre CAS») meldt til PL; T4-C-1 (`Bytt` utenfor vilkårene ga
  `cas.formulaNotValid`) godtatt av PL, som fører det i loggen.

## Gjenskapt (gap_runner, 2026-12-16)

E65 (1), (2), (3); E43; E35 (2), (5), (7); E85 (1) (`sqrt(x)^2` i eksakt rad og `Forenkle`); E42 (`Hvis`-form); E38 (7), (20), (27).
Ikke gjenskapt ennå: E35 (1) (rad viser 2704813830 med ≈, sjekkes mot eksakt verdi), E35 (6) (eksakt rad), E38 (16), (29)
(trenger annen avrunding enn gap_runner).

## Ferdig

- **E35 (2)**, commit `16792c9c`. `solve/parametric.rs::identity_cases`: grenen `x ∈ ℝ når a = 0 og b = 0` legges til når
  likningen blir 0 = 0 og en rot fortsatt gjelder der; formelomforminger (`y = a x + b`, `E = m v^2/2`) er uendret
  (brukerens valg om drøfting). `Bytt` inn i grenen gir `{x ∈ ℝ}` (`command/run.rs::substitute`). Tester:
  `setika-cas::case_answers` `the_case_where_every_value_solves_the_equation_is_kept`,
  `substituting_into_the_identity_case_gives_all_values`. Docs: `docs/inntasting.md` (forslag fra sporet).
- **E43 del 1**, commit `d71acabc`. `command/mod.rs::summary_requirements`: `Løs` leser kravene i leddene til
  listeoppsummeringer i den skrevne formen (`Sum(x/x, x) = 1` gir `{}`; også `Produkt`, `Snitt`). Test:
  `setika-cas::solve_wrong_answers` `requirements_in_list_summaries_are_kept` (feilet uten rettingen).
- **E43 del 2**, commit `287111ce`. `setika-geo/src/lists.rs::claims`: `sum`/`product` er alltid oppsummeringene
  (A3); unntaket for innebygde navn med ukjente gjelder bare `min`/`max`. Test: `setika-api::it`
  `list_semicolon::lowercase_sum_and_product_are_the_summaries` (feilet uten rettingen).
- **E65 (1), (2)**, commit `cb3a4dc5`. `calculus.rs`: `through_logarithm` (1^∞ eksakt via ln),
  `parameter_cases_at_infinity` (tilfeller med én parameter), ellers `cas.limitParameter`; `asymptote.rs`:
  `u^v` gir loddrett asymptote fra grunntallet. Tester: `g10_limits` `limits_at_infinity_with_an_unknown_number`,
  `limits_of_the_form_one_to_infinity_are_exact`. Docs: `crates/setika-cas/LIMITATIONS.md`.
- **E35 (5)**, commit `1f6c5bf6`. Skjulte alias (`alt`) i `commands.rs`, `Viss` i `builtins.rs`, og i
  `commands_help/registry/*.rs` (`.hidden`), som testene krever. Lagt til: Løys, NLøys, KLøys, LøysODE, NLøysODE,
  Botnpunkt, Skjering, GrafSkjering, SkjeringYAkse, Stiging, Følgje, Rekkje, Antal (og regnearkets `antal`), Viss
  (også regnearkets `viss`), Einingsvektor, GeometriskStad, InnskrivenSirkel, OmskrivenSirkel. Vurdert og droppet:
  a-infinitiv (Forenkla, Derivera, Integrera, Faktorisera: valgfri form, mange navn), `antalviss` (sjelden),
  Spegl, Boge. Docs: `docs/inntasting.md` A8 (forslag fra sporet).
- **E65 (3)** (galt svar), commit `a1d950f8`. `setika-geo/src/symbolic/evaluator.rs`: en definert funksjon sendes
  alltid med sin egen variabel (også `Tangent(b, f(s))`), og uttrykk med definerte funksjoner i én variabel sendes
  som funksjon til kommandoene som tar en (`cas::takes_function`); `Løs` uten variabel får den. Tester:
  `setika-api::it` `function_variable::*` (feilet uten rettingen).
- **E62 (6)**, commit `fe19b285`. `lists.rs::same`: hele tall opp til 2^53 sammenlignes eksakt. Test:
  `missing_commands::mode_of_a_list`.
- **E42**, commit `01bcd343`. `piecewise.rs::Split::tangent`/`piecewise_tangent`: Tangent for delt forskrift bruker
  biten punktet ligger i; ved en grense der bitene gir ulike linjer, `cas.tangentBreak`. `symbolic::if_pieces`: en
  funksjon skrevet med `Hvis` er delt forskrift i kommandoene (også i `engine.rs::Scope`). Galt svar fra main rettet:
  `f` alene beholder definisjonsmengden (`Løs(k = 4)` med `k(x) := x^2, x > 0` gir `x = 2`). Tester:
  `piecewise_commands::*` (tre nye). Docs: `docs/inntasting.md` K2 (forslag fra sporet). Valg: `Hvis(x > 0, x^2)` på en
  rad uten navn gir fortsatt `cas.ifUndecided`.
- **E35 (1), (6), (7)**, commit `40b054ec`. `rows/run.rs`: en avrundet rad i eksakt modus gir videre det eksakte svaret
  med 15 siffer (`PASSED_DIGITS`), ikke de ti som vises. `format::rounded_whole_in_powers`: heltall i en ≈-rad med mer
  enn 15 sifre står på standardform. `figure_answer::in_degrees` runder gradvisningen til ti siffer. Test:
  `beta_r2_cas::rounded_answers_are_used_with_their_digits` (feilet uten rettingen). Docs: `LIMITATIONS.md`.
  Forkastet: å gjøre hele desimaltall om i `decimalize` (motoren gir et heltall, så det traff ikke).
- **For sporet geo**: `3f481357` (`GraphPoints::stretch`, E34 (6)), `ff7a8602` (`Plan(likning)` bare første grad,
  E61 (9b); `0^x` krever x > 0, E34 (6)), `f2114439` (E34 (4): Skjæring uten punkter gir merknaden `row.noCrossing`;
  test `w17_silent_rows::figures_without_intersections_say_so_and_keep_their_points`).
- **E38 (27)**, commit `3e496240`. `format::swap_whole`: en LaTeX-indeks (`_{`) beholder sifrene. Test:
  `format::tests::indices_keep_their_digits`.
- **E37 (3)**, commit `5deec983`. `lexer/words.rs::whole_word`: `falsk` leses som `usann` der `usann` er kjent. Test:
  `lexer::words::tests::false_is_read_as_usann_where_usann_is_known`.
- **E85 (1)**, commit `316c7c15`. `constraint::lost_conditions`; `rows/run.rs::lost_domain` gir merknaden
  `cas.domainLost` for Forenkle/Utvid/Faktoriser/Delbrøk og rader uten kommando; en definisjon gir videre forskriften
  slik den er skrevet (`h(x) := x/x`, `h(0)` udefinert). Tester: `setika-cas::lost_conditions` (2),
  `setika-api::it domain_lost` (3). Ikke endret: `sqrt(-1)^2 = -1` (motorens komplekse valg, finnes på main).
- **E38 (7)**, commit `934f3835`. `text::typed_text`: eksemplene i feilmeldinger skriver `2x`; `Deriver(x^2;)` gir
  `parse.optionsEmpty`. Tester: `semicolon.rs`, `wrong_form.rs`.
- **Hvis med sannhetsverdi**, commit `e84d7959`. `convert::truth`: `sann`/`true`, `usann`/`false` (og `falsk`) velger
  grenen. Test: `convert::tests::truth_values_choose_the_branch`.
- **E61 (4)**, commit `7aa3aa28`. «Sentrum»/«Center» på Space-raden for Midpoint; med geos `3d4d360b` gir
  `Sentrum(k)` for en kule et punkt (gap_runner), 2D uendret. Test: `commands::tests::center_asks_space_first`.
- **E38 (16), (29)**, commit `84cec9ec`. `rows/run.rs`: numeriske løsninger rundes til `engine::DIGITS` (ikke 12); med
  egen avrunding rundes visningen fra 15 siffer når det er samme svar (`agrees`, `long_wholes_in_powers`), også
  `Numerisk(x)` uten siffer. `format::round_standard_form` også for gjeldende siffer. Tester:
  `decimals::shown_digits_are_rounded_once`, `decimals::ten_chosen_digits_hold_for_numeric_solutions`.
- **E38 (20)**, commit `4ede8a74`. `rows/compute.rs::solved_again`: `Bytt($n; …)` med `cas.formulaNotValid` på en
  Løs-rad løser likningen på nytt med verdiene satt rett inn, uten forenkling. `Trace.question`. Test:
  `beta_r3_cas::substitution_outside_the_formula_is_not_an_empty_set` (T4-C-1 endret).
- **KLøs-vilkår**, commit `82fc8ee7`. `solve/parametric.rs::complex_with_parameters`: vilkårene `… ≠ 0`. Test:
  `case_answers::complex_solutions_keep_their_nonzero_conditions`. Forkastet funn: «Løs-raden viser ikke vilkåret»
  (det står i `ResultLine.condition`; skriptet mitt skrev det ikke ut).
- Hashene til og med `82fc8ee7` er sendt til PL.

## Sluttsjekker (etter `git merge main`, 2026-12-17)

- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo check --workspace --all-targets`: ok.
- `cargo nextest run -p setika-expr -p setika-cas -p setika-api -p setika-geo`: 2207 av 2208 bestått; den ene er
  `space_shapes::a_one_argument_centre…`, som venter på geos begrensning (avtalt med PL).
- Doc-tester for de fire cratene: ok. Kontrakttesten: ok, ingen endring i `ui/src/generated/`. `pnpm -C ui build`: ok.
- e2e (`pnpm -C ui affected`): 25 filer i to kjøringer, 183 + 138 ok, 0 feil (logger under
  `<git-common-dir>/testkjor/15c1caf2a9d8e9b6/560222f1c71f/` og `083b0bbb4a3e/`); `smoke` 11 ok (`2a034654da95`).
- `cargo clean` kjørt.

## Rettingsrunden (C1–C5 fra PL, 2026-12-17)

Alle fem gjenskapt med gap_runner før retting, hver med test som feiler uten rettingen.
- **C1**, `4e8de515`: `solve/parametric.rs::identity_cases` tar med parameterkravene slik likningen er skrevet
  (`c ≠ 0`), og dropper grenen når tilordningen bryter dem. Test `case_answers::the_identity_case_keeps_the_parameter_requirements`.
- **C3**, `24c5b8df`: `constraint::lost_conditions` prøver nullpunktene til kravet (eksakt løst, ± 1/4), med
  rutenettet som reserve. Test `lost_conditions::requirements_are_found_where_the_denominator_is_zero`.
  Avslørte C4 (`periodic_asymptotes_inside_a_bounded_domain` rød mellom C3 og C4, grønn fra `42b0c4bb`).
- **C2**, `ffa3308a`: `calculus.rs`: `rational_at_infinity` gir `cas.limitParameter` når en ledende koeffisient kan
  bli null; `parameter_cases_at_infinity` drøfter nullpunktene med én parameter (`b x/(b x + 1)`: 1 når b ≠ 0, 0 når
  b = 0) for alle grader. Med flere parametre (C2-eksempelet) gis meldingen. Test
  `g10_limits::a_leading_coefficient_that_can_vanish_is_discussed`. LIMITATIONS.md oppdatert.
- **C4**, `42b0c4bb`: `engine::inserted` (motorens form); `run.rs` bruker den for `lost_domain` og definisjonen som
  lagres, gradformen bare til `read_back`. Test `domain_lost::a_definition_kept_as_written_keeps_its_angles` (begge modusene).
- **C5**, `96517894`: `compute.rs` lagrer `Trace::question` for Løs/KLøs med funksjonene satt inn (`engine::inserted`,
  uten forenkling). Test `beta_r3_cas::substitution_into_a_solved_function_finds_the_parameter`.
- Nytt funn, ikke rettet (utenfor runden): `Løs(x^2/x = a x; x)` gir `{}` uten tilfellet `x ∈ ℝ \ {0} når a = 1`.
- Sjekker etter `git merge main` (`1c37e408`): fmt, clippy, check, doc-tester, kontrakt, `pnpm -C ui build` ok.
  nextest (4 crates): 2222 av 2224; røde er Sentrum-testen (avtalt) og
  `setika-expr::messages::every_code_in_the_source_has_a_text_with_the_same_parameters`, som kommer fra main
  (`cell.rangeOutsideFunction` i `setika-sheet` sender `{range}`, teksten har ingen parameter; ikke mitt område).
  e2e 25 filer: 183 + 140 ok, 0 feil (`testkjor/cca4c1be7225eb83/560222f1c71f`, `083b0bbb4a3e`); smoke 11 ok.

## Regresjon P1 fra kontrollen (2026-12-17)

- `0f6fc4d2`: `setika-geo/src/symbolic/evaluator.rs` gjetter funksjonens variabel (`; t`) bare for én likning, ikke for
  et likningssett. `Løs({y = f(t), y = t + 2})` med `f(t) := t^2` gir igjen `(t = -1, y = 1) ∨ (t = 2, y = 4)`. KLøs og
  NLøs med likningssett er sjekket i samme test (NLøs var aldri rammet). Test
  `function_variable::an_equation_set_with_a_function_is_solved_for_every_unknown` (feiler uten rettingen: `{}`).
- Etter `git merge main` (`1bb9327e`, main `794cbff2`, inneholder `4075ff94`): fmt, clippy ok; nextest 4 crates 2224 av
  2225 (bare Sentrum, avtalt); doc-tester ok; `pnpm -C ui build` ok; e2e 25 filer 183 + 140 ok, 0 feil
  (`testkjor/0d9aae667a7872ec/560222f1c71f`, `083b0bbb4a3e`); smoke 11 ok.

## Pågår

Ingenting.

## Neste

Venter på PL (fletting).
