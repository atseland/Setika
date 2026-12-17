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

## Venter på `ytelse` (avtalt med PL 2026-12-17)

- E98 del 2, E105, E104 (se `rest.md` og briefen).
- E40 (9) UX (PLs valg): raden med generell løsning skal ikke ha et øye som ikke tegner noe, og merknaden skal
  si hva eleven kan gjøre (startverdi, `LøsODE(y' = 2y, (0, 1))`). Ingen glidere for `C_1`, `C_2` nå. Føres i
  `docs/inntasting.md`.
- `docs/ytelse.md:844` retter PL selv.

## E107 `Maks`/`Min` på funksjoner (PL 2026-12-17): årsaken ligger i `vektor`s filer

Kartlagt med gap_runner [kode]:
- `f(x) := x^2` uten definisjonsmengde: `Min(f)` = `min(x^2)`, `Maks(f)` = `max(x^2)` (uregnet; riktig er 0
  og «finnes ikke»). Samme for `Maks(x^3 - 3x)`, `Maks(x^2)`, `Min(sin(x))`.
- `f(x) := x^2, x >= 0`: `fn.boundedRequired` («trenger både nedre og øvre grense»), selv om `Min(f)` = 0.
- `Maks(f, -1, 3)` = `max(x^2, -1, 3)`: leses som tre ledd, ser ut som et svar.
- Uendret og riktig: `Maks({1,5,2})` = 5, `Maks(3, 7)` = 7, `Maks(x, 2)` = `max(x, 2)`, `Maks(f)` med
  avgrenset definisjonsmengde. `Snitt(f)` = `x^2` (snitt av ett ledd) og `Median(f)` = `list.numbersOnly`.

Årsak [kode]: `setika-geo/src/symbolic/evaluator.rs` `list()` (ca. linje 899) sender `Maks`/`Min` til
`piecewise::global_value` bare når *alle* bitene har en betingelse; ellers går kallet til `lists::apply`, som
lar `max(…)` stå med ukjente. `piecewise::global_value` (`symbolic/piecewise.rs` ca. linje 50) krever både
nedre og øvre grense. Begge filene og `setika-geo/src/lists.rs` eier `vektor`; ingenting i mine filer.

Foreslått retting (venter på filene):
1. `piecewise::global_value`: en ende som mangler (`x >= 0`, eller ingen betingelse = hele tallinja) gir
   kandidaten `cas::limit_side(f, x, ±∞)` (ikke oppnådd); midtpunktet tas fra en endelig ende eller 0;
   `cas::extrema(f, x, None)` på ubegrenset intervall. Poler: kandidatene er ensidige grenser ved de
   loddrette asymptotene (`Asymptote(f)`), ellers `fn.piecewiseUnsupported` som i dag. Ikke oppnådd
   gir `fn.notAttained` med ny tekst for uendelig («`Maks(f)` finnes ikke: funksjonen har ingen største
   verdi. Legg en definisjonsmengde på funksjonen …»).
2. `evaluator.rs` `list()`: `Maks`/`Min` med ett argument som er en funksjon av én variabel (med eller uten
   betingelse) eller et uttrykk med nøyaktig én ukjent, går til (1).
3. `lists.rs` `misuse`: `Maks(f, a, b)` (første ledd ikke-konstant, to tall etter) gir en melding som peker på
   definisjonsmengden (`f(x) := …, a <= x <= b`, så `Maks(f)`), i tråd med `cas.intervalRemoved`. PL skrev
   «et intervall `Maks(f, a, b)` gir en»; jeg foreslår feilkode, fordi intervallet i kommandoene er fjernet.
Tester: radtester i `setika-api/tests/it/extreme_points.rs` (feiler i dag).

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
