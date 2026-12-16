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

## Utenfor eierlista (PL avgjør før fletting)

`panels/calculator.rs`, `panels/stats.rs`, `panels/regression.rs`, `session/owned.rs`
(`MAKES_OBJECTS`), `hypothesis.rs`, `cas/rows/compute.rs`, `tests/contract/signatures.rs`,
`ui/src/generated/` (skrevet av contract-testen): `stats_to_graphics` fikk `settings`,
`DataReply` fikk `shared`, `TestKind` fikk `binomial`.

## Utelatt (med grunn, står i rapporten)

- E37 (3) `falsk`: krever parseren (`cas`).
- E38 (15): agentens vurdering, bevisst design (en stille feillesing er verre).
- E80 rest: deloppgavene deler aksene (brukerens valg Q50 O1).
- E24 ledd: `Histogram(rådata, grenser)` (geo `paths.rs`), ikke-heltall k (agentens vurdering:
  P(X = 2.5) = 0 er riktig).

## Behov i filer andre eier

- `geo`: `setika-geo/src/expression/check.rs` bør kalle `DistributionCommand::flag_error`.
- `cas`: `falsk` som synonym (E37 (3)).

## Avtaler med PL

- E37 (2): `c:c` og `C2:C` godtas uten at lagret formeltekst skrives om (PL).
- E44 (2): intervall med desimalkomma som blir tekst, gir varsel; brukerens valg om `[0,5, 1>` står (PL).

## Forkastede veier

- Eksakt fordeling i f64-banen (`evaluate`): 314 ms i debug for store n.
- Første intervallregel i E44 (2) gjorde `[1,2,3]` til feil.

## Neste handling

- Ferdig. Venter på PL.
