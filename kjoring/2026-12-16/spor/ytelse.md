# Spor `ytelse` (bølge 3): E10

Gren: `t3/cas-performance-benchmarks`. Eier: `setika-api/src/cas/rows/` (utenom `figure_answer.rs`,
`curve_points.rs` og linja i `own_call` i `run.rs`, som er `vektor` sine), `cas/engine.rs`, `cas/mod.rs`,
`session/`, `setika-geo/src/sheet.rs`, `setika-geo/src/construction/` (utenom `drag.rs` og `state.rs`,
som er `vektor` sine), `examples/bench_*`, `bench_felles/`, `docs/ytelse.md`, og `crates/setika-sheet/`.

## Ferdig

Tallene og målene står i `docs/ytelse.md`, «Inkrementell gjenberegning (E10) 2026-12-17».
Målt med `cargo build --release -p setika-api --example bench_dokument` og
`target/release/examples/bench_dokument --cas` (`--steg <tekst> --gjenta n` for stikkprøver).

Commits (eldst først), med test som feiler uten rettingen:
- 5bf9d7c6: benken får `--steg`/`--gjenta`, flere steg i `--svar`; generatoren ga `n_g` en glider appen aldri gir.
- 5557e15c: `sync` hopper over rader der objektet alt er det raden sier. `a_rewrite_in_the_middle_redefines_only_the_rows_that_read_it`.
- fdd98be8: prøvene i `wanted_sliders` og `undefined_in` går med `try_out`. Test i 9c315ecb.
- 7f4f4740: `Sheet::set_parse_context` inkrementell. `setika-sheet a_new_name_gives_the_same_sheet_as_a_full_rebuild`.
- f18ff88c, 581803be: `followed`, `graphics_source_with`.
- 79e83197, 2447c27d: rettet gjetning slår ikke av `Above`. `a_corrected_guess_keeps_what_is_known_about_the_rows_above`.
- 4d63e3ce, 71a587af, 3399762d, ed559739, 81c8cb0d, 3e33f6e5, a9d1a4ff: `Last::realigned`, sletting/angre.
  `deleting_a_row_in_the_middle_redoes_only_its_readers`, `seeds_that_found_errors_still_match` (frø 1232).
- 7ab1eb03, 2a362f28: `Above` fører gjennomgangen videre. `a_second_row_reading_a_number_above_walks_no_rows`.
- 9c315ecb: tellertester for ytelse.md post 1, 4 og 5: `a_reference_looks_up_only_the_row_it_names`,
  `curve_points_and_row_sliders_read_no_rows_for_the_figure_names`, `trying_out_a_row_does_not_settle_the_sheet`
  (alle tre sjekket røde uten rettingen).
- 98951603: flytting til rommet uten full utregning (317 → 17 ms). `moving_a_row_to_space_does_not_redo_all_rows`.
- 6a226661: docs/ytelse.md E10-avsnitt; E40 (9) for ytelse.md.
- 08d4747b: `main` (8c66be44) flettet inn uten konflikt.
- e45b34dc: `Above::carry` tar steget fra gjennomgangen før den siste, så en rad uten objekt ikke bryter kjeden
  (`w + 1` 101–113 → 64–75 ms). `a_row_without_an_object_does_not_break_the_walk_for_the_next`.
  Testen for post 5 bare med `debug_assertions` (telleren i setika-geo finnes bare der).
- 97df202f: tabellen i docs/ytelse.md målt på nytt etter flettingen.
- main (2e72dd3f) flettet inn på nytt (bare logg og gjenstar).
- 24485f5c: sporfila med sluttresultatene, rapportert til PL.

Rettingsrunden etter Astra-review av 24485f5c:
- Y1, Y2 784d0723: et navn på flere tegn som kommer, går eller endres, gjør radene der det står inni et ord
  skitne (`Reuse::clean`). `a_name_that_comes_or_goes_splits_the_words_that_contain_it_again` (rød uten
  rettingen). `reads_before_paren` prøver bare lengdene navnene har (`above::Variables`).
  `a_long_word_is_tried_only_with_the_lengths_of_the_names` (136 s og rød uten).
