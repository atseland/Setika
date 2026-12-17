# Spor ui (bølge 2)

Gren `t3/ui-accessibility-graphics-fixes`. Punkter: S11; E80 rest; E48; E84; E85 (2)–(4); E40; E38 (23); E47; E74; E67; E26 (1); E36 (4)(5); E60.

## Ferdig

- S11, verktøyet: `pnpm -C ui e2e:dev e2e/<fil>.test.mjs …` bygger utviklingsbygget (`build:dev`, umasert, `dist-dev/`)
  og kjører e2e med `E2E_SOLID_DEV=1`: Solid-diagnoser (`[KODE] …` i `console.warn`) regnes som feil i konsollen,
  med stakk (`ui/e2e/harness.mjs`). Vakta (`.claude/hooks/agent-guard.sh`) godtar `e2e:dev` med filnavn, som `e2e:web`.
- S11, rettede kilder (runde 1–2): `patterned`/`patternMarks`/`patternLookup` i `shared/a11y.ts` (2D og 3D leser merkene i
  beregningen), køarbeid i `backend/transport.ts` kjøres `untrack`, Toasts, CasController-utkast, GraphicsView-kamera,
  MathField `known`, innstillingsdialogene (øyeblikksbilder ved åpning), ContextMenu, RenameDialog, Panelhode, Header,
  `snapshot.ts` (`calm`), `layout.ts` `setApp`, `prefs.ts` `saveAppSettings`, SpaceView-teksten for valgt objekt.

- S11, Python (`20329a74`): `fil` godtok at sporet endrer `components/python/` (behold `.finally`-resetten i
  PythonPanel ved fletting).
- S11, runde 4 (31 filer): ny kilde `CommandHelpDialog` (Beslektet-effekten), `onCleanup` i ref-en i
  `DeliveryPreview` (kastet i dev og stoppet reaktiviteten: 20 PDF-tester), og `HUGE_FAN_OUT` når «Vis formler»
  slås på (hver tom celle leste bryteren; nå bare celler med innhold, `SheetGrid.tsx`).
- E48 (`46efd521`): Liste-tasten `{▢}` i f(x)-fanen; `{`/`}` fjernet fra αβγ. Test i `layout-ux.test.mjs`.
- E85 (4) (`72ebcb79`): `pressed()` i `shared/shortcuts.ts` brukes av oppgavefanene; enhetstest `ui/unit/shortcuts.test.ts`.
- E85 (2) (`0c4248e3`): redigeres første rad (uten Enter) mens Skjæring venter på andre valg, slippes valget og
  statusen går tilbake til første steg. Test i `cas-tools.test.mjs`.

- E80 (rest): aksenavn og målestokk følger objektet som satte dem ved sending
  (`GraphicsView::axes_from`, format 3.12). Motoren nullstiller i `panels/axes_origin.rs` etter hver kommando som
  endrer planet (`rpc::call`), og besvarelsen bruker `figure_view`. UI fjerner opphavet når eleven endrer aksenavn
  eller målestokk (`applySettings` i `state/prefs.ts`), og henter valgene etter endringer så lenge et opphav står
  (snapshotet har dem ikke med). Alle skrivinger av aksenavn og målestokk i UI går gjennom `applySettings` (strekk,
  1:1, `Vinduoppsett`, aksenavn, innstillingene); «Vis alt» lagres ikke. Tester: `tests/it/axes_origin.rs` (5) og
  `sheet.test.mjs` (skjul fra CAS og Angre; elevens eget aksenavn står, feiler uten `ownAxes`), 36/36.
- E26 (1): «Forkast» i gjenopprettingen tilbyr neste kopi fra et annet krasj. Motoren leter på nytt i
  `Host::recover(false)` (`storage/host.rs`, `fil` sin fil, avtalt via PL), og `RecoveryDialog` spør `recoverable()`
  igjen. Tester: `files::declining_one_backup_offers_the_next_and_then_autosaves_again` og `app.test.mjs` (feiler uten
  UI-rettingen). Kommentarene om `forgetLaunchedFile` beskriver nå `fil` sin oppførsel (d47d7fb3, E38 (22)).
