# Spor S6 «geometri 2» (feilrunden 2026-12-21, bølge 2)

Gren `t3/feil-s6`. Eier E110, E112, E118, E119, E131.
Filer: `crates/setika-geo` (unntatt `construction/edit.rs`, `naming.rs`), `props.rs`, `object.rs`, `flow.rs`, `a11y.rs`
i `setika-api`, og `setika-doc`. S5 eier `setika-expr`, `setika-num`, `setika-cas`, `crates/setika-api/src/cas/` og
feilkodene; S4 eier `cas/rows/curve_points.rs`, `source.rs`, `row_sliders.rs`.

## Ferdig
- **E118**: `Construction::shown_definition_expr` (geo `command.rs`) gir definisjonen med vinkelen i `PunktPå` og
  `PunktIAvstand` slik raden som står for punktet skrev den (samme regel som `follow_angle_unit`, via `named_call`),
  når den gir nøyaktig vinkelen. Brukes av `object.rs` (Egenskaper og protokollen, som tar `dto.text`), `a11y.rs`
  (`definition`) og `props.rs` (lagring med vist eller lagret tekst endrer ingenting). `session/object_dtos.rs` bygger
  vinkelpunktene på nytt når radene endres. Fil og rader bruker fortsatt `definition_expr` (E114).
  Test: `cargo nextest run -p setika-api -E 'test(the_written_angle_is_shown)'`.
  Ytelse (debug, 30 vinkelpunkter, 100 rader, drag + `objects()`): 8,2–10,4 ms mot 8,4–9,0 ms uten; uten tekstfilteret
  før tolkingen var det 42 ms.
  `render/labels.rs` har ikke feilen (punkter vises med koordinater). Rest i gjenstar: ny vinkel skrevet i Egenskaper
  skriver raden om med langt gradtall (`object_rows.rs`, S5).

- **E110 (1) og (2)** for polynomkurver: `point_at_x` (geo `graph/implicit.rs`) tar det nærmeste eksakte nullpunktet
  av `F(x₀, y)` når `F` er et polynom i `y` (`polynomial_in_y`) og `search::points` gir en hel liste uten numerisk
  søk (`exact_nearest`); `x₀` settes inn som tallet eleven skrev (`construction::literal`). En tom liste er ikke et
  bevis (`search::ask` gjør CAS-feil om til tomt svar), så da avgjør fortegnssøket. Tester:
  `cargo nextest run -p setika-geo --test implicit_points` (`a_touch_point_before_the_first_probe_is_found`,
  `a_thin_piece_between_the_probes_is_found`, Codex-tilfellene i `a_small_minimum_is_not_a_touch_point`). Begge de
  nye feiler uten den eksakte veien. Ytelse: kjøres bare når punktet skrives inn (ankeret lagres), ikke ved draing.
  Rest i gjenstar: kurver som ikke er polynom i `y`, (3) animasjon, meldingen.
- **E119 (1)**: `ends` (geo `graph/curves.rs`) tar grensen der en ende ikke har verdi men et hull (`x/x` i 0), og
  tegner åpen ring; sjekken for sammenhengende overgang bruker samme grense for den andre biten
  (`x/x, x < 0; 1, x >= 0` gir ingen ring). Test: `cargo nextest run -p setika-geo --test piecewise_graph`
  (`an_end_without_a_value_is_an_open_ring_at_the_limit`). (2) står i gjenstar: `setika-cas/src/constraint.rs` (S5).

## Pågår

## Forkastet
- E118: 12 gjeldende siffer i `angle_literal` (PL 2026-12-17): lagring og åpning ble ikke eksakt.

## Forkastet (E110)
- Ta alle kandidatene (eksakt og numerisk) og velge minste |y|: et numerisk berøringspunkt (6 siffer) kunne slå det
  eksakte. Det eksakte vinner nå når lista er hel.

## Neste
E112, så E131 (krever `cas/rows/sync.rs` og `row.rs`, som er S5 sine).
