# Spor `rest2` (bølge 3)

Gren `t3/cas-command-interval-errors`. Tar over det som sto igjen etter `rest` (se `rest.md`). Punkter: E106,
E40 (9); etter at `ytelse` er flettet: E98 del 2, E105, E104.

## Ferdig

- **E106.** Årsak [kode]: `Ekstremalpunkt(f, 1, -20, 20)` (og `Nullpunkt`, `Extremum`) har fire argumenter;
  CAS-raden i registeret tar 1–3, så motoren ga `cas.usage`, og geometrien (byggeformen `[O, Index, Number,
  Number]`) lagret samme feil i et symbolsk objekt (`GeoError::Symbolic`). `figure_refusal`
  (`cas/rows/figure_notes.rs`) slipper ikke `Symbolic` gjennom, så `builds_figure` gjorde raden til ekko.
  Retting i `crates/setika-cas/src/command/run.rs` (`points`): nummer + intervall gir `cas.intervalRemoved`
  som de andre intervallformene; et nummer som ikke er et helt tall fra 1 (`0`, `-1`, `1.5`) gir ny kode
  `cas.pointNumber` (nb/nn/en). Gyldig nummer (`Ekstremalpunkt(f, 2)`) gir punktet som før. `Toppunkt`,
  `Bunnpunkt`, `Vendepunkt`, `Terrassepunkt` har ingen nummerform og gir `cas.usage` med riktig bruk (uendret).
  Test: `setika-api::it extreme_points::a_numbered_point_with_an_interval_or_a_bad_number_is_an_error_not_an_echo`
  (feilet før: svaret var inndata). `LIMITATIONS.md` (Funksjonsdrøfting) beskriver formen.
- **E40 (9).** Sjekket i appen med e2e: `g(x) := LøsODE(y' = 2y)` står som `g(x) = C_1*e^(2*x)` med merknaden
  «Fant ingen verdier for funksjonen …» (`noValues`), uten glider og uten graf; med startverdi tegnes den.
  Også med `C_1 := 2` før eller etter raden står den uten verdier. Setningen i `LIMITATIONS.md` (LøsODE) er
  skrevet slik. Test: `setika-api::it ode::a_general_solution_defined_as_a_function_is_not_drawn` (radtest;
  e2e-sjekken i `ode.test.mjs` ble kjørt én gang, 2/2, og fjernet for ikke å låse oppførselen i UI-laget).
  «`Toppunkt(f)` er en liste» stemmer og står.

- **Fremmed variabel (PLs krav 1, 2026-12-17).** Årsak [kode]: kommandoene tok variabelen eleven skrev uten
  å sjekke den mot funksjonen, så `Ekstremalpunkt(f, a)` regnet en konstant funksjon og ga `{}`. Ny hjelper
  `own_variable` i `crates/setika-cas/src/command/mod.rs`: står variabelen ikke i funksjonen, gir raden
  `cas.foreignVariable` (««a» er ikke variabelen i funksjonen, som er skrevet i «x». Skriv kommandoen uten
  variabel, eller med «x».»). Brukt i `points` (Nullpunkt, Ekstremalpunkt, Topp-, Bunn-, Terrasse-, Vendepunkt),
  `eval_graph`, `Asymptote` (også for uttrykk uten navn), og `Derivert`, `Integral`, `Grense`, `Taylor`,
  trappesummene (bare funksjoner med navn; `Derivert(x^2; a) = 0` og `Integral(5; x)` er riktige svar).
  Avvik fra PLs ordlyd: en annen bokstav som *står* i funksjonen er lov, fordi `Deriver(g(s); x)` med
  `g(s) := 5x^2 + …` er et bevisst valg (N2, test `solve_numeric::derivative_of_a_call_…`). Test:
  `extreme_points::a_variable_the_function_does_not_have_is_an_error_not_an_empty_answer` (feilet før: `{}`).
  `LIMITATIONS.md` beskriver regelen.

