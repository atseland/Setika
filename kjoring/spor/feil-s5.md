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

- **E144b** (f478cb91, D360 Q3): `reading.rs::unknown_function` gjelder nå alle CAS-kommandoer med «Funksjon» først
  (`Deriver`, `Integral`, `Grense`, `Taylor`, `Trappesum`): `Deriver(a)` gir «Ukjent navn», `Deriver(a; a)` = 1,
  `Deriver(x)`/`Deriver(t)` = 1. Hjelpen: `hjelp/kommandoer/deriver.md`. Test: `w17_silent_rows`.
- **E139** (50d550c1): `Kind::YIntercept` i `cas/points.rs` (`x = 0`); `SkjæringYAkse(f)` gir `A = (0, -4)`. Grensene
  står igjen med grunn i gjenstar. Registeret for `SkjæringYAkse` er oppdatert.
- **E141 og E138 (f)** (50d550c1): `reading.rs::unknown_object`: et udefinert navn på en plass der alle variantene
  av en konstruksjonskommando tar et objekt, gir «Ukjent navn» (`Linje(A, B)`, `SkjæringYAkse(ln)`). Radiusen i
  `Sirkel(M, r)` sjekkes ikke (kan bli glider); `Sirkel(A, B)` uten B står igjen i gjenstar.
- **E165** (c13f88ff): `compute.rs` `named_echo`: `P := Skjæring(f, g)` som motoren lot stå, går figurveien; det
  første punktet får navnet `P` (agentens forslag, som sirkel/linje fra før), og `P` under er punktet, eksakt fra
  `points::solutions` når det finnes. Hjelpen: `skjaering.md`. Test: `a_named_intersection_of_graphs_names_the_first_point`.

- **E120** (6aebc21f): `cas/rows/parse.rs::line_function`: `l(x) := Linje(A, B)`, `Parallell(g, P)` og
  `Vinkelrett(g, P)` skrives om til `l(x) := y(P) + s*(x - x(P))` før regningen, så raden er funksjonen og grafen
  følger punktene. Loddrett linje gir `row.verticalLine`, sammenfallende punkter `space.linePoints`. Test:
  `cas_function_rows::a_line_command_defines_the_function_whose_graph_it_is` og `…_that_is_no_function_says_why`.
  Hjelpen: `linje.md`, `parallell.md`, `vinkelrett.md`.
- **E151** (ec5afadf): `run.rs`: ErParallell/ErVinkelrett med vektorer skrevet rett inn avgjøres eksakt
  (`written_vectors_truth`), med punkter gir `geo.arguments`; Min/Maks med intervall gir `list.summaryInterval`;
  Sum/Produkt med tall etter semikolonet gir `list.seriesOptions`; `Tekst` uten punkt gir `geo.invalidDefinition`.
  Test: `w17_silent_rows::rows_without_answer_or_message_get_one`.
- **E144a**: produktvalg, ført i gjenstar (felles årsak `naming.rs::auto_name`).
- **E131** (b10d20e4): `Row::hidden_by_engine` (radmerket `!`, `CasRow.hidden_by_engine`, format 3.15). `sync_where`
  setter merket bare når motoren skjuler et synlig objekt (`hide_for_engine`); `sync_rewritten` viser objektet igjen
  bare med merket; øyet og «Lag glidere» fjerner det. Test:
  `cas_consistency::a_row_that_failed_and_was_repaired_keeps_the_students_hidden_object_hidden` (feiler uten), med
  det rapporterte tilfellet (`N` skjult i Egenskaper, `Nullpunkt(g)`, tilbake). Filer fra format 3.14 gir
  `file.formatTooOld`.
- **E166**: ikke rettet. Utløseren er funnet: en rad over som en stund definerer samme navn (`redefines` i
  `sync_where` trekker objektet tilbake, og en omskrevet rad som mister navnet, beholder det). Ført i gjenstar med grunn.
- **E118 rest** (554d23ee): `props.rs::update_objects` gir definisjonen eleven skrev til raden
  (`object_rows::write_definition`, beholder `=`). Andre Egenskaper-endringer (linje, funksjon, sirkel, punkt, tall,
  vektor) gir samme rad som før (sammenlignet). Test: `point_on_angle::an_angle_changed_in_properties_stands_as_written`.
