# Spor grader (E114, E115)

Oppdrag fra PL 2026-12-17: E114 (vinkelparameteren i `PunktPå` i gradmodus) og E115 (`=` blir `:=`
ved draing). Retningen i E114 er stedfortrederens forslag 2026-12-17, ikke eierens valg.

## Ferdig
- E114, tolking: et tall uten enhet i vinkelplassen leses i gjeldende vinkelenhet, `30°` alltid som
  grader (`command::read_angle`, via `angles::radian_form`). Gjelder `PunktPå` på bærere med
  vinkelparameter (sirkel, ellipse, hyperbel, linjepar; `command::angle_parameter`, avgjort av
  verdien) og retningen i `PunktIAvstand` (samme årsak, funnet med gap_runner). Linjer,
  linjestykker, grafer, parabler, buer, mangekanter og steder uendret. Definisjonen lagrer radianer.
- E114, skriving: `command::encode` skriver vinkelen med `°` i gradmodus (kommandoform, lagret fil);
  draing (`construction/drag.rs` `round_parameter`) og verktøyet (`object_rows.rs`
  `round_parameter`) runder av i grader; skrevet kurve (`inline::dragged`, `inline::with_value`)
  og animasjon/sted (`motion.rs`, `locus.rs`, én linje hver; PL godkjente i ettertid) skriver `°`.
- E114, modusbytte: `Construction::sync_mode` (modes.rs, eierskap gitt av PL) kaller
  `command::follow_angle_unit` før enheten byttes. Den leser tall uten enhet i radene med navn på
  nytt, også med kurven eller punktet skrevet rett inn (`InlineDef` får argumentet uten enhet
  tilbake), men bare når raden står for punktet (den skrevne vinkelen lest i den gamle enheten er
  den punktet har). Et dratt `PunktIAvstand`, hvis rad ikke skrives om ved draing, står derfor.
  `°` står fast.
- `describe` kjenner igjen `LinjestykkeMedLengde` når retningen er skrevet `0°` (gradmodus).
- `PointRow` (point_rows.rs) sammenligner raden og punktet i samme enhet
  (`Construction::point_parameter`, `read_point_parameter`), så en skrevet rad står som den er.
- E115: `PointRow` husker om navnet sto med `=` (fra teksten; `=` og `:=` tolkes likt) og skriver
  `R = (6, 6)` etter draing. Årsaken var `object_row_input`, som alltid skriver `:=`.
- 3D: `space/` har ingen `PunktPå` eller vinkelparameter [kode]. `Roter(A, P, 90)` følger allerede
  modus (uttrykk som regnes med `GeoEnv`) [kjørt gap_runner].
- Tester: `crates/setika-geo/tests/point_on_angle.rs` (11) og
  `crates/setika-api/tests/it/point_on_angle.rs` (8). Hver feiler uten sin retting (kjørt mot
  3915056a, 74e3b70b, og med `locus.rs` og `with_sign` slått av), unntatt vaktene «linje uendret»
  og «`°` eksplisitt».
- E115 for glidere (PL 2026-12-17): `a_dragged_slider_keeps_its_sign_and_its_meaning` viser at
  `k = 2` dratt til 3 har samme tolkning, global glider og svar under som før og som en ny økt.
  Regelen står i `docs/en-flate.md` under R-c.
- E115 rettet ved årsaken (`follow_points` for alle frie punkter og glidere, ikke bare `R`): fasiten
  `tests/data/cas_rows_golden.json` er skrevet på nytt med `UPDATE_GOLDEN=1`; diffen er bare
  `:=` → `=` i rader eleven skrev med `=`, pluss tolkningsmerket en `=`-rad alltid har.
- Docs: ARCHITECTURE.md, punktet under «Én vinkelenhet per dokument»; en-flate.md, R-c.
- Sjekker på a19abf83 (main 281c8bf7 flettet inn): fmt, clippy `-D warnings` ren, nextest
  setika-geo + setika-api 1924/1924, doc-tester ok, `cargo check --workspace --all-targets` ok,
  `e2e:files` (cas-review, cas-row-sliders, cas-rows, cas-tools, cas, geometry-dynamics,
  pupil-ux) 98/98, `smoke` 11/11, `e2e:app` 45/45. gap_runner: `PunktPå(c, 30)` i gradmodus gir
  (1,732, 1).
