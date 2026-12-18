# Spor `deloppgave`

## Del A: ferdig (gren t3/cas-subtask-letter-list)

- **Bokstavlista** (felles for D343, D346, D347): `ui/src/components/common/LetterList.tsx` (visning, plassering, fokus) og `ui/src/components/common/letters.ts` (reglene uten DOM: `LETTERS`, `nextLetter`, `entries`, `startIndex`, `keyAction`, `opensUp`). API i `docs/design/system/components/Bokstavliste/README.md`. CSS: `.bokstavliste` i `ui/src/design/components.css`. Nytt ikon `trash` i `Icon.tsx` (for «Slett …»).
- **D347 i CAS**: «Start deloppgave ▾» (`CasComposer.tsx`) og Alt+D (`CasController.keys`) åpner lista; `used` = bokstavene i `subtasks().groups` (2D og 3D), `preferred` = `nextLetter(used)`. `newSubtask(letter, refocus)` kaller `cas_add_subtask { letter }`.
- **Motor (liten kontraktendring)**: `cas_add_subtask` tar `{ letter: char }` (bare a–z, ellers `rpc.arguments`); `Session::cas_add_subtask(letter)`; `error.cas.subtasksUsedUp` fjernet (ubrukt). `ui/src/generated/commands.ts` laget på nytt.
- **Tekster**: `subtask.none`, `subtask.used`, `cas.startSubtask`, `cas.startSubtaskKey`, `cas.subtaskList`; `cas.newSubtask*` fjernet.
- **Tester**: `ui/unit/letters.test.ts` (6), `crates/setika-api/tests/it/subtasks.rs::adding_a_subtask_appends_the_chosen_letter_after_redo`, `ui/e2e/cas-subtasks.test.mjs` (7), `ui/e2e/autocomplete.test.mjs`, `ui/e2e-app/oppgaver.test.mjs`.
- **Skjermbilde**: `kjoring/skjermbilder/D347/60-bokstavliste.png` (`UI_REVIEW_SET=deloppgave pnpm -C ui skjermbilder:app <mappe>`).
- Kjørt grønt etter `git merge main`: berørte e2e (21 filer, 280 tester), `e2e:app` (50), `smoke` (11), `unit` (155), nextest setika-api (1492), clippy workspace, check workspace.

## Forkastede veier

- `api.casEval(count()+1, "d)")` fra UI-et: `count()` er flaten som vises, ikke panelets, og review F1 sier motoren velger raden. Derfor bokstavargument på `cas_add_subtask`.
- Bygge på `ContextMenu`: fokuserer første valg, snur ikke oppover og har ikke bokstavtaster.
- Fokus tilbake med vanlig `focus()` rett etter valg: MathLive tar fokus etter 60 ms og gir opp når loggen tegnes på nytt. CAS gir fokus via `restoreFocus`/`newSubtask(…, refocus)` etter at merket står der.
- `pointerenter` for markering: en ny liste under en stillestående musepeker stjal markeringen. Bruker `pointermove`.

## Del B

Ikke startet; venter på at PL fletter del A.