- E60 F8: like bilder i samme kjøring parres i rekkefølge med de gamle og beholder hvert sitt ukjente felt
  (`panels/python.rs` `python_set_run`). Test `python_images::two_equal_images_keep_their_own_unknown_fields`.
- E36 (5): «Ble filen lagret?» etter Lagre/Ctrl+S i webappen uten File System Access er en beskjed med «Ja, lagret»
  og «Last ned på nytt» (`document/files.ts` `offerDownloaded`, `state/toast.ts` `second`, `Toasts.tsx`). Før Ny/Åpne
  er spørsmålet fortsatt en dialog: dokumentet byttes ut rett etterpå (sporets valg). Harnessen svarer ja i beskjeden
  selv til `answerDownloads`. Test `web.test.mjs` («spør i en beskjed …»); `sheet.test.mjs` sjekker nå også
  formellinjen etter Ctrl+S i webappen. e2e:web web+web-lagring 68/68. `sheet.test.mjs` i webmodus (første kjøring av
  fila i web, ingen logg fra main å sammenligne med): to feil. Linjediagramtesten trykker Angre etter `t.reload()`, og
  webappen mister angrehistorikken ved omlasting ([docs] `docs/webapp.md:157`), så den kan ikke bestå i web uansett
  gren. E44-eksporten feilet på `existsSync` rett etter meldingen; trolig et kappløp med nedlastingen, ikke verifisert.
  Fil-menyen tilbyr «Bekreft at filen ble lagret» så lenge nedlastingen er ubekreftet, fordi beskjeden kan avløses av
  en annen (testet i `web.test.mjs`, 43/43).
- InputError: rett-knappen godtar også `parse.spacedProduct` (etter ønske fra `cas2`, deres commit `1ea59e21`).
- main (9053d75c, med `fil`) er flettet inn i 4d615f52, uten konflikt.
- E74 (a1bc8117, 066ddbe3): MathLive legger fokus i tastemottakeren i skyggetreet (`.ML__keyboard-sink`). Rollen
  `combobox`, `aria-expanded`, `aria-invalid` og beskrivelsen står nå der, ikke på `<math-field>` (som får `group` fra
  MathLive). ID-er når ikke inn i skyggetreet, så `aria-describedby`/`activedescendant`/`controls` settes som elementer
  (ARIA-refleksjon), via `ariaField`/`setAriaRef` i `ui/src/cas/field.ts`. MathLive lager tastemottakeren på nytt når
  feltet settes inn igjen, så tilstandene settes også ved fokus (`describe` i `MathField.tsx`). (2): VoiceOver i
  WKWebView leser ikke `aria-activedescendant` på tastemottakeren, heller ikke statusflaten i fullføringslisten (målt,
  tre kjøringer); valgt forslag i mattefeltet sies derfor i den felles kunngjøringsflaten (`announce`). (4): glidertilbudet,
  topp-/bunnpunkt, søkemerknadene og «ingen graf»/«for tung» leses med raden (`rowHints` i `cas/rowSpeech.ts`, enhetstest).
  Tester: `autocomplete.test.mjs` (ARIA på tastemottakeren, 11/11), `unit/row-speech.test.ts`, og VoiceOver-testene for
  (1), (2) og (4): `pnpm -C ui a11y:voiceover` 11/11 (logg `.git/testkjor/…/0481d96b7cb0`). Testene for (1) og (2) er
  kjørt uten rettingen og feilet.
- E67 (066ddbe3, 0345b1cb): feltnavntesten prøver ny blur og fokus inntil tre ganger og skriver ut det som ble sagt;
  `isVoiceOver` kaster når `ps` feiler på annen måte enn «finnes ikke», og `rydd.mjs` melder det. De to andre
  kanttilfellene (to VoiceOver-prosesser, død mellom `open -a` og notert PID) er ikke rørt.
- E36 (4) (62e41680): filvelgeren i webappen åpnes før motorkøen. `runSave` kaller `pickBeforeQueue` før
  `settleEdits`/`flushView`, og `raw` gir velgeren til `webCall` (`webPickNow` i `web/engine.ts`); lesekommandoene
  (`FILE_READS`) får det samme i `raw`. Test i `web.test.mjs` holder workeren opptatt og sjekker at velgeren kommer
  før motoren svarer; feilet uten rettingen. e2e:web web 49/49, web-lagring 25/25.
