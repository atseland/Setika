# Spor `deloppgave`

## Del A: ferdig (gren t3/cas-subtask-letter-list)

- **Bokstavlista** (felles for D343, D346, D347): `ui/src/components/common/LetterList.tsx` (visning, plassering, fokus) og `ui/src/components/common/letters.ts` (reglene uten DOM: `LETTERS`, `nextLetter`, `entries`, `startIndex`, `keyAction`, `opensUp`). API i `docs/design/system/components/Bokstavliste/README.md`. CSS: `.bokstavliste` i `ui/src/design/components.css`. Nytt ikon `trash` i `Icon.tsx` (for «Slett …»).
- **D347 i CAS**: «Start deloppgave» med pil (`CasComposer.tsx`) og Alt+D (`CasController.keys`) åpner lista; `used` = bokstavene i `subtasks().groups` (2D og 3D), `preferred` = `nextLetter(used)`. `newSubtask(letter, refocus)` kaller `cas_add_subtask { letter }`.
- **Kontraktendring**: `cas_add_subtask` tar `{ letter: char }` (bare a–z, ellers `rpc.arguments`); `Session::cas_add_subtask(letter)`; `error.cas.subtasksUsedUp` fjernet (ubrukt). `ui/src/generated/commands.ts` laget på nytt.
- **Filer utenfor sporets eierskap** (mulig flettekonflikt med `motor`/`besvarelse`): `crates/setika-api/src/rpc.rs`, `crates/setika-api/src/session/rows.rs`, `crates/setika-api/tests/contract/signatures.rs`, `crates/setika-api/tests/it/subtasks.rs`, `ui/src/generated/commands.ts` (generert), `ui/src/i18n/errors/{nb,nn,en}.json` (fjernet kode), `ui/src/backend/api.ts`, `ui/src/styles/cas.css` (kommentar), `ui/e2e-app/ui-review.mjs` (sett `deloppgave`), `docs/ARCHITECTURE.md`, `docs/besvarelse.md`.
- **Fokus**: valg fra en CAS-rad gir tastemottakeren i feltet fokus straks (`focusRow(row, true)`), så taster rett etter valget ikke går tapt; hadde knappen fokus (tastatur), går fokus tilbake til den.
- **Tekster**: `subtask.none`, `subtask.used`, `cas.startSubtask`, `cas.startSubtaskKey`, `cas.subtaskList`; `cas.newSubtask*` fjernet.
- **Tester**: `ui/unit/letters.test.ts` (6), `crates/setika-api/tests/it/subtasks.rs::adding_a_subtask_appends_the_chosen_letter_after_redo`, `ui/e2e/cas-subtasks.test.mjs` (7), `ui/e2e/autocomplete.test.mjs`, `ui/e2e-app/oppgaver.test.mjs`.
- **Skjermbilde**: `kjoring/skjermbilder/D347/60-bokstavliste.png` (`UI_REVIEW_SET=deloppgave pnpm -C ui skjermbilder:app <mappe>`).
- Kjørt grønt etter `git merge main`: berørte e2e (21 filer, 280 tester), `e2e:app` (50), `smoke` (11), `unit` (155), nextest setika-api (1492), clippy workspace, check workspace.

## Rettingsrunde (review F1–F3), ferdig

- R1: `Subtasks.cas` (bokstavene med merke i CAS 2D og 3D, `Session::cas_letters`) er «i bruk» i CAS-lista; Python og regnearket teller ikke. Test: `python_subtasks.rs::clearing_the_code_removes_the_program_and_its_output_and_the_answer_stays`.
- R2: `cas_add_subtask` avviser en bokstav som alt har merke i CAS med `cas.subtaskInUse` (ny feilkode, tekster i `errors/{nb,nn,en}.json`). Test: `subtasks.rs::adding_a_subtask_appends_the_chosen_letter_after_redo`.
- R3: `watchDismiss.onOutside(byOpener)` i `ui/src/shared/popup.ts`; lista lukket med knappen gir fokus tilbake som ved Esc. Test: `cas-subtasks.test.mjs` «Enter rett etter valget …».
- Grønt etter `git merge main`: unit 155, berørte e2e (29 filer, 345/348 ok, 0 feil), smoke 11, e2e:app, nextest setika-api 1492, clippy.

## Forkastede veier