- **E110 melding** (22439465): `geo.implicitPointNotFound` erstatter `geo.implicitNoPointAtX` (`command.rs`). Å skille
  «bevist at det ikke finnes» er ikke smalt (tom CAS-liste = feil); står i gjenstar.
- **E119 (2)** (277125cb): `constraint.rs::holes` tar `Positive`-krav når argumentet er positivt på begge sider.
  Test: `hole_tests::a_positive_argument_gives_a_hole_only_inside_the_domain`.
- **E146 rest** (ef86d7c7 + neste): `object.rs::dto_with` merker et tallobjekt som er en vinkel, med navn slått
  opp i konstruksjonen (`angle_name`). Test: `school::an_angle_object_has_the_degree_sign`.

- **Rettingsrunden fra PL** (Codex-review), én test per funn som feiler uten rettingen:
  - A1–A3 (925e8236): `degree_answer::dimension` gir vinkel for en sum bare når begge ledd er vinkler
    (`asin(1/2) + 1` gir `31`), et kall avgjøres av det ytterste kallet (`angles::angle_valued`, nå `pub`), og et
    skrevet gradtegn gjør svaret til en vinkel (`(sqrt(900))°` gir `30°`). Tester i `school.rs`, `numbers.rs`.
  - B1 (efc771ee): `written_vectors_truth` krever bevis for ulik 0 (eksakt tall, eller numerisk |v| > 1e-6);
    ellers `geo.predicateUndecided`. Test: `w17_silent_rows::rows_without_answer_or_message_get_one`.
  - B2 (97d0a7e0): `parse.rs::line_function` regner retningen fra linjepunktene (også for et linjeobjekt via
    definisjonen), så `Vinkelrett` på en loddrett linje er vannrett og følger punktene. Test:
    `cas_function_rows::a_line_perpendicular_to_a_vertical_line_is_horizontal`.
  - B3 (c2c353e8): like sirkler (`figure_notes::on_equal_objects`) og like linjer
    (`Construction::rests_on_coinciding`) med toleranse som ikke vokser med avstanden fra origo. Test:
    `w17_silent_rows::objects_far_from_the_origin_coincide_only_when_equal`.
  - Etter kontroll (101f5827): et loddrett linjeobjekt som ikke er laget av to punkter (`Vinkelrett(k, P)`,
    `Midtnormal`), får retningen `(0, 1)` fra verdien sin (før: `4 + -(1/Stigning(g))*(x - 2)`); B3 tar avrundingen
    fra begge linjene/sirklene og har en skrå linje i testen; hjelpen for `ErParallell`/`ErVinkelrett` beskriver
    vektorer skrevet rett inn, punkter (feilmelding) og `geo.predicateUndecided`.
  - B1 avviker fra briefen med vilje: «den gamle veien» gir et stille ekko uten svar eller melding (selve
    E151-feilen, prøvd med `rad_runner`), så uavgjort gir `geo.predicateUndecided`.
  - Mindre funn ført som E169 i gjenstar. E144a er avgjort i D362 (kom med main), ikke bygget her.
  - Kjørt: fmt, clippy, `nextest --workspace` 2974/2974, doc-tester, hjelpetesten (`hjelp.json` uendret),
    `pnpm -C ui build`, `e2e:files` cas-rows, cas, numbers, settings, geometry-dynamics, error-language, cas-tools,
    language 130/130; etter kontrollen cas-rows, cas, geometry-dynamics, hjelp, cas-tools 94/94 og
    `smoke` 11/11 (én hoppet over). `e2e:app` ikke kjørt på nytt (ingen endring i `src-tauri/` eller UI).

## Pågår

- Ingenting. Main (df09dc53, D362) er flettet inn; rettingsrunden er meldt ferdig til PL. E144a er avgjort i D362,
  men ikke bygget i S5 (ikke i rettingsbriefen).

## Forkastet

## Avtaler med PL

- PL 2026-12-21: ingen VoiceOver eller tale (eieren sover); før det under «ikke verifisert».
- PL 2026-12-21: S4 flettet som db98897e; S5 eier nå også `curve_points.rs`, `source.rs`, `row_sliders.rs` og E166.
