# Spor `cas2` (bølge 2)

Gren `t3/fix-cas2-algebra-cases`, worktree `t3-c6df4909-…`. Brief fra PL: E90; E46 (N4); E92; E33, E45, E58, E59,
E55, E63, E64 (1)–(5), (7), E62 (2)–(5), (7), E20a, E20b; E61 (3), (5), (7)–(11), E21 (2), (3); E51; B33; `KLøs` alle tall over ℂ.

## Avtaler med PL

## Ferdig

- **E90** (galt svar) og **punkt 8** (`KLøs` over ℂ), commit `03a19f80`. `solve/parametric.rs`: `identity_cases` gir
  tilfellet også når likningen har definisjonskrav på den ukjente (løser likningen på nytt med parameterverdiene,
  `on_domain`), når det ikke finnes andre røtter, og når telleren ikke har den ukjente (`x/x = a`). Ny `everywhere`
  for «alle verdier» over ℝ og ℂ (over ℂ: `x ∈ ℂ når x ≠ 0`). `condition::ALL_COMPLEX` (`AlleKomplekse`) vises `x ∈ ℂ`;
  `command/run.rs::solve_exact` gjør `Alle` om for `KLøs`. Også `setika-api/src/result.rs` og `a11y/speech.rs`
  (to linjer, ingen eier) for den nye formen. Tester: `setika-cas::case_answers`
  `identities_on_the_domain_are_kept_without_other_roots`, `complex_solve_says_all_complex_numbers` (feilet før).
  Uendret etter brukerens valg om drøfting: når en rot finnes og betingelsene utelukker tilfellet
  (`sqrt(x)^2 = a x` gir `x = 0 når a ≠ 1`), står tilfellet ikke.
- **E46 (N4)**, commit `552ef352`. `cas/rows/reading.rs::decimal_comma_in_solve`: blander leddene i
  `Løs`/`NLøs`/`KLøs` likninger og uttrykk uten `=`, og teksten har komma mellom sifre, gir raden `decimalComma` med
  forslaget (ikke `{}`). `Løs(3x = 1,5)` gir nå `decimalComma` i stedet for `cas.solveInterval`. Test:
  `setika-api::it school::a_decimal_comma_in_solve_is_an_error_with_the_fix`.
- **E92**, commit `cd89c5e0`. `cas/names.rs::object_value`: `latex_of` tolker med `c.parse` (dokumentets
  kontekst), ikke kontekstløst. Test: `school::words_in_object_definitions_stay_whole_in_latex`.

## Pågår

- Punkt 4: E33, E45, E58, E59, E55, E63, E64, E62, E20a, E20b.

## Forkastet

## Neste handling

- Punkt 4 i briefens rekkefølge.
