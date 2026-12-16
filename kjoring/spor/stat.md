# Sporet `stat`

Gren: `t3/fix-statistical-distribution-inputs`. Utgangspunkt `main` 283dca6b; `main` (87fd8664)
flettet inn etter siste retting.

## Ferdig

- **E24 tall som `kumulativ`: `d35772b8`.** `setika-num/src/commands.rs`: `kumulativ` er bare 0
  eller 1 i utregningen (backstop for alle flater), og `DistributionCommand::flag_error` gir
  `dist.flagInterval` (P(a ≤ X ≤ b) skrevet ut med elevens tall) eller `dist.flagNumber`.
  `probability/cas.rs` kaller den for CAS-rader og kalkulator, også nøstet og etter innsetting.
  Tester: `setika-num commands::tests::a_flag_other_than_zero_or_one_is_undefined`,
  `a_number_as_the_flag_explains_the_interval`,
  `setika-api probability::tests::a_number_as_the_cumulative_flag_is_an_error`.
  Utenfor egne filer: én linje i `cas/rows/compute.rs` (kodene beholder desimalforslaget).
- **E38 (19) flyttallsstøy: `a7a58f5e`.** Eksakt utregning med desimaltall lest eksakt i CAS og
  kalkulator (`exact_decimal`). Test `distributions_with_decimals_have_no_float_noise`. Grafikk
  og regneark bruker fortsatt flyttall (eksakt i f64-banen kostet 314 ms i debug).
- **E37 (1), E24 histogramtoleranse: `4b01a63f`.** `stats.rs` `narrowest`; toleransen er høyst en
  firedel av smaleste klasse. Test `tolerance_stays_below_the_class_width_for_large_numbers`.
- **E24 AntallHvis rundt 2^53: `81dc411d`.** `statistics.rs` `approx`. Test
  `counting_around_two_to_the_53_agrees_and_keeps_integers_apart`.
- **E24 `C1:C9999`, E37 (2) `c:c`/`C2:C`: `06fbcff2`.** `scan.rs`. Tester
  `a_written_range_to_the_last_row_moves_with_inserted_rows`,
  `lower_case_and_open_ended_columns_are_ranges`.
- **E44 (1), (2), (4): `e1715d28`.** Prosent i AntallHvis, `25,5%`, intervall med desimalkomma gir
  `cell.interval`. Tester `percent_in_criteria_and_comma_numbers`,
  `intervals_with_a_decimal_comma_are_errors`, `a_percent_with_a_decimal_comma_gets_the_warning`.
- **E44 (3): `2e0b68f4`.** Sletting av hel deloppgave fjerner skilleren; `sheet.markerCollision`
  fjernet. Test `e44_deleting_a_whole_subtask_removes_its_marker`.
- **E56 F1, F3, F4: `8d1bb5f9`.** `Exact::add_product`; ukjent funksjon bare for eget kall;
  arity-meldingen med navnet slik det er skrevet. Tester `sum_product_keeps_large_products_exact`,
  `an_unknown_function_explains_only_its_own_error`, `sum_product_arity_names_the_written_function`.
- **E38 (25): `7ffb475c`.** `probability/post.rs` lagrer grensene slik de er skrevet. Test
  `probability_posts::bounds_are_stored_as_written`.
- **E82: `ce118ba8`.** Gjenskapt med `B2 = 7` i grafikken. `lists.rs` `cell_symbol` gir
  `sheet.cellNameTaken` for linjediagram, liste fra merking og regresjonspunkter. Test
  `sheet_charts::a_line_chart_reads_the_cells_even_when_an_object_has_the_same_name`.
- **E37 (5): `e785e5ae`.** `panels/calculator.rs` bruker `computed_in_answer`. Test
  `the_calculator_computes_distributions_inside_a_sum`.
- **E81, E80 (del): `a2b8c264`.** `stats_to_graphics` tar `settings` og setter målestokken i samme
  angresteg (ute av `MAKES_OBJECTS`, kaller `with_rows` selv). `DataReply.shared`, og
  `RegressionPanel.tsx` lar målestokken stå når oppgaven har figurer. Tester
  `a_regression_copy_and_its_scale_are_one_undo_step`,
  `the_data_reply_says_whether_the_task_has_other_figures`. Generated skrevet på nytt.

- **E80 (egen modell), E81 e2e, L4-C-7: `e8e16f5c`, `c2f8dc52`.** `DataReply.shared` teller
  ikke datasettet og det som avhenger av det. E2e `sheet.test.mjs` «kvitteringens «Angre» etter
  regresjonens kopi …». `setika-num::inference::binomial_test` (eksakt, Clopper–Pearson) og
  `TestKind::Binomial` i hypotesepanelet. Tester `inference::tests::binomial`,
  `probability::tests::hypothesis_tests`.

## Rettingsrunden (R1–R9)

- **R1: `659df211`.** `refs.rs` `RefSpec.open`; `scan.rs` `Shift::range` lar en åpen ende stå,
  en skrevet sluttcelle krymper. Excel-eksporten skriver siste rad (`input_with_closed_ranges`,
  `xlsx.rs`; `C2:C` er ikke gyldig i Excel). Tester
  `an_open_end_stays_open_when_rows_are_deleted_or_inserted`,
  `open_ended_ranges_are_written_with_the_last_row`.
