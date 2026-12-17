# Spor smaa (bølge 4)

Worktree fra `main` c0498f34. Eier: `cas/rows/{object_rows,curve_points,surface,sync,point_rows}.rs`, `setika-geo/`, `setika-cas/`, feilkodene, egne tester. Én linje i `session.rs` (`move_point`) etter avtale med PL.

## Ferdig
- **E111** (draing av `PunktPå`-punkt skriver ny parameter i raden):
  - `setika-geo/src/construction/drag.rs`: `Construction::drag_point_within(id, x, y, tolerance)` runder parameteren (`PunktPå(c, t)`) og ankeret (`PunktPå(k, x, y)`) av til færrest desimaler som holder punktet innenfor `tolerance`. `drag_point` er samme med toleranse 0.
  - `cas/rows/point_rows.rs`: `PointRow` dekker `PointOnObject` og `PointOnImplicit` når raden skriver tall som parametre (en glider `PunktPå(c, a)` eller en rad uten parameter står urørt).
  - `session.rs` `move_point`: `drag_point_within(…, units_per_px / 2.0)` (egen commit, PL sa ja).
  - Tester: `point_rows::tests::a_dragged_point_on_an_object_writes_its_parameter` (sirkel, linje, graf, implisitt kurve, ny kjøring av raden flytter ikke punktet, angre), feilet uten rettingen; `setika-geo/tests/graph_points.rs` `a_point_dragged_within_a_tolerance_gets_a_short_parameter`.
  - `cargo nextest run -p setika-api -p setika-geo`: 1894 bestått.

## Pågår
- E113: gjenskaping med gap_runner.

## Avtaler med PL
- Én linje i `session.rs` `move_point`, egen commit; etter fletting av main kjøres hele `setika-api` (med `cas_differential`).
- `docs/gjenstar.md` eies av PL: E111 meldes, ikke fjernet av sporet.

## Forkastet
- Avrunde bare i radteksten og la konstruksjonen beholde den eksakte parameteren: raden og objektet ville vært uenige, og neste `sync` ville flyttet punktet.

## Neste
- E113, så E108.
