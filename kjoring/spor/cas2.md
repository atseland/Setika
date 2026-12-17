# Spor `cas2` (bølge 2)

Gren `t3/fix-cas2-algebra-cases`, worktree `t3-c6df4909-…`. Brief fra PL: E90; E46 (N4); E92; E33, E45, E58, E59,
E55, E63, E64 (1)–(5), (7), E62 (2)–(5), (7), E20a, E20b; E61 (3), (5), (7)–(11), E21 (2), (3); E51; B33; `KLøs` alle tall over ℂ.

## Avtaler med PL

### Til PL
- Sporet ui (2026-12-17) ba om E85 (3) (≈-knappen ved frie parametere og betingede svar, `result.rs::decimal_lines` og
  `cas/rows/compute.rs`), E40 (1) (`NLøsODE`/`Retningsfelt` uten navn, `cas/engine.rs`), E40 (2)/(7)
  (`cas/rows/compute.rs`, `figure_notes.rs`) og E38 (23) (`cas/rows/locals.rs`, `parse.rs`). De står ikke i briefen
  til cas2, så sporet tar dem bare hvis PL legger dem til. [kode] etter ui-sporet, ikke sjekket av cas2.
- cas2 har rørt `setika-api/src/result.rs` og `a11y/speech.rs` (to linjer hver, for `AlleKomplekse`).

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
- **E90, nærliggende former**, commit `bcbc2821`. Identitetstilfellene følger forutsetningene: en
  parameterforutsetning som utelukker verdien fjerner tilfellet, og krav på den ukjente (`x > 0`) går inn i
  `on_domain`/`everywhere`. Med grenser (`-5 <= x <= 5`) legger `inequality/mod.rs::identity_in_window` til
  tilfellet. Test: `case_answers::identities_respect_assumptions_and_bounds` (feilet før).
  Uendret: `Løs(a x + b = 0, 0 <= x <= 3; x)` gir `cas.boundUndecided` som før.
- **E46 (N4)**, commit `83797ef5` (erstatter `552ef352`). Sjekken ligger i tolkeren
  (`setika-expr/src/decimal_comma.rs::mixed_solve`, kalt fra `parse_with`), så alle felt dekkes: blander leddene i
  `Løs`/`KLøs`/`LøsODE` likninger og rene aritmetiske uttrykk, og teksten har komma mellom sifre, gir
  `decimalComma` med forslaget (ikke `{}`). `Løs(3x = 1,5)` gir nå `decimalComma` i stedet for
  `cas.solveInterval`. Tester: `setika-api::it school::a_decimal_comma_in_solve_is_an_error_with_the_fix`, enhetstest
  i `decimal_comma.rs`.
- **E92**, commit `cd89c5e0` og `83797ef5`. `cas/names.rs::object_value`: LaTeX lages fra definisjonsuttrykket
  (`definition_expr`), ikke fra teksten tolket uten kontekst. Test:
  `school::words_in_object_definitions_stay_whole_in_latex`.

- **E45**, commit `6132e1ee`. `analysis.rs::scan`: eksakte røtter slås bare sammen når verdiene er like
  (1e-12), ikke innen 1e-6 absolutt; `side_sign` ser naboer ned til 1e-12. `Toppunkt(x^3/3 - x^2/4000000)` gir
  `(0, 0)`, ikke `{}`. Test: `n8_analysis::close_extrema_are_kept_apart` (feilet før). `integrate/abs.rs`
  (1e-6 i kontrollen av at alle røtter er kjent) er ikke endret: røttene der er eksakte, og 1e-6 brukes bare til å
  se om søket fant en ukjent rot.
- **E58 (2)**, commit `0783bec4`. `inequality/sign_chart.rs::end_expr` merker en grense funnet ved søk som
  tilnærming, så raden vises med «≈» og appens sifre (`Løs(e^x > x^2)`). Dekker også E58 (3) for ulikheter. Test:
  `solve_wrong_answers::searched_inequality_bounds_are_approximations` (feilet før).
- **E58 (5)**, commit `1d5e21ef`. Ny `inequality/parametric.rs`: lineær ulikhet med parametre. Fortegnet fra
  antakelsen gir retningen (`a x > 1, a > 0` gir `x > 1/a`). Uten antakelse og med én parameter drøftes
  tilfellene (`a > 0`, `a < 0`, `a = 0`), som for likninger. Med flere parametre gir den ny kode
  `cas.inequalityParameterSign`, som sier at eleven kan skrive fortegnet. Test:
  `solve_wrong_answers::linear_inequalities_with_a_parameter`.

## Pågår

- Punkt 4: E33, E45, E58, E59, E55, E63, E64, E62, E20a, E20b.

## Forkastet

## Neste handling

- Punkt 4: E33 Arg i grader, E59 F4, produktgruppen (Q16), så resten. E59 F6 er utsatt: verdien er riktig avrundet
  til appens sifre (10), men ligger under √2; retting krever at visningen kjenner definisjonsmengden.