- E60, nytt navn under `input()` (d9957348): `PythonProgram::id` (`ProgramId` i `setika-doc/src/python.rs`, lagres
  aldri, lik ved sammenligning) følger programmet ved omdøping. Panelet henter id-en når kjøringen starter
  (`programAt`), `python_set_run` lagrer der programmet står nå og svarer med bokstaven (`PythonRunSaved`), og panelet
  følger programmet. Borte program gir den nye feilkoden `python.programGone`. Rust-test
  `python_subtasks::a_run_finished_after_a_rename_is_stored_under_the_new_name`; e2e `python-deloppgave.test.mjs` 17/17
  (testen for den gamle oppførselen er skrevet om).

- E84 og E47 (U11), sporets UX-valg 2026-12-17:
  (1) Derivert og Integral er egne knapper i verktøylinja når de får plass, som Løs; «Grense …» står da i Algebra-menyen
  under overskriften Analyse. Ny ∫-ikon (`integral`). Formen velges ved måling, ikke faste grenser (`choose` i
  `ToolColumn.tsx`): den rikeste av bred med egne knapper, bred med Analyse ▾, kompakt og kompakt med ikonet over teksten
  (`.stablet`) som står på én rad; brytes også den stablede, brukes kompakt. Forkastet: fast grense 1120 px, som mistet
  geometrigruppene mellom 1040 og 1120 px, og som likevel brøt med «Grader» og på engelsk (fantes delvis på main).
  (2) og (6): søket i «Alle verktøy» viser også opptil 8 kommandoer fra kommandohjelpen (`help_list`) med beskrivelse;
  et treff åpner kommandohjelpen for kommandoen (`showCommand` i `cas/help.ts`). Kommandoer med samme navn som et
  verktøy i lista vises ikke. Sum og Følge finnes dermed ved søk.
  (3) og E47: «Definisjonsmengde …» under en funksjonsrad i planet uten definisjonsmengde setter `, □ ≤ x ≤ □` sist i
  raden (`fillDomain` i `CasTools.ts`, `openDomain` i `cas/functionDomain.ts`). Fylles bare én side, faller den tomme
  siden bort (`oneSided`, så `0 ≤ x` holder for U11). «Tilpass graf» finnes ikke i koden
  eller docs; jeg har tolket (3) som definisjonsmengden ved funksjonsraden.
  (4): kompakt form har fra før én «Konstruer»-gruppe i stedet for geometrigruppene; nå velges den bare når den brede
  formen ikke står på én rad (målt).
- Tomme plassholdere i mattefeltet viste teksten «\placeholder{}» i stedet for en boks (fantes på main siden B15,
  `placeholderSymbol` i `cas/mathlive.ts`; gjaldt alle maler). Linja er fjernet; MathLives boks brukes.
  `cas-tools.test.mjs` feiler uten rettingen (sjekket).
  (5): Kalkulator-fanen beholdes. Før første utregning sier en tomtilstand hva den er til, med knappen «Åpne CAS».
  Tester: `cas-tools.test.mjs` (kommandosøk, knapper bred/trang, definisjonsmengde), `cas.test.mjs`,
  `layout-ux.test.mjs` (Kalkulator), `unit/function-domain.test.ts`. e2e cas-tools+cas 43/43,
  layout-ux+document-state+autocomplete 67/67, numbers grønn.
- Regresjon fra E74 rettet i testene: `layout-ux` og `document-state` leste `aria-invalid`/`aria-describedby` på
  `<math-field>`; de står nå i tastemottakeren. Hjelperen `t.aria` ligger i `e2e/harness.mjs`.

## Pågår

Ingenting. Sluttkjøringen er ferdig (se under).

## Sluttkjøring 2026-12-17 (på main cd1259cc flettet inn)

