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
  og animasjon/sted (`motion.rs`, `locus.rs`, én linje hver, PL varslet) skriver `°`.
- E114, modusbytte: `Construction::sync_mode` (modes.rs, eierskap gitt av PL) kaller
  `command::follow_angle_unit`, som leser tall uten enhet i radene med navn på nytt. `°` står fast.
- `PointRow` (point_rows.rs) sammenligner raden og punktet i samme enhet
  (`Construction::point_parameter`, `read_point_parameter`), så en skrevet rad står som den er.
- E115: `PointRow` husker om navnet sto med `=` (fra teksten; `=` og `:=` tolkes likt) og skriver
  `R = (6, 6)` etter draing. Årsaken var `object_row_input`, som alltid skriver `:=`.
- 3D: `space/` har ingen `PunktPå` eller vinkelparameter [kode]. `Roter(A, P, 90)` følger allerede
  modus (uttrykk som regnes med `GeoEnv`) [kjørt gap_runner].
- Tester: `crates/setika-geo/tests/point_on_angle.rs` (9) og
  `crates/setika-api/tests/it/point_on_angle.rs` (4). Alle unntatt «linje uendret» og «`°`
  eksplisitt» (vakter) feiler på 3915056a (kjørt).
- Docs: ARCHITECTURE.md, punktet under «Én vinkelenhet per dokument».
- Commits: ac9e05d6, 51042911, (denne).

## Bevisst utelatt / åpent
- Et punkt dratt i radianmodus skrives uten enhet og følger et senere bytte til grader (tallet
  følger modus, som `sin`). Alternativet er å alltid skrive `°` på sirkler; ikke valgt, briefen sa
  «i gradmodus».
- En rad uten navn (`PunktPå(c, 30)`) leses ikke på nytt ved modusbytte (kan ikke knyttes til
  objektet i setika-geo).

## Neste
Sluttsjekk (fmt, clippy, nextest, doc, check, affected e2e), `git merge main`, rapport til PL.
