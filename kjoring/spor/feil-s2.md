# Spor S2 «geometri» (feilrunden 2026-12-21)

Gren `t3/feil-s2`. Eier E110, E112, E117, E118, E119, E120, E121, E131, E132, E138, E145, E160, E161, E163, E164.
Filer: `crates/setika-geo`, `cas/names.rs`, `cas/points.rs`, `cas/rows/figure_answer.rs`, `cas/rows/point_rows.rs`,
geometriveien i CAS, egenskaper og protokoll (E118). S1 eier resten av `cas/rows/` (svarform) og feilkodene.

## Ferdig
- **E117** (b3428c42 + oppfølging): `PunktIAvstand` dratt skriver ny vinkel i raden, avrundet innenfor en halv piksel,
  også i rad uten navn. `Construction::point_parameter`/`read_point_parameter` (geo `command.rs`), `PointRow`
  (`point_rows.rs`) leser argument 3, `rounds_parameter`/`round_parameter` (`drag.rs`) runder vinkelen.
  Test: `cargo nextest run -p setika-api a_dragged_point_at_distance` (begge vinkelenheter). Ytelse (dev-bygg, 500 drag):
  47 µs per drag mot 40 µs for et fritt punkt. Hjelpen: `hjelp/kommandoer/punktiavstand.md` (kommandofilene leses av
  `ui/scripts/hjelp.mjs`, ikke av `hjelp.json`).

- **E145, E121**: linjer i CAS-svar uten eksakt form står med svarrundingen og ≈ (`object::rounded_line_value`,
  `names.rs` `object_lines`/`object_line`); `Parallell`/`Vinkelrett` med hele tall og brøker er eksakte
  (`setika_cas::plane_line_beside`, `beside_exact` i `rows/measure.rs`, fil utenfor lista, geometriveien).
  Tok også `→` på avrundede linjer i E138 (d) (`Halveringslinje`, `Styrelinje`, første tangent i `Tangent(P, k)`).
  Punkter og kjeglesnitt beholder ti siffer (kjeglesnitt bevisst, ARCHITECTURE «Avrunding av svar»).
  Tester: `cargo nextest run -p setika-api -p setika-cas -E 'test(/line_rounding|plane_exact|beside_tests/)'`.

- **E160, E161**: `Skjæring` som mister punktene sine når en graf endres, får merknaden (`row.noCrossing` eller
  `row.noPoints`) i stedet for ekko (`compute.rs`, grenen `emptied`, som prøver kallet med `figure_refusal`). Parallelle
  plan og en linje parallell med et plan gir `row.noCrossing` (`figure_notes.rs` `no_crossing` tar med Point3/Line3).
  Objekter som faller sammen, gir ikke den meldingen (`Construction::rests_on_coinciding` i geo). En skjult rad har ingen
  objekter og får feilen, som en ny rad; den forblir skjult. `compute.rs` og `figure_notes.rs` er S1-filer (geometriveien).
  Rest i gjenstar E160: like objekter og kule mot plan står uten melding (trenger ny kode `row.coincide`).
  Test: `cargo nextest run -p setika-api -E 'test(/w17_silent_rows/)'`.

- **E163**: rad som ber om alle punktene (`Skjæring(f, g)`, `Nullpunkt(f)` uten nummer eller intervall) viser også
  dem som fantes fra før, sortert etter x (`Construction::graph_point_siblings` i geo, `all_graph_points` i `names.rs`;
  ekko-grenen i `name_row` tåler at hovedobjektet ikke står først).
- **E164**: rad som viser punkter en annen rad eier (E157, eller `Nullpunkt(f)` to ganger der motoren svarer), får
  `noGraph` og dermed ikke øye (`compute.rs`; `existing_points` i `figure_notes.rs` sjekker nå bare grafkommandoer, så
  gjennomgangen av radene over bare skjer for dem). Fasiten `cas_rows_golden.json` fikk `noGraph` på to slike rader.
  Tester: `cargo nextest run -p setika-api -E 'test(/w17_silent_rows/)'`.

