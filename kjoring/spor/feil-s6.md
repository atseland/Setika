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

## Pågår

## Forkastet
- E118: 12 gjeldende siffer i `angle_literal` (PL 2026-12-17): lagring og åpning ble ikke eksakt.

## Neste
E110 (1) med eksakte røtter fra `setika_cas::roots` for polynomer.
