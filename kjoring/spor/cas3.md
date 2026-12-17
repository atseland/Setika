# Spor `cas3` (bølge 3)

Gren `t3/cas-search-incompleteness`, worktree `t3-d41e37bb-…`. Brief fra PL: E20a, E20b, E61 (10), E63 (4), E93, E94,
E58 (6), E40 (9).

## Avtaler med PL
- PL godtok unntaket: bare feltet `caveat` i `Remembered` (`cas/engine.rs`) og valg av merknad i `cas/rows/run.rs`, i én
  egen commit, hash til PL straks.
- Melding til PL 2026-12-17: E20a/E20b trenger små endringer i `cas/engine.rs` (`Remembered` husker merket) og
  `cas/rows/run.rs` (merknaden på raden), begge `ytelse` sine. Gjøres på cas3-grenen med mindre PL sier noe annet.

## Gjenskapt (gap_runner, før retting)
- E20a: `Løs(sin(x) = x/10)` og `Nullpunkt(sin(x) - x/10)` gir sju røtter; `Nullpunkt` uten merknad, `Løs` med
  `solve.approximate` («kan finnes flere»), som også står under `Løs(x^5 - x + 1 = 0)` der lista er bevist komplett.
- E20b: `Faktoriser(x^3 y^3 + 1)` står urørt uten merknad (= (xy+1)(x²y²−xy+1)).
- E63 (4), E93, E94: som i `docs/gjenstar.md`.

## Funn
- Hvorfor `incomplete` ikke settes [kode]: `budget::mark_incomplete` settes bare i `numeric::all_roots_in` under
  `best_effort` (grafen), betyr «svinger tettere enn søket ser», og leses bare av `graph.rs::attempt`. Kommandoene gir
  feil i stedet, og et søk som «så alt» etter eget mål er ikke et bevis.

## Ferdig
- E20a/E20b: nytt merke `Caveat {searched, factor_unproven}` i `setika-cas/src/budget.rs` (følger med over den store
  stakken i `budget::run`, holdes utenfor grafen og interne prøver med `budget::unmarked`). Søket merker i
  `solve/candidates.rs`, `solve/nsolve.rs` (bare ikke-tomme lister), `analysis.rs`, `inequality/sign_chart.rs`.
  Faktoriseringen merker når `upoly::factor_checked` eller `factor::over_checked` ga opp uten bevis (bare
  `Faktoriser`/`CFaktoriser`, via `lib.rs::checked_factor`). Polynomrøtter og eksakte lister merkes ikke;
  `Løs(x^5-x+1=0)` holder seg umerket (`command/run.rs::same_count`). Merknad: `cas.searchedSolutions`,
  `cas.searchedPoints`, `cas.factorUnproven` (`setika-api/src/solve_note.rs::caveat`), tekst i
  `ui/src/i18n/errors/*.json`; `solve.approximate` sier ikke lenger «kan finnes flere». Ingen DTO-endring
  (`CasRowDto.note` finnes). Tester: `crates/setika-cas/tests/caveats.rs`, `crates/setika-api/tests/it/search_caveat.rs`.
  Kommandoer: `cargo nextest run -p setika-cas -p setika-api` (1726 grønne), clippy for workspace.

- E94: `command/run.rs::implicit_tangents_through` løser {F = 0, F_x(x0 − x) + F_y(y0 − y) = 0}; for kjeglesnitt
  legges 2F til så vilkåret blir polaren (lineært), og systemet løses eksakt (tomt svar bevist inne i sirkelen).
  Uklart system gir `cas.tangentOffCurve` (ny tekst: tangentene kan ikke finnes sikkert). Figurrad med udefinert
  objekt viser motorens feil (`figure_answer.rs::figure_outcome`), unntatt `FIGURE_ERRORS`. `numeric_system` merker
  nå `searched`. Test: `missing_commands::tangents_to_implicit_curves_through_a_point` (feiler uten rettingen).
  Utelatt: `Tangent((0, 0), Sirkel((0, 0), 1))` står fortsatt som ekko (motoren tar ikke `Sirkel(…)` som kurve).

- E93: figurraden som måler et tall (`figure_answer.rs::figure_outcome`) setter `result` til tallet (`d = 5`, eller
  desimaltallet med alle sifrene, så `≈` følger med), så `define` husker det. Test:
  `exact_measure::a_measure_built_in_the_row_can_be_used_below` (feiler uten rettingen med `cas.notPoint`).

- E61 (10): `rows/parse.rs` gjør `P + t*v` om til `Linje(P, v)`; motoren ga `cas.notPoint` fordi `simplify` ikke
  kjente kallet. `map_parts.rs::written_line`: en linje med ukjente tall står som `Linje(P, v)` (rommet) eller som
  likning (planet, via `space_exact::plane_line`), så `Avstand((0, 0, 0), l)` gir `abs(a)/sqrt(a^2 + 1)`. Linjer av
  bare tall går figurveien som før. `plane_line` med ukjent Δx gir `Δx·(y − y₀) = Δy·(x − x₀)` (ikke `y = a x/b`, som
  er galt for b = 0). Test: `space_shapes::a_parameter_line_with_an_unknown_is_used_below`. Valg: raden viser
  `l = Linje((1, 0, 0), [1, a, 0])`, ikke parameterformen (den finnes bare for objekter, `names.rs::with_parameter`).

