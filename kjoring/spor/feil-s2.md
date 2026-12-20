# Spor S2 «geometri» (feilrunden 2026-12-21)

Gren `t3/feil-s2`, worktree `t3-ca6d93d3-…`. Eier E110, E112, E117, E118, E119, E120, E121, E131, E132, E138, E145, E160, E161, E163, E164.

## Ferdig
- **E117**: `PunktIAvstand` dratt skriver ny vinkel i raden, avrundet innenfor en halv piksel.
  `Construction::point_parameter`/`read_point_parameter` (geo `command.rs`) kjenner retningen,
  `PointRow` (`point_rows.rs`) leser argument 3, `rounds_parameter`/`round_parameter` (`drag.rs`) runder vinkelen.
  Test: `cargo nextest run -p setika-api a_dragged_point_at_distance` (begge vinkelenheter).

## Pågår

## Forkastet

## Neste