- **E107 (PL 2026-12-17, eierskap til `piecewise.rs`, `lists.rs` og Maks/Min-delen av `evaluator.rs`).**
  Årsak [kode]: `evaluator.rs` `list()` sendte `Maks`/`Min` til `piecewise::global_value` bare når alle bitene
  hadde betingelse, og `global_value` krevde både nedre og øvre grense; ellers ble `max(x^2)` stående uregnet.
  Retting: `global_value` tar en ubegrenset side (`unbounded()`): verdi i lukkede ender, ensidige grenser mot
  åpne ender og ±∞, `cas::extrema` på hele intervallet (familiene fra `LocalMaximum`/`LocalMinimum` for
  `sin(x)`), og grensene på begge sider av loddrette asymptoter inni. `list()` sender en funksjon (med eller
  uten betingelse) og et uttrykk med én ukjent dit. Nye koder (nb/nn/en): `fn.maxUnbounded`,
  `fn.minUnbounded`, `fn.extremeUnknown`, `list.summaryInterval` (`Maks(f, -1, 3)`, PLs godkjente avvik),
  `list.summaryFunction` (`Snitt(f)`, `Median(x^2)`); `fn.notAttained` har fått råd; `fn.boundedRequired` er
  fjernet (ubrukt). Lister og tall er uendret (`Maks(3, 7)` = 7, `Maks(x, 2)` = `max(x, 2)`). Kjent grense:
  `Min(sqrt(x))` uten skrevet definisjonsmengde gir `fn.extremeUnknown` (ingen naturlig definisjonsmengde i
  CAS); med `x >= 0` gir den 0. Test: `extreme_points::max_and_min_on_an_open_domain_give_the_value_or_say_why_not`
  (feilet før: `min(x^2)`). `LIMITATIONS.md` (Funksjonsdrøfting) beskriver det.
  `cas::WHEN` er gjort offentlig for familiene.

- **Etter ytelse-flettingen (main 0f11223f flettet inn).**
  - E106-armen: `GeoError::Symbolic(m) => Some(m)` i `figure_refusal` (`figure_notes.rs`), og `points` i
    `setika-cas/command/run.rs` gir `cas.intervalRemoved` også for `Ekstremalpunkt(f, x, -20, 20)`. Test:
    `extreme_points::a_numbered_point_…` med radene `(f, x, -20, 20)`, `(f, x, a, b)`, `Nullpunkt(f, 1, a, b)`
    (de to siste feiler uten armen).
  - E40 (9) UX: nytt DTO-felt `general_solution` (compute.rs, `has_integration_constant`); UI skjuler øyet
    og «ingen verdier»-hintet, merknaden `cas.ode.general` ber om startverdi. Test:
    `ode::a_general_solution_defined_as_a_function_is_not_drawn`. Ført i `docs/inntasting.md`, CASrad-README og
    `LIMITATIONS.md`.
  - E98 del 2: `parse_row_read` gir `Read { written }`; inndata vises som skrevet, og `parameter_line_answer`
    er koblet i compute.rs. Test: `space_shapes::a_line_on_parameter_form_with_an_unknown_is_shown_as_written`,
    og `a_parameter_line_with_an_unknown_is_used_below` er oppdatert. Ført i `docs/inntasting.md`.
  - E105: `slider_of_curve_point` (figure_notes.rs) gir `cas.sliderOfPoint` som peker på
    `Tangentvektor(r, A)`. Test: `curve_graphics::a_tangent_vector_at_another_rows_slider_points_to_the_point`.
  - Kjørt på ae66ecc4: nextest cas/expr/geo/api 2360 ok, clippy, doc-tester, check; e2e 14 filer 147/147
    (`.git/testkjor/271f46e50c4f8fd3/4082ccf32202/`), smoke 11/11.

## E104 overført til vektor (PL 2026-12-17)

Årsak [kode]: `cas/rows/sync.rs` ca. linje 207 (vektors) redigerer objektet på plass med `c.edit_input`, så
punktet beholder linjenavnet (`f = (2, 2)` i planet). I rommet blir `(1, 1, 1) + [1, 1, 1]` etter linjen ikke
noe objekt i det hele tatt. Rettingen hører i sync.rs: gi objektet et nytt automatisk navn når typen skifter på en rad
uten skrevet navn. PL har gitt punktet til vektor.

## Venter på `ytelse` (avtalt med PL 2026-12-17)

- E98 del 2, E105, E104 (se `rest.md` og briefen).
- E40 (9) UX (PLs valg): raden med generell løsning skal ikke ha et øye som ikke tegner noe, og merknaden skal
  si hva eleven kan gjøre (startverdi, `LøsODE(y' = 2y, (0, 1))`). Ingen glidere for `C_1`, `C_2` nå. Føres i
  `docs/inntasting.md`.
- `docs/ytelse.md:844` retter PL selv.

## Pågår: E106 er ikke lukket