- **E132**: motoren leser et linjestykke som lengden og lot `PunktPå(c, 1)` stå som `PunktPå(4, 1)`; raden går nå
  figurveien og svarer med punktet (`filled_in` i `compute.rs`: samme kall, et linjestykke byttet med et tall, raden
  lager et punkt). Smalt med vilje: `g(x) := 0` i `Skjæring(f, g)` er også et navn byttet med et tall, men har sin vei.
  Test: `cargo nextest run -p setika-api -E 'test(a_point_on_a_side)'`.

- **E138 (g)**: `A := PunktPå(f, 1)` svarte `A = PunktPå(x^2, 1)` og `g := Tangent(A, f)` ekkoet. `filled_in` i
  `compute.rs` tar nå også en funksjon byttet med uttrykket sitt (ikke grafpunkter), og raden gir punktet som verdi
  til radene under. Det eksakte punktet fra `plane_exact_value` (`Midtpunkt` av skrevne punkter) gis også videre
  (`figure_answer.rs`), så `Tangent(M, f)` virker. Desimalpunkter fra `Midtpunkt` gis ikke videre (motoren regner
  eksakt med kallet, `exact_measure`). Test: `the_rows_of_the_tangent_tool_answer_and_follow_the_point`.
  Funn for S1: `Tangent(0.1, f)` gir `y = x*0.2 - 0.01` (svarformen, fantes fra før).

- **E110 (1)**: `nearest_zero` i `graph/implicit.rs` prøver et berøringspunkt mellom de to første probene når
  sidene ikke fant noe (minimum ved t = 0 hadde ingen probe foran seg). Første forsøk (probe foran t = 0 på begge
  sider) endret søket for bratte kurver (`a_point_on_a_steep_implicit_curve_lies_on_it`) og ble forkastet.
  (2) og (3) står i gjenstar. Test: `touch_tests` i geo. Funn: `PunktPå(k, 0.5)` på en implisitt kurve uten navn
  svarer uten navn foran punktet (ikke sjekket mot main).

- **E138 (c)**: rad som eier et objekt uten verdi der figuren godtar kallet (`Hjørne(poly, 5)`, `Kjeglesnitt` med
  fire punkter på en linje), får merknaden `cas.undefined` («Ikke definert.», finnes fra før) i stedet for et stille
  ekko. Generell gren (`emptied`) og kjeglesnitt-/figurgrenen i `compute.rs`; skjæringer holdes utenfor
  (`intersection_call`, de har `no_crossing`). Hjelpen: `hjelp/kommandoer/hjorne.md`, `kjeglesnitt.md`.
  Test: `a_figure_without_a_value_says_it_is_undefined`.

## Kartlegging 2026-12-21 (rad_runner)
- E145: `Tangent((4,3), k)` på ellipse: desimallinjene `0.2228133559x + 2.108746577`. Kilde: `unrounded` i
  `object::decimal_value` (bevisst for Egenskaper); rettes i `object_lines` (`names.rs`).
- E121: `Parallell(l, (1,1))` med `l: y = 2/3 x + 1` gir `0.6666666667x + 0.3333333333` (figurrad, `plane_form` i
  `rows/measure.rs` kjenner ikke Parallell/Vinkelrett). `Parallell(m,(0,0))` med `m: y = -0.5x + 2` er desimal fordi m er det.
- E132: `D = PunktPå(c, 1)` etter `Mangekant(A, B, C)` gir `D = PunktPå(4, 1)`.
- E160: `Skjæring(p, q)` for parallelle plan: ekko, ingen svar, ingen melding.
- E120: `l(x) := Linje(A, B)` gir `cas.notPoint`.
- E110 (1): `PunktPå(k, 1)` på `x^4 + (y - 0.01)^2 = 1` gir «Fant ikke».
- E138: (a) `Asymptote(h)` gir nå feil «Forventet en funksjon eller et uttrykk», `Eksentrisitet(k)` ekko, `e = Eksentrisitet(k)`
  feil «ikke en likning». (b) `SettVerdi(a, 3)` med `a = 1`: «forventer navnet på et objekt». (c) Kjeglesnitt gjennom fem
  punkter med fire på linje: ekko. (f) `Sirkel(A, B)` uten B: `cas.notPoint`; `Linje(P, Q)` ekko. (g) `g := Tangent(A, f)`
  etter `A := PunktPå(f, 1)`: ekko, og `A = PunktPå(x^2, 1)`. (c, e) må kjøres på nytt med gyldig inndata (`poly :=`).