- `api.casEval(count()+1, "d)")` fra UI-et: `count()` er flaten som vises, ikke panelets, og review F1 sier motoren velger raden. Derfor bokstavargument på `cas_add_subtask`.
- Bygge på `ContextMenu`: fokuserer første valg, snur ikke oppover og har ikke bokstavtaster.
- Fokus tilbake med vanlig `focus()` på `<math-field>`: MathLive tar fokus etter 60 ms og gir opp når loggen tegnes på nytt, og taster i pausen gikk tapt (sjekket: Alt+D, Enter, «5+5», Enter ga ingen rad). Nå fokuseres `.ML__keyboard-sink` direkte, synkront i `close`.
- `pointerenter` for markering: en ny liste under en stillestående musepeker stjal markeringen. Bruker `pointermove`.

## Del B: D343 Python (gren t3/python-subtask-tabs-run-stop), ferdig

- **Felles bar** `ui/src/components/common/SubtaskBar.tsx` (aa29c77f, også for D346): «Gjør til deloppgave» uten bokstav; ellers «Deloppgaver:», faner (`role=tablist`, ▾ på den valgte), «+». README `docs/design/system/components/Deloppgavebar/README.md`. CSS `.deloppgavebar*` i `ui/src/design/components.css`.
- **Rust** (6012a7d5): `python_move {from,to,confirmed}` (T28: advarsel med `others` når koden uten bokstav flyttes ved siden av andre programmer med innhold), `python_delete`, `python_restore` (angre, bare i samme dokument, aldri over et nyere program). `Subtasks.python`. Nye feilkoder `python.letterInUse`, `notOnlyProgram`, `nothingToRestore`, `restoreBlocked`. Tester i `crates/setika-api/tests/it/python_subtasks.rs` (5 nye).
- **UI** (9b7460d3, f323a662): ▶/■ først i kodehodet (`PythonRunButtons`), select og «main.py» borte, «Slett programmet» nederst i ⋯ med «Angre», T28-dialog, eksportnavn `programFile(oppgave, bokstav)` (`ui/src/python/fileName.ts`, `ui/unit/python-file-name.test.ts`). Retting f323a662: editoren sendte endringer under nøkkelen programmet ble åpnet med, så skriving etter «Gjør til deloppgave» ble forkastet.
- **Filer utenfor eierskap**: `crates/setika-api/src/commands.rs` (tre RPC-navn), `session.rs` (felt `python_deleted`), `ui/src/state/content.ts` (`python: []`), `tests/contract/*`, `ui/e2e-app/ui-review.mjs` (sett `python`).
- **Skjermbilder**: `kjoring/skjermbilder/D343/` (`UI_REVIEW_SET=python pnpm -C ui skjermbilder:app ../kjoring/skjermbilder/D343`).
- **Avvik fra agentens forslag**: ⌘. stopper fortsatt (forslaget sa ingen snarvei for Stopp); tomme programmer lagres ikke (en ny fane fra «+» finnes bare mens den vises).
- Retting 3803522e: statuslinja viste markøren fra forrige program etter bytte av fane (sett i 06-angre); `PythonEditor` melder posisjonen etter `setState`. e2e-assert i slettetesten.
- Avvik mot utkastet: «Slett programmet» står i ⋯-menyen (D343 sier det; utkastet a8-python-deloppgaver bilde 3 viser det i bokstavlista). Meldingen er lys (felles toast), utkastet mørk.
- Tester: nextest setika-api+setika-doc 1568, clippy workspace, fmt, unit 166, build (etter merge av main, som bare tok inn docs). Python-e2e 17 filer grønne før merge; python-deloppgave+python-ui (37) grønne etter siste retting. Øvrige berørte e2e 12 filer: 182/185, én 404-feil i files.test.mjs fordi `pnpm build` skrev `dist` samtidig, grønn på ny kjøring; de hoppede er eksamenstester (avskrudd). smoke 11, e2e:app 51 (på siste kode).

### Rettingsrunde del B (review R1–R2), ferdig (dcd5a98d)

- R1: `Deleted.beside` (id-ene til programmene ved siden av ved slettingen); `python_restore` gir tilbake en T28-blanding som fantes da, men aldri ved siden av et program laget etterpå. Test: `python_subtasks.rs::undo_brings_back_a_mixed_state_that_existed_when_the_program_was_deleted` (feilet uten rettingen).
- R2: `restoreDeleted()` krever ikke lenger `canChange()`: venter på et bytte som pågår, gjenoppretter også under kjøring; da bytter ikke panelet, fanen kommer tilbake og skjermleseren får `python.restored`/`python.restoredUnlettered` (nye tekster). e2e: `python-deloppgave.test.mjs` «Angre» mens et annet program kjører … (feilet uten rettingen, logg testkjor/ecb5842d2779bde5/646468464738).
- Grønt: nextest setika-api+setika-doc 1569, clippy, fmt, build; python-deloppgave/ui/save/files 54/54 (testkjor/03aa2c62b80d8cdf/2857a6fec0a5). `git merge main` (bare docs) etterpå.