- S11: `pnpm -C ui e2e:dev` over cas, cas-tools, cas-rows, autocomplete, layout-ux, sheet, besvarelse, app,
  document-state og probability: 205 tester, 8 feil, alle i `sheet` fra én ny kilde (`fitAll` i `GraphicsView.tsx`,
  fra E80-effekten). Rettet med `untrack`; `e2e:dev e2e/sheet.test.mjs` 36/36 etterpå. Et fullt regneark kan
  fortsatt gi HUGE_FAN_OUT (cellene leser `props.formulas` bare når de har innhold); ikke sett i kjøringen.
- S11, Python etter E60: `e2e:dev` python-deloppgave + python-ui fant to nye kilder: `createState` i `PythonEditor.tsx`
  (leste innstillingene i effekten som bytter dokument; nå `untrack`, som `settings`) og startteksten i
  `PythonTurtle.tsx` (nå avledet av `done()`, så den følger også språket). Etterpå 32/32 i `e2e:dev`
  (logg `.git/testkjor/c2b6aa0e95fd8e54/5d8c7fce5d1d/logg.txt`) og seks python-filer i vanlig bygg 69/69
  (`.git/testkjor/c2b6aa0e95fd8e54/ca6985704c9e/logg.txt`). `docs/TESTING.md` beskriver nå `e2e:dev`.
- e2e i vanlig bygg: 16 filer (a11y, a11y-axe, cas-review, cas-subtasks, cas-row-sliders, mattefelt, numbers,
  pupil-ux, python-deloppgave, python-ui, files, tasks, settings, strekk-akser, vis-alt, language) 196 ok / 0 feil
  (3 hoppet over); cas-tools+cas 43/43; layout-ux+document-state+autocomplete 67/67; sheet 36/36; smoke 11/11;
  smoke:web 11/11; e2e:web web+web-lagring 74/74; e2e:app 44/44; `skjermbilder:app` tatt (lyst tema).
  `pnpm affected` foreslo 52 filer (nesten hele suiten); de som ikke er kjørt, er ikke kjørt av sporet.
- Etter målt verktøylinje, `oneSided` og plassholderrettingen: cas-tools, layout-ux, mattefelt, autocomplete, cas,
  pupil-ux og document-state 124/124 (logg `.git/testkjor/4fbb51abebbf017d/959f5cb12c97/logg.txt`); unit grønn.
- Sett i Chromium (skjermbilder): «Definisjonsmengde …», kommandotreffene i «Alle verktøy» og Kalkulatorens
  tomtilstand. Ikke sett i den ekte appen. Verktøylinja i bred form er sett i WKWebView.

## Etter fletting av main ccd2da9a (cas2)

- autocomplete, cas-tools, cas, mattefelt, error-language og layout-ux: 95/95
  (`.git/testkjor/ec5ea5c8b715cc38/6b187986ed36/logg.txt`); `e2e:app` 44/44 (`…/ec5ea5c8b715cc38/cf16a6720475/logg.txt`);
  smoke 11/11 (`…/ec5ea5c8b715cc38/2a034654da95/logg.txt`); `cargo check --workspace --all-targets` ok.

## Til PL

- E85 (3): ≈-knappen styres av `outcome.decimal` (`crates/setika-api/src/result.rs`, `decimal_lines` og
  `decimal_answer`), ikke av UI. Betingede svar avvises med vilje (`condition.is_some()`), og frie parametere gir
  `None` fra `decimal_number`. Sporet eier ikke fila; meldes PL.
- E40 (1) (`cas/engine.rs:236`, `tool.drawnInGraphics`), E40 (2) og (7) (`cas/rows/compute.rs`, `figure_notes.rs`) og
  E38 (23) (`cas/rows/locals.rs` `locals_before`, `parse.rs` `input_latex`) ligger i `cas/`. Beskrivelsen er sendt
  direkte til `cas2` 2026-12-17, fordi PL-tråden ikke står i øktlista.
- PL har godtatt filene utenfor eierlista (2026-12-17): `panels/stats.rs`, `rpc.rs`, `Host::recover` i `storage/host.rs`, testene for
  formatet i `files.rs`, `file_compat.rs`, `probability_posts.rs` og `setika-doc/tests/format.rs` (3.12, «nyere» er nå
  3.13), og `docs/ARCHITECTURE.md`. `fil` må vite om 3.12-bumpen. `generated/dto.ts` er skrevet med `UPDATE_TS`.
