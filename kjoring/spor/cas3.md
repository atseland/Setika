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

## Pågår
- E58 (6): målt (release 368 rader: ingen brukte opp et budsjett; debug: 3 brukte opp det eksakte 4 s, søket svarte
  likt). Venter på valg fra PL: lukke på målingen eller senke grensen for det eksakte forsøket. wasm ikke målt.

## Forkastet

## Neste handling
- `main` (1a96da56) flettet inn. Grønt etter flettingen: fmt, clippy, `cargo nextest run -p setika-cas -p setika-api
  -p setika-expr -p setika-num` (1991), doc-tester, `pnpm -C ui e2e:files` (18 filer fra `affected`, 186 ok,
  `.git/testkjor/e5cbc746c85775cf/2a2235a19d77/logg.txt`), `pnpm -C ui smoke` (11 ok,
  `.git/testkjor/e5cbc746c85775cf/2a034654da95/logg.txt`). Sluttrapport sendt til PL. E58 (6) etter svar fra PL.
