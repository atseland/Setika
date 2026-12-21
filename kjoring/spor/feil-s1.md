# Spor S1 «svar» (feilrunden, D358)

Gren `t3/feil-s1`. Eier: `crates/setika-expr`, `crates/setika-num`, `crates/setika-api/src/cas/rows/`,
`ui/src/i18n/errors/{nb,nn,en}.json`. Andre filer uten eier i runden (`setika-cas`, `result.rs`, `hypothesis.rs`)
endres der feilen ligger, og står i rapporten.

## Ferdig

- **E142, E141 (del):** `cas/rows/domain.rs` (`outside_domain`, kalt i `run.rs` etter `evaluate_tracked`). Et kall
  eller en potens av endelige tall uten reell verdi gir `cas.outsideDomain` («sqrt(−4) er ikke definert …»),
  `f(-4)` gir `cas.undefinedAt` som D345. Et svar med `i` uten slik kilde gir `cas.notReal`. Rader med `i` eller
  KLøs/Re/Im/Arg/Konjugert/CFaktoriser regnes som før. `atan2(0, 0)` er NaN i `eval.rs`. Test:
  `tests/it/domain.rs::a_number_outside_the_domain_of_a_function_is_an_error`. Hjelpen: `hjelp/definisjonsmengde.md`.

- **E143:** `parser/mod.rs` `interval_example`: `x ∈ [0, 3]` gir `parse.inequalityExample` med elevens tall
  («Skriv 0 <= x <= 3.»), også åpne ender (`]0, 3[`, `⟨`, `(`). Test: `setika-expr/tests/text_literals.rs`.
- **E152:** `parser/operands.rs`: en sum eller et produkt med mer enn ett ledd foran semikolonet gir
  `parse.optionsMain`. Test: `tests/semicolon.rs::a_sum_has_one_term_before_the_semicolon`.
