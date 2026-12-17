# Spor `cas4` (bølge 3)

Gren `t3/fix-cas-search-results`, worktree `t3-d7a2d8bf-…`. Brief fra PL: E62 (1), E101, E100, E61 (12), E102, E99, E97.

## Avtaler med PL
- 07:3x melding til PL: E101 (`setika-geo/src/geom.rs`/`conic/define.rs::tangent_count`), E62 (1)
  (`setika-geo/src/lists.rs::mode`) og E99 (`setika-geo/src/graph/intersect.rs`) ligger i filer `vektor` eier. Svar 07:4x: får `conic/define.rs` (bare `tangent_count`) og `setika-geo/src/lists.rs`. PLs valg for E62 (1): frekvensformen
  `Kommando(verdier, frekvenser)` for alle oppsummeringene i `lists.rs` som tar én tallliste; frekvenser er ikke-negative heltall og
  listene like lange, ellers feilkode med råd; «ingen typetall» når alle verdiene forekommer like ofte. `MODE` når setika-sheet er ledig.
  E99: `vektor` har rettet galt svar og tid i `intersect.rs` (88512c20); jeg dropper E99 uten et tilfelle som fortsatt feiler.

## Gjenskapt (gap_runner på c571b9e9, før retting)
- E101: `Tangent((1, 0), Sirkel((0, 0), 1))` og `A := (1, 0)`, `c := Sirkel((0, 0), 1)`, `Tangent(A, c)` gir
  `f: x = 1` og `g: x = 1`. Skrevet likning (`x^2 + y^2 = 1`) gir én. Kjeglesnitt gir én.
- E100: `Tangent(A, c)` med `A := (2, 0)` gir eksakt liste og `f: y = -0.5773502692x + 1.154700538` med «gir».
- E61 (12): `l: (1, 2) + t*[0, a]`, `Avstand((0, 0), l) + 1` og `2*Avstand(…)` gir `cas.notRelation`.
- E102: `Løs({y = sin(x), y = 0}; x, y)` gir fem tilfeldige løsninger (−232,48 … 25,13) med søkemerknad.
- E99: `Skjæring(f, h)` (hyperbel) bruker 4,3 s og gir et GALT svar `A ≈ (-7,67e7, -4,43e7)`, B speilet.
  `h: x^2/3 - y^2 = 1` gir `row.noPoints` (0,5 s). Årsak [kode]: `graph/intersect.rs` søker i Q(x, f(x)) ≈ −1, der
  avrundingsstøyen x²·eps passerer 1 langt ute, og `numeric_beside_exact` legger til støyrøttene.
- E62 (1): `Typetall({1, 2, 3})` gir `{1, 2, 3}`; ingen frekvensform; `Gjennomsnitt`/`Median` tar heller ingen frekvenser.

## Ferdig
- E101: `setika-geo/src/conic/define.rs::tangent_count` sjekker også `GeoValue::Circle` (samme grense som `geom::tangent`).
  Test: `crates/setika-geo/tests/conics.rs::a_point_on_a_circle_gives_one_tangent` (feilet med 2). Kjeglesnitt hadde det riktig
  fra før; grafer og skrevne likninger går CAS-veien og ga én. gap_runner: `Tangent(A, c)` og `Tangent((1, 0), Sirkel(…))` gir
  nå bare `f: x = 1`. Utelatt: dras punktet etterpå inn på sirkelen, står to like linjer (`geom.rs`, ikke min fil).
  `cargo nextest run -p setika-geo` 454 ok.

- E100: `setika-api/src/cas/names.rs`. Årsak [kode]: følgeobjektene på raden (`f`, `g` fra `Tangent(A, c)`) får linjene fra
  `object::dto`, som er flyttall, og `result::decimal` gir alltid «gir» for likninger. Nå: (1) en linje som ligger på en av
  likningene i radens eksakte svar (én likning, liste eller `a ∨ b`; `answer_equations`/`exact_line`), står eksakt først
  (`exact_first`, samme mønster som punktene); (2) en desimallikning som ikke er vist eksakt, står med ≈ (`object_lines`).
  Test: `missing_commands::named_tangents_from_the_figure_are_exact` (feilet før). `cargo nextest run -p setika-api` 1385 ok.
- E61 (12): `setika-cas/src/map_parts.rs`: `Når(verdi, vilkår)` inne i et regneuttrykk (regneoperasjoner og funksjoner,
  ikke kommandoer) løftes ut (`has_inner_when`, `without_when`), verdien regnes og vilkårene står på svaret, hvert én gang;
  sanne tallvilkår faller bort som før. `Avstand((0, 0), l) + 1` gir `2 når a ≠ 0`, også via `d + 1` og `$2 + 1`.
  Test: `crates/setika-cas/tests/conditional_values.rs` (feilet med `cas.notRelation`). `cargo nextest run -p setika-cas` 361 ok.
  `LIMITATIONS.md` oppdatert.
- E102: `setika-cas/src/solve/systems.rs`. Årsak [kode]: `substitution` ga `CannotSolve` for en periodisk rot
  (`root.param`), så søket tok over. Nå godtas den når den er siste ukjente (de andre er bestemt), parameteren får et
  ledig navn (`name_parameter`) og merkes `k` av `mark_periodic`; `fits` prøver navn som bare står i verdiene, med heltall.
  `Løs({y = sin(x), y = 0}; x, y)` gir `{x = k·π, y = 0} (k ∈ ℤ)` uten søkemerknad. Test:
  `periodic_k::a_system_with_a_periodic_unknown_gives_the_general_form` (feilet før). Oraklet i
  `tests/oracle/mod.rs::system` prøver nå slike løsninger med heltall (ellers «ingen reell verdi»). `LIMITATIONS.md` oppdatert.
