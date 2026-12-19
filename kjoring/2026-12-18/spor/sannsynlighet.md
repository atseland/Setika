# Spor: sannsynlighet (D340, D346, bildepost fra D341)

Worktree: `t3-2e181d21-ff1091874b6d527a`, gren `t3/probability-hypothesis-images`.

## Ferdig
- Deloppgavebaren hentet inn med `git cherry-pick aa29c77f` (ebcaddd3). Uendret.
- Rust (commit «sannsynlighet: faner per deloppgave …»):
  - Den gamle posten (B20/D154/D182) er fjernet helt: `probability/post.rs`, `probability_post`, `CasRow.probability`, `post` i CAS-radene, lagring og tester.
  - `Panel { selected, tabs: [Tab { letter, settings }] }` i dokumentet, sjekket av `Panel::check` (feilkode `probability.badTabs`). Ingen nye kommandoer: `probability_settings` gir panelet, `probability_save { panel }` lagrer det.
  - Grafen har `shades` og `marks` (klamme med tekst) for alle fordelinger; utregningen har CAS-kommando for alle intervaller.
  - Hypotesetest: konfidensintervallet er fjernet; resultatet har fordelingen under H₀, graf med p-verdiområdet merket og CAS-kommandoen.
  - Tester: `cargo nextest run -p setika-api probability hypothesis` (bl.a. `each_subtask_keeps_its_own_state_in_the_document`, `a_deleted_subtask_comes_back_with_undo`, `the_marked_area_and_the_command_give_the_p_value`), clippy rent, kontrakten regenerert.
- `ui/src/probability/tabs.ts` med `ui/unit/probability-tabs.test.ts` (8 tester grønne).

- UI (f980f103, e235428d, 7f6259f9, 134f6e51):
  - `probability.ts` rundt panelet (`commitPanel`, seriell lagring), `image.ts` (bilde av grafikkfeltet med lyse farger, `answer_add_image`), `CopyButton.tsx`.
  - D340-panelet i `ProbabilityDistribution.tsx`, faner i `ProbabilitySwitch.tsx`, deloppgavebaren i `ProbabilityPanel.tsx` (slett med «Angre»), Hypotesetest som regner mens eleven skriver i `ProbabilityTests.tsx`, klammer og skyggelagte områder i `ProbabilityChart.tsx`.
  - Fjernet tekster og stiler (forklaring, piltaster, resultatboks, «Forventning og spredning», topplinje, «Utfør testen», konfidensintervall).
  - Docs: `docs/design/system/arbeidsomrader.md` (Sannsynlighet), `CASrad/README.md`, `docs/ARCHITECTURE.md`.
  - e2e: `e2e/probability.test.mjs` (panel, hypotesetest, binomisk test, faner og angre), `e2e/besvarelse.test.mjs` (bilder i deloppgavene, PDF, lagre/åpne, sletting beholder bildene).
  - Skjermbilder: `kjoring/skjermbilder/D340/` (70–72) og `D346/` (73–77), med avvik i README-ene. `UI_REVIEW_SET=sannsynlighet pnpm -C ui skjermbilder:app <mappe>`.
- main flettet inn (ef1ff406). Etter flettingen: clippy rent, nextest setika-api og setika-doc 1565/1565, `pnpm -C ui build` og `unit` (174) grønne, e2e probability/besvarelse/a11y-axe/document-state/vindusbytte/a11y 126/128 ok og 0 feil, `e2e:app` 51/51, `smoke` 11/11.

## Rettingsrunden (review-sannsynlighet.md)
Commits: 93af9ac4 (R1, R2, S1), 815f5d92 (R3, R4, R5, R7, S2, S3, S4), acdd6400 (R3-testen), merge av main c0c3933e, pluss skjermbilder og denne fila.
- R1: `cas.rs` regner halen direkte (`tail_value`: `1 - F(x)` og `F(b) - F(a)` blir `upper`) og `DistributionCommand::upper` i `crates/setika-num/src/commands.rs` (utenfor eierskapet, ingen eier i lista). Tester: `the_command_gives_the_panels_value_far_out_in_the_tail` (setika-api), `the_upper_tail_does_not_vanish` (setika-num). Sjekket at de feiler uten rettingen.
- R2: `chart.rs` utvider vinduet til områdene. Test `the_tails_show_however_far_out_the_observation_is`, feiler uten.
- R3/R4: svaret er knyttet til fane, innstillinger og versjon (`keyOf`), innsetting sperret til svaret hører til det som vises; `solve()` husker fanen. e2e i `probability.test.mjs` feiler med gammel `ProbabilityDistribution.tsx`. Hypotesetest har samme nøkkel uten egen e2e.
- R5: `restore` i `tabs.ts` gjør ingenting når det ville kastet nytt arbeid. Unit-test feiler uten.
- R6: utgår (stedfortrederen).
- R7: `ui/src/probability/figures.ts` tar med normaltilnærmingen, varselet og forklaringen i bildet; unit-test.
- S1 `box_text` i Rust, S2 `ui/src/probability/labels.ts`, S3 symbol pluss kort tekst i Hypotesetest, S4 kortere testnavn og verktøytips.
- Sjekker etter merge: clippy rent, nextest setika-api + setika-num 1634/1634, build, unit 181/181, e2e probability/besvarelse/a11y-axe/a11y/document-state/vindusbytte 128 ok 0 feil (`testkjor/4e7f5364d2cadb29/0864d6e52ca2/logg.txt`), `e2e:app` 51/51 (`.../6d630963bb88/logg.txt`). Skjermbilder 70–77 tatt på nytt.

## Regresjoner fra kontrollen (kontroll-sannsynlighet.md)
- K1: `nudge()` i `ProbabilityDistribution.tsx` binder fanen når steget tas, også mens det venter i køen, og lagrer i den fanen med `withTabSettings`. e2e «et steg med piltasten havner i fanen det ble tatt i (K1)» feilet uten rettingen (`testkjor/9ac3bbdd53141d23/9f158d252f13/logg.txt`).
- K2: `exact()` i `hypothesis.rs` skriver korteste tekst som gir samme f64 tilbake. Test `the_command_keeps_the_numbers_the_test_used` feilet uten rettingen («0.05»).
- Sjekker: clippy rent, nextest setika-api 1513/1513, unit 181/181, `e2e/probability.test.mjs` 14/14 (`testkjor/47b095c07b3ec88b/4de90e41c441/logg.txt`).

## Pågår
- Ingenting. Rettingsrunden levert til PL.

## Avtaler med PL
- Filer utenfor eierskapet som ble rørt for å fjerne posten: `cas/rows/*`, `session/rows.rs`, `storage/document.rs`, `dto.rs`, én linje i `commands.rs`, `CasRow.tsx`, `CasController.ts`. I tillegg `ui/unit/i18n-text.test.mjs`, `ui/unit/shared-ui.test.mjs`, `docs/ARCHITECTURE.md`, `CASrad/README.md` og e2e-filene a11y-scenarios, document-state, vindusbytte og probability-screenshot. Meldt til PL i sluttrapporten.

## Prøvd og forkastet
- Formatversjon 3.15: brøt fire filversjonstester i setika-doc og ville kollidert med andre spor. Beholdt 3.14 (ingen bakoverkompatibilitet kreves).