- **E153:** lexeren leser bare `\"` og `\\` som unntakstegn; skriveren (`text.rs`) dobler en skråstrek bare foran
  `"`, `\` og slutten. `LaTeX("\frac{1}{2}", …)` beholder skråstreken. Test: `tests/text_literals.rs`. Hjelpen:
  `hjelp/kommandoer/latex.md`.
- **E140:** `ast.rs::chain`, `text.rs` og `latex.rs` skriver `a < x ∧ x < b` som kjeden `a < x < b`; ∧, ∨ og ¬
  i teksten i stedet for `and`, `or`, `not` (leses tilbake av parseren, `tests/table.rs`). `result.rs::is_statement`
  ser ∧/∨ av påstander, så tegnet er →. `run.rs::interval_union`: Løs av en ulikhet gir intervallene med ∨ uten
  klammer (`x <= -2 ∨ x >= 2`). Hjelpen: `hjelp/ulikhet.md`, `losningsmengde.md`.
- **E155:** `compute.rs` (`kept_definition`, `as_definition`) og `form.rs` (`kept_by_engine`, bevart knapp i `of_row`):
  en følge og en definisjon med Hvis vises med →, knappen viser fortsatt Keep. Test: `form_cycle`, gullfila,
  `hjelp/lister-og-folger.md`.
- **E149:** `measure.rs::distribution_lines`: avrundet bare når verdien er en annen (`result::same_value`), så
  `InversBinomisk(10, 0.5, 0.9)` gir `= 7`. Test: `beta_r3_statgeo::distributions_in_the_answer_keep_full_precision`.
  Hjelpen: `registry/probability.rs`, `hjelp/binomisk-fordeling.md`.
- **E162:** `run.rs` `decimal_row`: et tall avrundet av `Numerisk` som er blitt en brøk, skrives med desimaler
  (`Numerisk(1/3; 15) + 1` gir `≈ 1.333333333`). Test: `beta_r2_cas::numeric_keeps_what_was_asked`.
- **E159:** teksten til `cas.onlyGeometricInfinite` (nb, nn, en) sier at grensen gjelder kommandoen og viser til
  Sum for andre uendelige rekker. Bare tekst; ingen ny test.
- **E126:** `hypothesis.rs::short_command`: kommandoen etter «I CAS:» skriver observatoren og frihetsgradene
  med færrest siffer (fra fire) som gir samme p-verdi med motorens ti siffer (`TFordeling(3, 1.133893419, sann)`).
  Valgt krav: ti siffer, ikke dokumentets avrunding, så CAS-raden aldri viser andre siffer enn testen også med
  flere desimaler. Binomisk står uendret (heltall). Test: `probability::tests::the_command_writes_the_statistic_short`.
- **E147:** `setika-cas/analysis.rs::scan`: byttes alle røttene fra søket i en definisjonsmengde ut med eksakte
  (`exact_in_range`), settes forbeholdet `searched` tilbake til det det var før søket (`budget::Caveat::or` er nå
  `pub(crate)`). Test: `search_caveat::exact_points_in_a_domain_have_no_search_note`. Hjelpen:
  `ekstremalpunkter.md`, `graf-definisjonsmengde.md`.
- **E151 (del):** `figure_notes.rs::figure_refusal`: `NLøsODE` av andre orden gir `geo.invalidDefinition` med
  skrivemåten. Test: `ode::a_second_order_equation_in_nsolveode_says_how_to_write_it`. Resten står i gjenstar.

## Rettingsrunden (2026-12-21, Codex F1–F4 fra PL)

- **F1:** `domain.rs::uses_complex`: en rad som bruker en definisjon med `i` (også gjennom andre definisjoner,
  funksjonskropper og `$n`) regnes som før. `z := 2 + i`, `z + 1` gir `3 + i`. Parametrene til en funksjon
  slås ikke opp som tall (`x := 2 + i`, `f(x) := sqrt(x)`, `f(-4)` gir fortsatt feil).
- **F2:** `domain.rs::visited`: i `Hvis` sjekkes vilkårene som regnes ut og grenen som velges, avgjort eksakt med
  `setika_cas::decide` som motoren. Ukjent vilkår: ingen gren sjekkes. Gjelder `outside`, `has_i` og `user_call`
  (`Hvis(1 > 0, 2, f(-4))` gir 2). Delte forskrifter (`p(x) := sqrt(-x), x < 0; sqrt(x), x >= 0`) var riktige fra før.
  `Hvis` selv regnes ikke som et kall med tallverdi.
- **F3:** `domain.rs::exact_arguments`: før et brudd meldes, regnes argumentene eksakt (`setika_cas::simplify`);
  er de ikke rasjonale, settes et argument innen 1e-12 fra 0 eller ±1 lik grensen. `sqrt(-sin(π))` gir 0;
  `sqrt(-0.0000000000001)` og `asin(1.0000000000001)` er fortsatt brudd.
- **F4:** `analysis.rs::scan`: tom punktliste beholder søkemerknaden.
- Tester: `domain::only_the_value_that_is_computed_is_checked_against_the_domain`,
  `search_caveat::exact_points_in_a_domain_have_no_search_note` (feiler begge uten rettingen, sjekket).
- `affected`: `hypothesis.rs` gir `e2e/probability` (`ui/e2e/affected-rules.mjs`, enhetstest i
  `ui/unit/affected-rules.test.mjs`).
- Hjelpen: `definisjonsmengde.md` (et navn med `i` i verdien gir komplekse tall).
- Sjekket på siste kode (Rust på `d27524c7`; fletten `5f4f0d57` tok bare inn `ui/e2e-app/en-kopi.test.mjs`): fmt,
  clippy, nextest `setika-api` og `setika-cas` (1954 bestått i tre kjøringer; én kjøring før dem stoppet på en
  test som ikke ble notert, trolig tidstesten under last, se under), doc-tester, `cargo check --workspace
  --all-targets`, hjelpetesten. På `5f4f0d57`: `pnpm -C ui build`, `e2e:files` med de 7 filene fra `affected`
  (93 bestått), `smoke` (11 bestått, 1 hoppet over) og `e2e:app` (53 bestått).

## Pågår

- Ingenting. Sluttsjekk 2026-12-21 på `781d5bcd` (etter fletting av `main`): fmt, clippy,
  `cargo nextest run --workspace` (2931 bestått), doc-tester, `cargo check --workspace --all-targets`,
  `pnpm -C ui build`, hjelpetesten, `e2e:files` med de 17 filene fra `pnpm -C ui affected` (175 bestått, kjørt på
  `ff4af3b6`; etterpå er bare hjelpetekst endret), `smoke` (11 bestått, 1 hoppet over: eksamensmenyen i webappen)
  og `e2e:app` (53 bestått).
- Til PL: `pnpm -C ui affected` mangler regel for `crates/setika-api/src/hypothesis.rs`; e2e-fila er
  `e2e/probability.test.mjs` (kjørt, bestått).
- `session::tests::a_doubling_chain_gets_its_value_quickly` feilet to ganger under full parallell last (grensen
  er 5 s). Alene tar den 1,5–1,8 s, likt med og uten domenesjekken i `run.rs`: last, ikke grenen.

## Forkastet

- E139b (Grense med abs og sin(x)/x mot ∞): krever ny regel i `calculus.rs`, ikke smalt. E139a, E141 (`SkjæringYAkse(ln(x))`) og E144a ligger i S2s filer. E144b er et valg om hvilke navn `Deriver` nekter. Alle står i gjenstar.

- E151 felles reserve (`row.noObject` for figurrader uten svarlinje): traff skjulte rader, `Verdi`, `Tekst("Hei")` og `Asymptote`; `owns` er ikke oppdatert for nye rader. En generell arm for `InvalidExpression` i `figure_refusal` brøt `Tekst("Hei")` og `cas.notList`.

- E146 i feilrunden: gradmerket er bygget for likninger; tallsvar med ° krever endringer i `result.rs`, `angle.rs`, tale og `$n`, og retningen (° overalt eller ingen steder i Grader overalt) er et valg. Står i gjenstar med spørsmål.

- Rette i `setika-geo` evaluator (`undefined_at`): fila eies av S2. Sjekken i radene dekker også `sqrt(-4)` skrevet rett inn.

## Neste

- Rapport til PL.