- **R2: `bd2e7976`.** `stats.rs`: heltallsgrenser under 2^53 sammenlignes eksakt. Test
  `tolerance_stays_below_the_class_width_for_large_numbers`.
- **R3: `c1dc7e84`.** `cell.rangeOutsideFunction` har med `range` (området som ble regnet);
  `formula.rs` forklarer bare `Foo(B1:B3)` når det var det området. Test
  `an_unknown_function_explains_only_its_own_error`.
- **R4: `c56c65ea`.** `hypothesis.rs` `p_value_text`: flere siffer når dokumentets avrunding ville
  motsagt konklusjonen. Test `the_p_value_never_contradicts_the_conclusion`.
- **R5: `55fd1b89`.** `regression.rs`: bare datasettet og regresjonsmodellene på det holdes
  utenfor. Test `the_data_reply_says_whether_the_task_has_other_figures` (sirkel med radius `f(1)`).
- **R6: `6ba15725`.** `flag_error` gir `dist.flagTruth` for 0 og 1, med kallet skrevet med
  `sann`/`usann`. PLs valg ført i `docs/inntasting.md`. Test
  `a_number_as_the_flag_explains_the_interval`.
- **R7: `2354a086`.** `Host.comma_csv` husker siste delte CSV; `sheet_comma_as_decimal` leser den
  på nytt som én kolonne med desimalkomma i ett angresteg (`sheet.csvGone` når den er borte).
  Meldingen vises som `hint`/`status`, ikke feil. Tester
  `the_split_notice_can_read_the_comma_as_a_decimal_separator`, e2e `sheet.test.mjs` «leser
  komma som desimaltegn fra meldingen om delte tall». Egen eksport: anførselstegn (fra før).
- **R8: `5c94f40a`.** `DistributionCommand::fraction_note` gir `dist.notWhole` som merknad på
  CAS-raden. Tester `a_point_probability_at_a_fraction_has_a_note`,
  `commands_in_algebra_and_cas`.
- **R9: `540b38ae`, rettet etter kontrollen.** `evaluate` regner binomisk og hypergeometrisk
  eksakt (`exact_f64`) når hvert argument er en brøk med nevner høyst 10^6 (`small_rational`,
  kjedebrøk) og arbeidet er innenfor `EXACT_WORK`, og gjør svaret om til flyttall til slutt.
  Ellers flyttall som på main. Ingen avrunding. Test `exact_probabilities_give_the_nearest_float`
  (`floor(1/Binomisk(2, 1/6, 2))` = 36, `floor(1/Binomisk(3, 0.5, 3, usann))` = 8, kall utenfor
  grensen er bitlike med flyttallsutregningen).

## Utenfor eierlista (PL avgjør før fletting)

`panels/calculator.rs`, `panels/stats.rs`, `panels/regression.rs`, `session/owned.rs`
(`MAKES_OBJECTS`), `hypothesis.rs`, `cas/rows/compute.rs`, `tests/contract/signatures.rs`,
`ui/src/generated/` (skrevet av contract-testen): `stats_to_graphics` fikk `settings`,
`DataReply` fikk `shared`, `TestKind` fikk `binomial`. Rettingsrunden: `storage/host.rs`
(`comma_csv`), `commands.rs` og `panels/sheet.rs` (`sheet_comma_as_decimal`), `xlsx.rs`,
`probability.rs`/`probability/cas.rs`, `cas/rows/run.rs` (merknaden), `docs/inntasting.md` (R6),
`ui/src/components/sheet/SheetPanel.tsx`, `ui/src/sheet/sheet.ts`, `ui/src/i18n/{nb,nn,en}.json`.

## Utelatt (med grunn, står i rapporten)

- E37 (3) `falsk`: krever parseren (`cas`).
- E80 rest: deloppgavene deler aksene (brukerens valg Q50 O1).
- E24 ledd: `Histogram(rådata, grenser)` (geo `paths.rs`).

## Behov i filer andre eier

- `geo`: `setika-geo/src/expression/check.rs` bør kalle `DistributionCommand::flag_error`.
- `cas`: `falsk` som synonym (E37 (3)).

## Avtaler med PL

- E37 (2): `c:c` og `C2:C` godtas uten at lagret formeltekst skrives om (PL).
- E44 (2): intervall med desimalkomma som blir tekst, gir varsel; brukerens valg om `[0,5, 1>` står (PL).

## Forkastede veier

- Eksakt fordeling i f64-banen (`evaluate`): 314 ms i debug for store n.
- R9: å runde sannsynligheten (også avstanden til 0 eller 1) til 12 siffer i `evaluate`. Astra
  fant at `floor(1/Binomisk(2, 1/6, 2))` da ga 35; verdien som går videre, skal aldri rundes (PL).
- Første intervallregel i E44 (2) gjorde `[1,2,3]` til feil.

## Neste handling

- Rettingsrunden ferdig. Venter på PL.
