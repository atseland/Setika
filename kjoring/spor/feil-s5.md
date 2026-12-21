# Spor S5 «svar 2» (feilrunden bølge 2, 2026-12-21)

Gren `t3/setika-feil-svar2` (briefen sa `t3/feil-s5`; worktreen ble laget med dette navnet). Eier E120, E138, E139,
E141, E144, E146, E151, E160, E165 og (tillegg fra PL) E166. Filer: `setika-expr`, `setika-num`, `setika-cas`,
`setika-api/src/cas/` (med `curve_points.rs`, `source.rs`, `row_sliders.rs` etter S4), feilkodene, navnevalget i
`setika-geo` (`construction/edit.rs`, `naming.rs`).

## Ferdig

- **E146** (D360 Q2): `cas/degree_answer.rs` avgjør av det eleven skrev om svaret er en vinkel (regelen står i
  `docs/ARCHITECTURE.md`, «Én vinkelenhet per dokument»; agentens forslag). `run.rs` merker visningen med
  `setika_cas::degree_mark` (`Når(v, Grader())`), `result::approximation` gir desimallinjen med gradtegn,
  `Trace::angle` gjør `$n` og navn til vinkler. Kalkulatoren (`panels/calculator.rs`, fil uten eier) bruker samme
  regel og gir svaret videre som `30°` (`degree_answer::written`). `Løs(cos(x) = 0.3; x)` i gradmodus ga
  `(1130.973*k - 227.899)*0.318`; nå `x = -72.542° + k·360° ∨ …` (`degree_source` i `run.rs`).
  Test: `school::an_angle_in_degrees_has_the_degree_sign`, `cas::degree_answer::tests`. Rest i gjenstar: objekter
  fra algebrafeltet (S6).
- **E138 (e)**: `figure_answer.rs::in_degrees`: i Standard står `Vinkel(u, v)` og vinkler i rommet i grader, eksakt
  når vinkelen er en brøkdel av π, ellers desimaltall med `≈`. Test: `angle_rows_read_in_degrees_in_standard`.
  Hjelpen: `vektorer-planet.md`, registeret for `Vinkel`, `asin`/`acos`/`atan`/`atan2`.

- **E160** (607dc8a0): `figure_notes::crossing_note` gir `row.coincide` når skjæringen står på objekter som faller
  sammen (`rests_on_coinciding`, like sirkler og romobjekter, og likninger skrevet i raden der den ene er den andre
  ganget med et tall), ellers `row.noCrossing`; `Circle3` er med (kule mot plan). To kuler (`space.commandMismatch`)
  gir «Ugyldig definisjon: kommandoen passer ikke til argumentene.». Tester i `w17_silent_rows.rs`.

## Pågår

- Neste: E144b, E139, E165, E120, E144a, E151, E141, E166.

## Forkastet

## Avtaler med PL

- PL 2026-12-21: S4 flettet som db98897e; S5 eier nå også `curve_points.rs`, `source.rs`, `row_sliders.rs` og E166.