- `Ekstremalpunkt(f, x, -20, 20)`, `Nullpunkt(f, x, -2, 2)` og `A := Ekstremalpunkt(f, x, -20, 20)` står
  fortsatt som ekko (gap_runner). Årsaken [kode]: `figure_refusal` i `cas/rows/figure_notes.rs` (`ytelse` eier)
  slipper ikke `GeoError::Symbolic` gjennom, så motorens `cas.usage` forsvinner og `builds_figure` lager ekko.
  Retting (bedt om hos PL): én arm i `figure_refusal`, foran `_ => None`:
  `GeoError::Symbolic(m) => Some(m),` (feiltypen er dokumentert som «en hel melding, ferdig til visning»).
  Målt lokalt: 1391/1391 i `setika-api` grønne. Et bredere `e => Some(e.message())` brøt 3 tester
  (tekstform, parameterlinje med ukjent), så det er ikke veien. Når fila er min: legg inn armen og radene over
  i `a_numbered_point_…`.

## Til PL (funn, ikke endret)

- `e2e:app`: `affected` ber om den (regel for `setika-cas/src`), men ingenting rører `src-tauri`, 3D eller
  WKWebView, og ingen tekster i `ui/e2e-app/` treffes. Anbefaling: ikke nødvendig for disse punktene; tas med
  når E98/E104/E105 er ferdige.

## Kjørt

- fmt, clippy, `cargo check --workspace --all-targets`, nextest `setika-cas setika-expr setika-api` 1885 ok,
  doc-tester. E2e `cas error-language language numbers ode` 46/46
  (`.git/testkjor/fc8da89f36eebc9d/5b2acc62273f/`), smoke 11/11 (`.git/testkjor/fc8da89f36eebc9d/2a034654da95/`).
  Ingen tekster i `ui/e2e-app/` berøres; `affected` ber om `e2e:app` (regel for `setika-cas/src`), ikke kjørt ennå.

- Etter fremmed variabel: nextest `setika-cas setika-expr setika-api setika-geo` 2341 ok, clippy, check,
  doc-tester; e2e `cas error-language language numbers ode` 45/45
  (`.git/testkjor/72995c327762be33/5b2acc62273f/`), smoke 11/11.

## Neste

- Vent på PL: når `ytelse` er flettet, flett inn `main` og ta punktene under «Venter på `ytelse`» og armen i
  `figure_refusal`.

## Sluttkjøring (etter fletting av main 5ab9816e)

Bare kjøringsfiler kom fra main; Rust-testene fra ae66ecc4 gjelder (2360 ok). e2e 14 filer 147/147
(`.git/testkjor/d39d57d40ec038d0/4082ccf32202/`), smoke 11/11 (`…/2a034654da95/`), `e2e:app` 45/45
(`…/cf16a6720475/`). `cargo clean` kjørt. Alt i briefen er ferdig; E104 er overført til vektor.

## Rettingsrunde etter Astra-review av 5d98945e (PL 2026-12-17)

Årsak [kode] til F1–F3: kandidatene i `piecewise::global_value` kom fra endene, ±∞, `extrema` og
`Asymptote`, så hull (endelig grense) og naturlige endepunkter inne på tallinja ble aldri kandidater, og
prøvepunktet 0 kunne ligge utenfor definisjonsmengden. Sammenligningen brukte f64.
Retting: ny `cas::domain_breaks` (setika-cas `lib.rs`) gir alle eksakte nullpunkter til nevnere, røtter og
logaritmer, eller `Err` når de ikke kan finnes eksakt og alle sammen. `piecewise::candidates` erstatter
`bounded`/`unbounded`: intervallene mellom endene og bruddpunktene; for hvert definerte intervall et
prøvepunkt og grensene mot begge ender, verdien i hvert definerte punkt, og topp- og bunnpunktene med x i
definisjonsmengden. `exact_order` sammenligner eksakt når f64 ikke skiller; er differansen ikke rasjonal,
`fn.extremeUnknown`. Test: flere rader i `extreme_points::max_and_min_on_an_open_domain_…` (feilet før:
`Min((x-1)^3/(x-1))` = 1).
Kjørt på f59f87b6 + main (a01db12a): nextest cas/expr/geo/api 2360 ok, clippy, doc-tester; e2e 14 filer 147/147
(`.git/testkjor/f2ad0e1207549481/4082ccf32202/`), smoke 11/11 (`…/2a034654da95/`), `e2e:app` 45/45
(`…/cf16a6720475/`). `cargo clean` kjørt.