- Y3 8e2f8f6d, 031ec762: `settings_new_and_open_give_the_answers_of_a_full_evaluation` (numerisk rad,
  desimalform, 5 desimaler, grader, radianer, språk, Ny, Åpne). Ingen kodefeil funnet; testen blir rød
  hvis `Reuse::new` overser avrunding eller språk.
- Y4 43bea6f6: Dice flytter rader til rommet (3 % av stegene, lager en `z = …`-rad hvis ingen kan flyttes).
  Frø 40–1040 grønne: Tally 14215 steg, 719 flyttinger (`/private/tmp/claude-501/ytelse/dice-y4.log`).
  e2e og e2e:app bygger motoren uten `--release` (`ui/e2e/harness.mjs` `buildServer`, `ui/e2e-app/bygg.sh`),
  så `same_as_full` er på der.
- 2c2c036c: main flettet inn. På den: clippy rent, `cargo check --workspace --all-targets` ok, nextest
  setika-api/geo/sheet 1936 ok (3 hoppet over), doc-tester ok; e2e 13 filer 183/183
  (`<git-common-dir>/testkjor/a130e18ea312e6f1/a7b1627e7339/logg.txt`, ingen `panicked` i loggen); smoke 11/11
  (`…/a130e18ea312e6f1/2a034654da95/logg.txt`); e2e:app 45/45 (`…/a130e18ea312e6f1/cf16a6720475/logg.txt`);
  svardiff 116/116 like.

E40 (9), prøvd med `gap_runner` [kjørt]: `z = 5` er feilrad i 2D med flyttetilbud, plan i 3D;
`q(x) := a x^2` gir `undefinedNames: [a]`; `k := 4` og `w := Sum(…)` vises ikke; `h(x) := k x^2`
vises. `Toppunkt(f)`-setningen står ikke i ytelse.md (heller ikke i historikken). Setningen om
`Ekstremalpunkt(f, 1, -20, 20)` og `cas.usage` er merket som eldre måling. Funn til PL:
`Ekstremalpunkt(f, 1, -20, 20)` med `f(x) := x^3 - 3x` står uregnet uten feilkode (CAS-laget, `cas3`).

Dice: frø 40–1040 grønne på siste kode (Tally 14154 steg / 3007 flyttet), 1040–2040 før carry-rettingene.
På siste kode (etter fletting av 2e72dd3f): nextest setika-api/geo/sheet 1930 ok (3 hoppet over),
doc-tester ok, clippy rent; e2e 14 filer 185 ok av 186, 0 feil
(`<git-common-dir>/testkjor/b4aee0ba76ef5407/b0021b9ce388/logg.txt`); smoke 11/11
(`…/b4aee0ba76ef5407/2a034654da95/logg.txt`). svardiff 116/116 like (skript i /tmp, motor fra
5bf9d7c6 mot grenen, på e45b34dc).

## Pågår

- Ingenting.

## Avtaler med PL

- `--release` bare for benken; `cargo clean` etterpå.
- `crates/setika-sheet/` er mitt til sporet er ferdig.
- `cas/names.rs` (cas3): `is_stale_point` ca. 12–20 % av en ny rad; ført som rest.
- `engine.rs` `Remembered` og linja etter `evaluate_tracked` i `run.rs` røres ikke (cas3).
- `drag.rs`, `state.rs` og `own_call`-linja i `run.rs` er `vektor` sine; `vektor` venter på source.rs til fletting.

## Forkastede veier

- `--gjenta` med angre mellom stegene: hukommelsen gjenbruker ikke etter angre, så det målte en annen vei.
- Sletting som ett sammenhengende stykke rader: `P_250` tar med rader lenger ned; byttet til parvis oppstilling.
- Videreføring av gjennomgangen når ingen gammel rad er regnet på nytt: en gammel rad regnes alltid
  (prøven); byttet til «ingen gamle objekter endret og samme svar».

## Neste handling

- Vente på PL etter rapporten om rettingsrunden.