- Filer utenfor første liste: `modes.rs` og `docs/en-flate.md` (gitt av PL), `motion.rs` og
  `locus.rs` (én linje hver), `tests/it/main.rs` (registrerer testfila),
  `tests/data/cas_rows_golden.json` (fasit); PL godkjente de fire siste i ettertid.

## Rettingsrunde etter Astra (c09d2aa2), PL 2026-12-17
Hvert funn har en test i `crates/setika-api/tests/it/point_on_angle.rs` som feiler på c09d2aa2
(kjørt: 4/4 feiler med src fra c09d2aa2, består på ba8e4849).
- R1 (holdt): `rewritten` la vinkelen fra `encode` i den skrevne definisjonen. Nå setter
  `command::written_angle` argumentet eleven skrev tilbake (`rewritten` og `nested`).
  Test: `a_written_degree_with_a_written_curve_stays_at_a_switch`.
- R2 (holdt): samme årsak i `nested`; med vinkelen uten enhet i den skrevne definisjonen leses den i
  den nye enheten når kurven bygges. Test: `a_bare_angle_in_a_nested_command_follows_a_switch`.
- R3 (holdt): `follow_angle_unit` tar bare den første raden med navnet der vinkelen gir punktet
  (også med `°`); senere rader med samme navn hoppes over. `TextRow` har ingen objekt-id, så eierskapet
  avgjøres slik. Test: `a_rejected_redefinition_does_not_steer_a_switch`.
- R4 (stedfortrederen via PL): parseren har ingen radianenhet, så `angle_literal` skriver alltid
  `°` og draing runder alltid av i grader på en vinkelbærer (kommandoform, fil, draing, verktøy,
  animasjon, sted, `PunktIAvstand`). `LinjestykkeMedLengde` tolkes med retningen `0°`, slik
  verktøyet skriver den (ellers fant rundturtesten at en ny redefinering endret objektet).
  Test: `a_point_dragged_in_radians_stays_at_a_switch`. Regelen står i en-flate.md (R-c) og
  ARCHITECTURE.md som stedfortrederens forslag.
- `cas/rows/start.rs` `same_call` (utenfor lista, 15 linjer, trengs av R4): et kall der siste
  argument er en vinkel med `°` har samme form for `Groups`, så draing ikke bygger starten på nytt
  (`draing::dragging_a_point_on_an_object_keeps_the_start` feilet uten).
- Fire tester endret forventning fra radiantall til `°` (graph_points, cas_tool_rows, point_rows,
  geo point_on_angle).

- Sjekker etter rettingsrunden, på 2660ddac (main flettet inn): fmt, clippy `-D warnings` ren,
  nextest setika-geo + setika-api 1928/1928, doc-tester ok, `cargo check --workspace
  --all-targets` ok, `e2e:files` (de 7 fra `affected`) 98/98, `smoke` 11/11, `e2e:app` 45/45.
  gap_runner: `PunktPå(c, 30)` i gradmodus gir (1,732050808, 1).

## Bevisst utelatt / åpent
- En rad uten navn (`PunktPå(c, 30)`) leses ikke på nytt ved modusbytte. Årsak: `follow_angle_unit`
  i setika-geo knytter rad og objekt bare med navnet (`TextRow` har ingen objekt-id). Raden og
  punktet er da uenige etter byttet (30° mot teksten 30 i radianmodus). Rettingen hører hjemme i
  api-laget, der eierskapet rad → objekt finnes (`cas/rows`, `follow_points`-mønsteret, som allerede
  finner objektet til en rad uten navn): ved bytte av vinkelenhet tolkes slike rader på nytt.
  PL fører den i gjenstar (PL 2026-12-17).
- `PunktIAvstand` som dras, skriver ikke raden om (`PointRow` dekker det ikke). Det fantes på main;
  raden og punktet er uenige etter draing, i begge vinkelenheter.

## Neste
Rettingsrunden er ferdig; venter på PL (kontroll og fletting).
