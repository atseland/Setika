# Spor `ytelse` (bølge 3): E10

Gren: `t3/cas-performance-benchmarks`. Eier: `setika-api/src/cas/rows/` (utenom `figure_answer.rs`),
`cas/engine.rs`, `cas/mod.rs`, `session/`, `setika-geo/src/sheet.rs`, `setika-geo/src/construction/`,
`examples/bench_*`, `bench_felles/`, `docs/ytelse.md`, og `crates/setika-sheet/` (gitt av PL).

## Ferdig

Målt med `cargo build --release -p setika-api --example bench_dokument` og
`target/release/examples/bench_dokument --cas` (`--steg <tekst> --gjenta n` for stikkprøver med `sample`).

| Steg (stor fil, 5000 objekter) | Før (last 13–16) | Nå (last ~7) |
|---|---|---|
| z = 5 | 118 | 75 |
| p(x) = x^2 | 160 | 64–80 |
| ny rad som leser radene over | 377 | 58–61 |
| ny rad med navn uten verdi | 390 | 81–86 |
| n_500 skrevet om midt i | 12 600–18 500 | 144–165 |
| P_500 skrevet om midt i | 11 400–13 900 | 162–186 |

- 5bf9d7c6: benken får `--steg`/`--gjenta`, flere steg i `--svar`; generatoren ga `n_g` en glider appen aldri gir.
- 5557e15c: `sync` hopper over rader der objektet alt er det raden sier (`Construction::defined_as`).
  Test: `session::tests::cas_incremental::a_rewrite_in_the_middle_redefines_only_the_rows_that_read_it`.
- fdd98be8: prøvene i `wanted_sliders` og `undefined_in` går med `try_out` (ingen `settle`).
- 7f4f4740: `Sheet::set_parse_context` tolker bare formler som kan lese navn (`Formula::reads_names`).
  Test: `setika-sheet sheet::tests::a_new_name_gives_the_same_sheet_as_a_full_rebuild`.
- (commit etter 7f4f4740): `Groups::candidates` tolker teksten bare for kall med indeks; `defined_names` husker per tekst.
- `make_sliders` henter det radene over gir før gliderne lages (`graphics_source_with`).
- f18ff88c: `followed`: en rad som leser objekter radene over viser, slipper hele gjennomgangen.

## Pågår

- Sletting og flytting av rader, `s := Sum(…)`, test for like svar, docs/ytelse.md, E40 (9).

## Avtaler med PL

- `--release` bare for benken; `cargo clean` etterpå.
- `crates/setika-sheet/` er mitt til sporet er ferdig. PL ba om `set_parse_context_for`; jeg gjorde
  `set_parse_context` selv inkrementell (samme mål, ingen ny API for kallerne). Test mot full `rebuild` finnes.
- `cas/names.rs` (cas3): `is_stale_point` er ca. 12–20 % av en ny rad; føres som rest med tall.
- `engine.rs` `Remembered` og linja etter `evaluate_tracked` i `run.rs` røres ikke (cas3).

## Forkastede veier

- `--gjenta` med angre mellom stegene: hukommelsen gjenbruker ikke etter angre, så det målte en annen vei.
- Gjennomgangens sluttilstand i `Above`: revisjonen endres ved hver ny rad, så den ville sjelden blitt brukt.
  `followed` løser det vanlige tilfellet (raden leser viste objekter) uten lager.

## Neste handling

- Måle sletting/flytting (`--svar`-stegene) og `s := Sum(…)`-kjeden.