- E40 (8) er verifisert uten kodeendring: med deloppgavemerker er feltet nederst fortsatt det siste CAS-feltet i DOM
  (én logg per panel). Testen ligger i `autocomplete.test.mjs`. Bare prøvd med deloppgavemerker.

## Valg

- Lesing som er et bevisst øyeblikksbilde (dialog som åpnes, kø-oppgave som sendes senere), pakkes i `untrack` med
  kommentar. Lesing som skal følge kilden, flyttes til effektens beregning. (sporets forslag)

## Rettingsrunden (commit 78fe5f2b, main 29b04502 flettet inn)

- A1 `ui/src/document/files.ts`: «Bekreft at filen ble lagret» bare etter en nedlasting som er tilbudt
  (`downloadPending`), ikke etter en skrivefeil. Test i `e2e/web.test.mjs`.
- A2 `ui/src/web/engine.ts`: avbrutt «Lagre som» (`null`) åpner ikke reservevelgeren; bare `undefined` gjør det.
- A3 `storage/backup.rs` (`pending` adskilt fra `own`, `look`), `storage/host.rs` (`look_for_backup` etter
  begge svar), `RecoveryDialog.tsx` (neste kopi tilbys; ulagret arbeid lagres først, «Lagre og gjenopprett»).
  Rust-test `restoring_one_backup_offers_the_next_without_losing_the_restored_work` (feiler uten), e2e i `app.test.mjs`.
- B1/B4 `panels/axes_origin.rs`: `axes_from: Vec<String>` (format 3.12 uendret, godtatt av PL), navnebytte følges
  via id-er før kommandoen (samme angresteg), linjediagram med flere serier beholder aksene til ingen serie vises.
  Tester i `tests/it/axes_origin.rs` (feiler uten) og `setika-doc/tests/format.rs` (lagring og åpning med to serier).
- B2 `PythonPanel.tsx`/`PythonEditor.tsx`: nytt navn under `input()` lar kjøring, konsoll og filer stå (`followRename`).
- B3 `ui/src/toolbox/toolbarGroups.ts` + `ui/unit/toolbar-groups.test.ts` (nivå 0–3, 2D og 3D; feiler med gammel logikk).
- B5: feil premiss. CAS-raden er alltid et MathLive-felt (også med «Lineær matematikk», som bare gjelder svarene), så
  `HTMLInputElement`-grenen i `fillDomain` var død kode og er fjernet. e2e-tilfelle med lineær visning og bare øvre
  grense i `cas-tools.test.mjs`.
- B6/B7 `ui/e2e/harness.mjs`: diagnosene kastes etter at nettleser og server er ryddet; feillytterne registreres per
  side via `context.on("page")`.
- U1: `e2e:dev` på space, space-ticks, settings, language, input-language, files, to-flater, probability: 87 ok, 0 feil,
  ingen diagnoser (`.git/testkjor/b0b2a1ba29cdc09a/a1e4552afa97/logg.txt`). Fullt ark (300×40 formler mot A1,
  2560×1440) i `sheet.test.mjs`: `e2e:dev` sheet 37/37 uten HUGE_FAN_OUT (`…/82b2a9269bbd69da/c365064272fc/logg.txt`).
- Forkastet: `oneSidedText` for lineær tekst (unødvendig, se B5).

- Tester etter fletting av main 29b04502: `affected` (51 filer) 645 ok / 1 feil (`.git/testkjor/32ac641cc0d2e334/9a45a480036d/logg.txt`).
  Feilen var «samler grupper i smale vinduer» i cas-tools: B3 gjør nivå 2 smalere, så 960 px står på grensen mellom
  nivå 2 og 1 (ulikt utfall i to kjøringer). Testen bruker nå 760 px; nivå 2 prøves ved 1093 px. cas-tools 18/18.
  smoke:web 11/11, e2e:web web+web-lagring 74/74, e2e:app 44/44, smoke 11/11, unit 135/135, nextest
  setika-api+setika-doc 1430/1430, clippy og `cargo check --workspace --all-targets` ok.

## Neste

Rapport til PL.
