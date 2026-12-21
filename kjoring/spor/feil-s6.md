# Spor S6 «geometri 2» (feilrunden 2026-12-21, bølge 2)

Gren `t3/feil-s6`. Eier E110, E112, E118, E119, E131.
Filer: `crates/setika-geo` (unntatt `construction/edit.rs`, `naming.rs`), `props.rs`, `object.rs`, `flow.rs`, `a11y.rs`
i `setika-api`, og `setika-doc`. S5 eier `setika-expr`, `setika-num`, `setika-cas`, `crates/setika-api/src/cas/` og
feilkodene; S4 eier `cas/rows/curve_points.rs`, `source.rs`, `row_sliders.rs`.

## Ferdig
- **E118**: `Construction::shown_definition_expr` (geo `command.rs`) gir definisjonen med vinkelen i `PunktPå` og
  `PunktIAvstand` slik raden som står for punktet skrev den (samme regel som `follow_angle_unit`, via `named_call`),
  når den gir nøyaktig vinkelen. Brukes av `object.rs` (Egenskaper og protokollen, som tar `dto.text`) og `props.rs` (lagring med vist eller lagret tekst endrer ingenting). `session/object_dtos.rs` bygger
  vinkelpunktene på nytt når radene endres. Fil og rader bruker fortsatt `definition_expr` (E114).
  Test: `cargo nextest run -p setika-api -E 'test(the_written_angle_is_shown)'`.
  Ytelse (debug, 30 vinkelpunkter, 100 rader, drag + `objects()`): 8,2–10,4 ms mot 8,4–9,0 ms uten; uten tekstfilteret
  før tolkingen var det 42 ms.
  `render/labels.rs` og opplesningen (`a11y.rs`) har ikke feilen: begge beskriver punkter med koordinater. Rest i gjenstar: ny vinkel skrevet i Egenskaper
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

- **E112** (Midtpunkt-delen): `exact_object` (geo `graph/intersect.rs`) gir et `Midtpunkt` av punkter med eksakte
  koordinater formen `((x₁ + x₂)/2, (y₁ + y₂)/2)` når den gir verdien; `exact_argument` går gjennom kladden
  (`inline::materialize`) og samme regel, så også `Ellipse(F, Midtpunkt(…), 2)` virker. Har en forelder ingen
  eksakt form, brukes midtpunktet som tallet (`literal_point`) som før. Test:
  `cargo nextest run -p setika-geo --test graph_search -E 'test(a_conic_from_its_foci)'` (feiler uten rettingen).
  Asymptoten (67 579,73 mot 67 579,76) står i gjenstar: flyttallsbetingelse uten smal retting.

## Sjekker (etter fletting av `main`, 87f10822)
- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo check --workspace
  --all-targets`, `cargo nextest run -p setika-geo -p setika-api -p setika-doc` (2147 bestått), `cargo test --doc`
  for de tre, `cargo test -p setika-api --test hjelp` (og `UPDATE_HJELP=1`, ingen endring): grønne.
- `pnpm -C ui build`; `e2e:files` med filene fra `pnpm -C ui affected` (158/158); `smoke` (11 ok, 0 feil);
  `e2e:app` (53/53).
- Skjermbilder (webappen, lyst tema) i `kjoring/skjermbilder/feil-s6/`: Egenskaper for `PunktPå` og
  `PunktIAvstand`, protokollen (steg for steg; kolonnen kutter definisjonen, så beviset der er API-testen og
  tilgjengelighetstreet, som leser «A er lik PunktPå av c og 0.5»), og åpne ringer for E119.
- Etter rettingen i `exact_object` og at `a11y.rs` ble tatt tilbake: `cargo nextest run -p setika-geo -p setika-api`
  (2091 bestått), clippy for de to.

## Pågår

## Rettingsrunden (Codex, 2026-12-21)
- **F1** (`graph/curves.rs`, `ends`): hullet tas bare som grense i enden når det er selve endepunktet (relativ
  toleranse 1e-12, uten gulv på 1e-9). `x/x + 1/(10000000000x - 1), x > 0.0000000001` tegnet åpen ring i
  (1e-10, 0); nå ingen ring, som på main. Test: `an_end_without_a_value_is_an_open_ring_at_the_limit` (også `1/3` og
  `sqrt(2)` regnet hver sin vei).
- **F2** (`graph/intersect.rs`, `exact_object`): midtpunkter utvides høyst `MIDPOINT_DEPTH` = 8 ledd; lenger kjeder
  regnes i flyttall som før. En kjede på 30 ledd (hvert punkt midt mellom de to foregående) hang i over 4 minutter;
  nå 25 ms. Test: `a_long_chain_of_midpoints_stays_quick`. Kjeder på 8–10 ledd: under 0,06 s.

## Ikke gjort
- **E131**: rettingen krever `cas/rows/sync.rs` og `row.rs` (S5) og `storage/document.rs`; ingen committet gren rører
  dem (sjekket 2026-12-21; arbeid som ikke er committet, er ikke sett). Plan til PL: radens merke får et nytt tegn for «motoren skjulte objektet», satt i `withdraw`
  og `set_visible(false)` i `sync.rs`; ved retting vises objektet bare når motoren skjulte det. Feltet lagres i
  `CasRow` i `setika-doc` og i merkekodingen, med ny `FormatVersion::CURRENT`. Gjelder også E40 (7) med glidere.

## Forkastet
- E118: 12 gjeldende siffer i `angle_literal` (PL 2026-12-17): lagring og åpning ble ikke eksakt.
- E118 i `a11y.rs`: opplesningen leser aldri definisjonen til et punkt, så endringen hadde ingen virkning og ble tatt
  tilbake.
- E110: ta alle kandidatene (eksakt og numerisk) og velge minste |y|: et numerisk berøringspunkt (6 siffer) kunne
  slå det eksakte. Det eksakte vinner nå når lista er hel.

## Neste
Rapport til PL. E131, resten av E118, meldingen i E110 og E119 (2) er gitt til S5 (PL).