- E61 (12) følge: Kalkulatoren regner nå `ans + 1` for et tall med vilkår (`Sum(a^k; k, 0, inf)`); løsninger av likninger
  avvises fortsatt med `calc.conditionalAnswer`. Test: `calculator::a_number_with_a_condition_is_calculated_with`.

- E97: Kalkulator viser merknaden om søk/ufullstendig faktorisering også under eksakte svar (`panels/calculator.rs` bruker `solve_note::caveat` med motorens forbehold; ≈ bare når svaret er regnet numerisk; merkene nullstilles før spørsmålet). Test: `setika-api` `calculator::an_exact_answer_with_a_caveat_has_the_note`. `CalculatorPanel.tsx` viste allerede `note`, så ingen UI-endring.

- E62 (1): frekvenstabell `Kommando(verdier, frekvenser)` for alle oppsummeringene av én liste med tall unntatt `Antall` (`setika-geo/src/lists.rs`: `takes_frequencies`, `frequency_table`, `repeated`, `summary_items`; `Typetall` tar 1–2 argumenter i `commands.rs`); ingen typetall når alle ulike verdier forekommer like ofte; ny feilkode `list.frequencies`. Tester: `setika-api` `missing_commands::{mode_of_a_list, summaries_of_a_frequency_table}`, `setika-geo` `lists_vectors::summaries_of_a_frequency_table`. Docs: `docs/inntasting.md`. Regnearkets `MODE` venter på at `setika-sheet` blir ledig (eies av `ytelse`).

- Sluttsjekker etter `git merge main` (bf735cbe): clippy workspace, `cargo check --workspace --all-targets`, nextest geo/expr/api/cas/num 2454 bestått, doc-tester, kontrakttest (ingen endring i `generated/`), `pnpm -C ui build`, e2e-filene fra `affected` (15 filer, 147 ok, logg `.git/testkjor/f5d0117240ecbd92/51add346d5ea/logg.txt`), smoke (11 ok, `.git/testkjor/f5d0117240ecbd92/2a034654da95/logg.txt`).

## Rettingsrunde (Astra på d6cf5366, PL 2026-12-17)
- C4/C5 (`map_parts.rs`): verdien med vilkår regnes én gang; `Når()` uten verdi gir `cas.unknownCommand` i stedet for stack overflow. Tester: `setika-cas` `conditional_values::{a_lifted_value_is_rewritten_once, a_condition_without_a_value_is_refused}`. Commit e4733f65.
- C6 (`cas/names.rs::exact_line`): retningen sjekkes relativt, og bare ett entydig treff gir «gir». Test: `missing_commands::named_tangents_from_the_figure_are_exact` (store koordinater). Commit e4733f65.
- C7 (`lists.rs::exactly_whole`): frekvenser skrevet med tall sjekkes eksakt. Test: `missing_commands::summaries_of_a_frequency_table`. Commit e4733f65.
- C1–C3 (`solve/systems.rs`, `solve/cases.rs`): en periodisk familie i et system godtas bare når hvert medlem er bevist. Vilkår på k, rotvilkår, udefinerte heltallsprøver i `fits` eller likninger som ikke er null for alle k, sender systemet den gamle veien (søk eller `cas.cannotSolve`). Parameteren unngår alle navn i det opprinnelige systemet (`reserved`). Test: `periodic_k::a_periodic_family_in_a_system_is_only_kept_when_every_member_holds`. Commit ae950637.
- C8 (`solve_note::empty_solution`): `cas.noMode` under `{}` fra `Typetall`, på raden, i Kalkulator og i objektvisningen. Test: `missing_commands::no_mode_is_explained`. Commit d54c90fb.
- Sjekker etter merge av main (04c15d91): clippy workspace, check, nextest 2457 + C8, doc-tester, kontrakt uendret, `pnpm -C ui build`, e2e 15 filer 147 ok (`.git/testkjor/e34e4948cbbf309b/51add346d5ea/logg.txt`), smoke 11 ok (`.git/testkjor/e34e4948cbbf309b/2a034654da95/logg.txt`).

## Pågår
- Ingenting. Venter på PL om `setika-sheet` for `MODE`.

## Forkastet
- E99 i `scan_points` (støysjekk: et nullpunkt der begge ender er avrundingsstøy godtas bare med klart fortegn lenger ute;
  bunnen i `close_pair` må være klart forbi null). Fjernet støyrøttene i modellen Q(x, x/√3) (−1e9..1e9: 0 røtter, 150 ms mot
  1000 røtter/390 ms), men brøt fire tester i `setika-cas` (`numeric_leftovers::close_roots_are_not_printed_as_the_pole`,
  `beta_r1::nearly_equal_sides_are_not_equal`, `adversarial::{hostile_sizes, equations}`): ekte røtter tett ved poler går tapt.
  Droppet etter PLs svar, fordi `vektor` rettet årsaken i `intersect.rs`.

## Neste handling
- `MODE` i regnearket når PL gir `setika-sheet`.
