# Spor `ytelse` (bølge 3): E10

Gren: `t3/cas-performance-benchmarks`. Eier: `setika-api/src/cas/rows/` (utenom `figure_answer.rs`),
`cas/engine.rs`, `cas/mod.rs`, `session/`, `setika-geo/src/sheet.rs`, `setika-geo/src/construction/`,
`examples/bench_*`, `bench_felles/`, `docs/ytelse.md`, og `crates/setika-sheet/` (gitt av PL).

## Ferdig

Målt med `cargo build --release -p setika-api --example bench_dokument` og
`target/release/examples/bench_dokument --cas` (`--steg <tekst> --gjenta n` for stikkprøver med `sample`).

| Steg (stor fil, 5000 objekter) | Før (last 13–16) | Nå (last 5–6, 2026-12-17) |
|---|---|---|
| z = 5 | 118 | 68 |
| p(x) = x^2 | 160 | 58 |
| ny rad som leser radene over | 377 | 57 |
| ny rad med navn uten verdi | 390 | 72 |
| n_500 skrevet om midt i | 12 600–18 500 | 141 |
| P_500 skrevet om midt i | 11 400–13 900 | 168 |
| h(x) := k x^2 (k uten objekt) | 118–121 | 133 (gap, se pågår) |
| w + 1 under w := Sum(…) | 140 | 91 |
| slette P_250 + cas_rows | 424–441 | 160–178 |
| angre slettingen | 362 | 146–152 |

Svar-diff (`/private/tmp/claude-501/ytelse/bin/svardiff.sh`: motoren fra 5bf9d7c6 mot HEAD, `--svar`):
116/116 like filer på 177b1854 (stor fil og tre kjeder, med rettet gjetning, sletting og angring).

- 5bf9d7c6: benken får `--steg`/`--gjenta`, flere steg i `--svar`; generatoren ga `n_g` en glider appen aldri gir.
- 5557e15c: `sync` hopper over rader der objektet alt er det raden sier (`Construction::defined_as`).
  Test: `session::tests::cas_incremental::a_rewrite_in_the_middle_redefines_only_the_rows_that_read_it`.
- fdd98be8: prøvene i `wanted_sliders` og `undefined_in` går med `try_out` (ingen `settle`).
- 7f4f4740: `Sheet::set_parse_context` tolker bare formler som kan lese navn (`Formula::reads_names`).
  Test: `setika-sheet sheet::tests::a_new_name_gives_the_same_sheet_as_a_full_rebuild`.
- (commit etter 7f4f4740): `Groups::candidates` tolker teksten bare for kall med indeks; `defined_names` husker per tekst.
- `make_sliders` henter det radene over gir før gliderne lages (`graphics_source_with`).
- f18ff88c: `followed`: en rad som leser objekter radene over viser, slipper hele gjennomgangen.
- 79e83197, 2447c27d: en rettet gjetning (`w := Sum(…)`) slår ikke lenger av `Above`; `locals_for`
  tar teksten og faller tilbake bare når den eller radene fra den rettede skriver et navn foran `(`.
  Tester: `session::tests::cas_incremental::a_corrected_guess_keeps_what_is_known_about_the_rows_above`,
  `cas::rows::above::tests::a_name_before_a_parenthesis_is_found_in_every_spelling`.
- 4d63e3ce, 71a587af, 3399762d: `Last::realigned` stiller opp radene etter sletting og innsetting;
  objektene kjennes igjen på id; et endret navn eller holde-merke i en omregnet rad gjør navnet
  skittent i stedet for å forkaste gjennomgangen. Test:
  `session::tests::cas_incremental::deleting_a_row_in_the_middle_redoes_only_its_readers`;
  Dice (`cas_differential`) med 1000 frø grønn.

## Pågår

- `h(x) := k x^2` (133 ms): to fulle gjennomganger i `graphics_source` (fra `set_shown_with` og
  `names::name_rows`) på ulike revisjoner. Gap eller videreført gjennomgang, avgjøres.
- Tellertester for de tidligere rettingene, docs/ytelse.md, E40 (9), flytting til rommet (måles).

## Avtaler med PL

- `--release` bare for benken; `cargo clean` etterpå.
- `crates/setika-sheet/` er mitt til sporet er ferdig. PL ba om `set_parse_context_for`; jeg gjorde
  `set_parse_context` selv inkrementell (samme mål, ingen ny API for kallerne). Test mot full `rebuild` finnes.
- `cas/names.rs` (cas3): `is_stale_point` er ca. 12–20 % av en ny rad; føres som rest med tall.
- `engine.rs` `Remembered` og linja etter `evaluate_tracked` i `run.rs` røres ikke (cas3).

## Forkastede veier

- `--gjenta` med angre mellom stegene: hukommelsen gjenbruker ikke etter angre, så det målte en annen vei.
- (Tidligere forkastet, nå åpen igjen etter råd fra advisor:) gjennomgangens sluttilstand i `Above`.
- Sletting: ett sammenhengende stykke rader holdt ikke, `P_250` tar med rader lenger ned; byttet til parvis oppstilling.

## Neste handling

- Avgjøre `h(x) := k x^2`, så tellertester, docs og E40 (9).
