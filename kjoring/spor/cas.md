# Spor `cas` (bølge 1)

Gren `t3/fix-cas-command-edge-cases`, worktree `t3-7c53abed-…`. Brief fra PL: E65 (1)–(3), E43, E35 (1), (2), (5), (6), (7), E85 (1), E42, E38 (7), (16), (20), (27), (29).

## Forespørsel til PL (åpen)

**Be om `crates/setika-geo/src/symbolic/` for bølge 1.** [kode] Årsaken til E65 (3) ligger der, ikke i `setika-cas`:
`crates/setika-geo/src/symbolic/evaluator.rs` (rundt linje 545) sender en navngitt funksjon til `Tangent` bare som
kroppen (`t^2`), med unntaket `kind != Family::Tangent`. `Tangent` i `setika-cas` godtar allerede funksjonen med
parameter (`Assign { params }`), men får den ikke. Med `f(t) := t` får den to nakne symboler og kan ikke skille dem.
Det samme gjelder trolig E42 (`piecewise_command` i samme mappe) og rekke-`Sum` (evaluator.rs rundt linje 999).
Geo-punktene i bølge 1 (E34, E61, E22, E21, E57, E64 (6), E62 (6), E38 (18), E83) nevner ikke `symbolic/` (grep i
gjenstar), så faren for konflikt er liten. Til svar kommer: jeg retter det som ligger i mine crates først.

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
  Del 2 (`sum` følger `Sum`) trenger `crates/setika-geo/src/lists.rs` linje ~106 (innebygd navn med ukjente blir
  ikke listekommando): venter på svar om eierskap.

## Pågår

E65 (1), (2).

## Neste

E35 (2) → E43 → E65 (1)/(2) → E35 (5) aliaser → resten.
