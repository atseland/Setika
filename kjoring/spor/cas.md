# Spor `cas` (bølge 1)

Gren `t3/fix-cas-command-edge-cases`, worktree `t3-7c53abed-…`. Brief fra PL: E65 (1)–(3), E43, E35 (1), (2), (5), (6), (7), E85 (1), E42, E38 (7), (16), (20), (27), (29).

## Avtaler med PL

- PL svarte ja: `cas` eier `crates/setika-geo/src/symbolic/` og `crates/setika-geo/src/lists.rs` i bølge 1, og tar også
  E62 (6). Sporet `geo` får ikke de filene.
- Sporet `geo` har fått små tillegg i `setika-cas` etter forespørsel (se Ferdig); hashene er sendt dem og PL.

## Gjenskapt (gap_runner, 2026-12-16)

E65 (1), (2), (3); E43; E35 (2), (5), (7); E85 (1) (`sqrt(x)^2` i eksakt rad og `Forenkle`); E42 (`Hvis`-form); E38 (7), (20), (27).
Ikke gjenskapt ennå: E35 (1) (rad viser 2704813830 med ≈, sjekkes mot eksakt verdi), E35 (6) (eksakt rad), E38 (16), (29)
(trenger annen avrunding enn gap_runner).

## Ferdig

- **E35 (2)**, commit `16792c9c`. `solve/parametric.rs::identity_cases`: grenen `x ∈ ℝ når a = 0 og b = 0` legges til når
  likningen blir 0 = 0 og en rot fortsatt gjelder der; formelomforminger (`y = a x + b`, `E = m v^2/2`) er uendret
  (brukerens valg om drøfting). `Bytt` inn i grenen gir `{x ∈ ℝ}` (`command/run.rs::substitute`). Tester:
  `setika-cas::case_answers` `the_case_where_every_value_solves_the_equation_is_kept`,
  `substituting_into_the_identity_case_gives_all_values`. Docs: `docs/inntasting.md` (forslag fra sporet).
- **E43 del 1**, commit `d71acabc`. `command/mod.rs::summary_requirements`: `Løs` leser kravene i leddene til
  listeoppsummeringer i den skrevne formen (`Sum(x/x, x) = 1` gir `{}`; også `Produkt`, `Snitt`). Test:
  `setika-cas::solve_wrong_answers` `requirements_in_list_summaries_are_kept` (feilet uten rettingen).
- **E43 del 2**, commit `287111ce`. `setika-geo/src/lists.rs::claims`: `sum`/`product` er alltid oppsummeringene
  (A3); unntaket for innebygde navn med ukjente gjelder bare `min`/`max`. Test: `setika-api::it`
  `list_semicolon::lowercase_sum_and_product_are_the_summaries` (feilet uten rettingen).
- **E65 (1), (2)**, commit `cb3a4dc5`. `calculus.rs`: `through_logarithm` (1^∞ eksakt via ln),
  `parameter_cases_at_infinity` (tilfeller med én parameter), ellers `cas.limitParameter`; `asymptote.rs`:
  `u^v` gir loddrett asymptote fra grunntallet. Tester: `g10_limits` `limits_at_infinity_with_an_unknown_number`,
  `limits_of_the_form_one_to_infinity_are_exact`. Docs: `crates/setika-cas/LIMITATIONS.md`.
- **E35 (5)**, commit `1f6c5bf6`. Skjulte alias (`alt`) i `commands.rs`, `Viss` i `builtins.rs`, og i
  `commands_help/registry/*.rs` (`.hidden`), som testene krever. Lagt til: Løys, NLøys, KLøys, LøysODE, NLøysODE,
  Botnpunkt, Skjering, GrafSkjering, SkjeringYAkse, Stiging, Følgje, Rekkje, Antal (og regnearkets `antal`), Viss
  (også regnearkets `viss`), Einingsvektor, GeometriskStad, InnskrivenSirkel, OmskrivenSirkel. Vurdert og droppet:
  a-infinitiv (Forenkla, Derivera, Integrera, Faktorisera: valgfri form, mange navn), `antalviss` (sjelden),
  Spegl, Boge. Docs: `docs/inntasting.md` A8 (forslag fra sporet).
- **E65 (3)** (galt svar), commit `a1d950f8`. `setika-geo/src/symbolic/evaluator.rs`: en definert funksjon sendes
  alltid med sin egen variabel (også `Tangent(b, f(s))`), og uttrykk med definerte funksjoner i én variabel sendes
  som funksjon til kommandoene som tar en (`cas::takes_function`); `Løs` uten variabel får den. Tester:
  `setika-api::it` `function_variable::*` (feilet uten rettingen).
- **E62 (6)**, commit `fe19b285`. `lists.rs::same`: hele tall opp til 2^53 sammenlignes eksakt. Test:
  `missing_commands::mode_of_a_list`.
- **For sporet geo**: `3f481357` (`GraphPoints::stretch`, E34 (6)), `ff7a8602` (`Plan(likning)` bare første grad,
  E61 (9b); `0^x` krever x > 0, E34 (6)).

## Pågår

E42 (Tangent for delt funksjon, `Hvis` uten ellers-gren).

## Neste

E42 → E35 (1)/(6)/(7) → E85 (1) → E38 (7), (16), (20), (27), (29) → sjekker, merge main, rapport.