- E161, E163, E164, E131: krever API-tester (rad regnes på nytt på plass med `cas_eval(n, …)`).

## Pågår

## Forkastet
- E138 (a): `Eksentrisitet` som mål i `measures_a_number` og `cas.expectedFunction` i `FIGURE_ERRORS` ga fortsatt ekko
  (radobjektene lages i synkroniseringen, ikke i radveien). Tilbakestilt, står i gjenstar.
- E110 (1) første forsøk: probe foran t = 0 endret søket for bratte kurver.
- E132 første forsøk: alle rader med ett punkt eller én linje som motoren lot stå, gikk figurveien; 11 tester endret
  seg (navn, avrunding, verktøyrader). Smalnet til linjestykke eller funksjon byttet med verdien sin.

## Står med grunn (gjenstar)
- E118 (fire steder: `object.rs`, `flow.rs`, `a11y.rs`, `props.rs`), E120 (trenger CAS-kommandoer i
  `setika-expr/src/commands.rs`, S1), E131 (nytt felt i raden i fila), E112, E119, E110 (2)(3), E138 (a)(b)(d-rest)(e)(f),
  E160-resten (trenger feilkoden `row.coincide`).

## Sjekker på siste kode (etter fletting av main 08c26a09)
- fmt, clippy `--workspace --all-targets`, `cargo check --workspace --all-targets`, nextest for setika-api, -geo og -cas
  (2456 bestått), doc-tester, hjelpetesten (ingen diff i `hjelp.json`) og `pnpm -C ui build`: grønne.
- `e2e:files` med de 20 filene fra `pnpm -C ui affected`: 231/233 (logg `testkjor/4b2c2fb31dd8ef6a/5b4d3eac59c9`). De to feilene i `space.test.mjs` (tangentpil) feiler
  likt med motorkoden fra `main` (17/19, logg `testkjor/d895dc9b25320b86/9465cf14f448`), ført som P25.
- `smoke` 11/11 etter flettingen. `e2e:app` bestått på 703e6040 (før flettingen: 52/53, `en-kopi.test.mjs` med
  `spawnSync ps ENOBUFS`, ført i P25).
- `e2e:ytelse --runder 3 --scenario drag --scenario stor --scenario cas`: dra punkt, steg 18,9 ms synlig, 2,5 ms motor; stor fil
  104 ms, 40 ms motor; CAS ny rad 30,4 ms (på linje med `docs/ytelse.md`).
- E132 i rommet: `PunktPå` gir `space.planeOnly`, så `point_expr` uten 3D gjør ingen forskjell.

## Rettingsrunden (PL 2026-12-21)
- F1 (fffea8f0): `touch` i `graph/implicit.rs` godtok et minimum av `|g|` som ikke er null når søkesteget var langt
  (`x^4 + y^10 = 1`, `PunktPå(k, 2)` ga (1, 0)). Nullen måles nå mot `g(t ± h)` rett ved siden av. Test
  `touch_tests::a_minimum_that_is_not_zero_is_no_touch` (fem kurver). rad_runner: x = 2 gir `geo.implicitNoPointAtX`;
  E110-tilfellet, `(y - 300)^20` og `x^4 + (y - 0.01)^2 = 10000` finner fortsatt berøringspunktet.
- F2 (fffea8f0): `name_row` satte `defines` til `named[0]` (A) når eldre punkter sto først. Nå hovedobjektet. Test i
  `all_intersections_are_shown_also_those_that_existed`.
- E165 ført i gjenstar: `P := Skjæring(f, g)` gir ekko, fantes på main.
- Sjekker etter fletting av main 3faa3271: fmt, clippy, nextest (2457), doc, hjelp, build grønne; e2e-filene 231/233
  (tangentpilen, S4), `smoke` 11/11, `e2e:app` bestått.

## Neste
- Ingenting. Venter på PL.
