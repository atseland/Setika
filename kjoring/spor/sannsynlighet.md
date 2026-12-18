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

## Pågår
- UI-et kompilerer ikke ennå etter Rust-endringen (bruker `post`, `shade`, `interval`). Neste: `probability.ts` rundt panelet, D340-panelet, grafen med merker, Hypotesetest, bilde til besvarelsen.

## Avtaler med PL
- Filer utenfor eierskapet som ble rørt for å fjerne posten: `cas/rows/*`, `session/rows.rs`, `storage/document.rs`, `dto.rs`, én linje i `commands.rs`, `CasRow.tsx`, `CasController.ts`. Meldt til PL, ikke besvart.

## Prøvd og forkastet
- Formatversjon 3.15: brøt fire filversjonstester i setika-doc og ville kollidert med andre spor. Beholdt 3.14 (ingen bakoverkompatibilitet kreves).