- E63 (4): `series.rs::closed` regner endelige Σ kᵈ·rᵏ med `finite_arithmetic_geometric` (G₀ = (1 − r·T)/(1 − r),
  G_{d+1} = r·∂G/∂r + m·T·∂G/∂T med T = rᵐ som eget symbol), så `Sum(n/2^n; n, 1, N)` gir
  `-(N*(1/2)^N + 2*(1/2)^N - 2)`. Symbolsk r gir vilkåret `r ≠ 1`. Test:
  `n8_analysis::finite_arithmetic_geometric_sums_have_a_closed_form` (sammenligner med summen av leddene, N = 0..6).

- E40 (9): setningene i `crates/setika-cas/LIMITATIONS.md` prøvd med gap_runner og rettet. `LøsODE` uten konstanter
  tegnes bare som `f(x) := LøsODE(…)`; alene vises likningen uten figur, og en generell løsning er en likning med
  `C_1`, ikke en liste. `Toppunkt(f)` er en liste (stemmer). Også oppdatert for E20a/E20b (merknadene), E63 (4)
  (Σ polynom·rᵏ), E93 (`d + 1` virker) og E94 (her og i `docs/inntasting.md`). To motstridende punkter under «Mangler» (sum i definisjon, `GeometriskLedd` med negativ kvotient) fjernet etter prøving. `docs/ytelse.md` er ikke min fil.

## Rettingsrunde (Astra på e2194847)
- E58 (6): lukket av PL på målingen (ingen kode; wasm-tiden står som P19).
- R1 `e201ffb8`: `series.rs` bruker interne navn (`placeholder::RATIO`, `TOP_POWER`, `LOW_POWER`) i stedet for ρ, τ₁, τ₀.
  Test: `n8_analysis::finite_arithmetic_geometric_sums_have_a_closed_form` (grense ρ/τ, kvotient ρ).
- R2 `287a0a1b`: et mål fra figuren er alltid ≈ og går videre som tilnærming (`figure_answer.rs`). Test:
  `exact_measure::a_measure_built_in_the_row_can_be_used_below`.
- R3 `7ce1a916`: linje med ukjent retning får `når`-vilkåret (`space_exact::direction_condition`, `map_parts.rs`),
  og `space_exact::command` fører vilkårene videre til målet. Visning `l: x = 1 når a ≠ 0` (`condition.rs`). Test:
  `space_shapes::a_line_whose_direction_can_vanish_keeps_the_condition`.
- R4 `de8eb5d8`: `Gens::whole_powers` (potens over 200 ikke skrevet ut) gjør faktoriseringen ubevist. Test: `caveats.rs`.
- U1 `1f43dc34`: `points.rs` sier om søket ble brukt (`Solved::searched`, én-variabel-likning `f = g` eller `f' = 0`
  for grafer), `names.rs` setter `cas.searchedPoints`. Skrevet `Sirkel`/`Linje` leses som konstruksjon. Test:
  `search_caveat::intersections_found_by_the_search_say_there_may_be_more`. Golden-fila (`cas_rows_golden.json`,
  ytelse sin test) endret på én rad: `Skjæring(Sirkel((0, 0), 2), Linje((0, 0), (1, 0)))` gir nå eksakt D.
- U2 `817e42ce`: `command/run.rs::written_circle` gjør `Sirkel(senter, r)` og `Sirkel(senter, punkt)` til likning for
  `Tangent`. Test: `missing_commands::tangents_to_implicit_curves_through_a_point`.
- U3: årsaken var at `solve/forms.rs::logarithms` bare kjente `ln` og `lg`; `log(b, u)` med tall som grunntall falt til
  søket (som fant 4 som brøk og merket). Nå slås de sammen eksakt. Tester: `caveats.rs`
  (`complete_lists_are_not_marked`) og `table.rs`. Merknaden kommer ellers bare fra søket (`candidates::search`,
  `nsolve`, `analysis`, `sign_chart`), som ikke kan bevise en fullstendig liste; ulike grunntall
  (`log(2, x) + ln(x) = 1`) går fortsatt dit og beholder merknaden.

## Funnet, ikke rettet (fantes på main)
- Navngitte tangenter fra geometrien viser desimaltall med «gir» (`h: y = -0.577…x + 1.15…`).
- Et punkt på sirkelen gir to like tangenter (`k: x = 1`, `l: x = 1`).
- `Løs({y = sin(x), y = 0}; x, y)` lister et endelig utvalg av en uendelig familie (har søkemerknaden).

## Forkastet

## Neste handling
- Rettingsrunden ferdig og rapportert til PL. `main` flettet inn (be361dbb, bare docs). Grønt: fmt, clippy,
  `cargo check --workspace --all-targets`, `cargo nextest run -p setika-cas -p setika-api -p setika-expr -p setika-num`
  (1993), doc-tester, `pnpm -C ui e2e:files` (19 filer fra `affected`, 223 ok,
  `.git/testkjor/cb5b95b7ac0750ca/ba60fe2440c3/logg.txt`), `pnpm -C ui smoke` (11 ok,
  `.git/testkjor/cb5b95b7ac0750ca/2a034654da95/logg.txt`). Venter på kontroll og fletting hos PL.
