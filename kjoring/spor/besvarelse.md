# Spor `besvarelse` (D341/T18, D347-delen, D343-delen, Q28)

Gren: `t3/answer-preview-editor`. Ført av sporet.

## Valg (agentens, før i docs/besvarelse.md når bygget)
- Redigering i besvarelsen adresseres med oppgave-id (`source`) for det som ikke er i angreloggen
  (tekstsvar, utsnitt, vedlegg). ●/○ (angres i CAS) velger oppgaven først, så angre treffer riktig.
- Punktene radene finner leses fra radens eget svar (`output.text`, motorens tekstform) og fra
  punktobjektene raden viser; ingen ny løsning i `assignments/`. Tangent(a, f) gir (a, f(a)).
- Formler i tekstsvar lagres som `\(...\)` i teksten; `\` i vanlig tekst lagres som `\\`.
- Figuren 340×255 px i både forhåndsvisning og PDF.
- UI: TaskTabs får segmentet «Arbeid | Besvarelse» (`deliveryMode` "work"|"answers"); panelknappen,
  `answersOpen` og «Forhåndsvis PDF» fjernes. Ny `AnswerSheet` (sidekolonne + én hvit flate, alle
  oppgavene, keyed på `source`/bokstav). `DeliveryPages` brukes bare til utskriften og deler
  bladkomponentene med flaten.
- Sideinndeling: oppgave samlet, ellers deloppgave samlet, først da deling inne i deloppgaven.
- Bildeposter: `Task::images` (format 3.14), rpc `answer_add_image`/`answer_image`/`answer_delete_image`.

## Ferdig
- Utsnittet i besvarelsen (D341): `assignments/figure_points.rs` (punktene radene finner) og
  `render/view_fit.rs` (`fitted_points`, `fitted_points_stretching`; «Vis alt» urørt). Alt figuren
  viser som ikke er graf/kurve/linje teller også (trekant, histogram fra regnearket). Tester:
  `it::answers::d341_*`, b25-testene skrevet om; gamle A3-tester fjernet (regelen er erstattet).
  `cargo nextest run -p setika-api`: 1487/1487.

- 41e3112b utsnitt; f3947b88 `source` på redigeringen, alle rader med ●/○ i `delivery_view`, vedlegg per
  oppgave, `answer_view` fjernet; f6a140b1 bildeposter. Tester i `it/delivery.rs` (d341_*, d343_*, d347_*,
  q28_*), `tests/format.rs` (d341_images_*). 1548 tester grønne, contract 10/10.
- Utenfor eierlista (rapporteres): versjon 3.15 i «nyere fil»-testene `it/file_compat.rs`, `it/files.rs`,
  3.14 i `it/probability_posts.rs`; feiltekster `error.answer.tooManyImages`/`imageNotPng`.

- a10e617a: delen uten bokstav har eget tekstsvar (nøkkel ""), PLs valg Q1.
- UI-commit (se git log): besvarelsesflaten `AnswerSheet.tsx` (ett langt redigerbart ark, segmentet
  Arbeid | Besvarelse), `TextAnswer.tsx` (contenteditable med MathLive-formler, ⌘/Ctrl+M, to mellomrom,
  Esc), `AnswerParts.tsx` (rader, regneark, Python felles for arket og PDF-en), `DeliveryPages.tsx`
  (sideinndeling med `keepTogether`), `answerText.ts`, `paginate.ts`. `AnswerPanel.tsx` og
  `DeliveryPreview.tsx` slettet. Designsystemet: Besvarelse, Levering, Oppgavefaner, Knapp,
  arbeidsomrader.md. `pnpm build` grønn, `pnpm unit` 158/158, clippy og check rene.
- Utenfor eierlista (rapporteres): `AdjustFigure.tsx` (`source`-prop), `shared/shortcuts.ts` (`KEYS.math`),
  `state/choices.ts` (`answersOpen` fjernet), designsystem-README for Oppgavefaner/Knapp.

- d51e8fdf e2e `tekstsvar.test.mjs` (⌘M, to mellomrom, →, Esc, LaTeX-lagring, delen uten bokstav, tom
  besvarelse); 81f9f931 `docs/besvarelse.md` (D341-seksjonen); e76def9e e2e-filene skrevet om til flaten
  (besvarelse, besvarelse-pdf, cas-row-sliders, python-deloppgave, sheet, web, layout-ux, affected-rules,
  e2e-app/pdf, e2e-app/oppgaver); ba47fef4 sideinndeling mellom deloppgaver og redigering uten fanebytte;
  08867933 `e2e-app/tekstsvar.test.mjs` med ekte ⌘M (osascript), vinduet minimeres ikke.
- f43dd766 skjermbilder `kjoring/skjermbilder/D341/` (7 bilder, `UI_REVIEW_SET=besvarelse`) og
  `avvik.md`; 84496aac én pil, formler i tekststørrelse, MathLive-menyer skjult, vedlegg er ikke tom.
- 786e8144 `git merge main` (konflikter i `it/python_subtasks.rs` og `ui-review.mjs`); format fortsatt 3.14.
  Etterpå: e2e for autoforslag rettet (D344 K1 på main ga ikke lenger `x + 1` navnet f).
- Etter fletting: nextest setika-api+setika-doc 1558/1558, doc-tester, contract 10/10 (uendret
  generert), clippy, build, unit 164/164, e2e:files (38 filer fra `affected`) 444 ok, 4 hoppet over, 1 feil
  (autoforslag, rettet og kjørt alene 12/12), smoke 11/11, smoke:web 11/11, e2e:web 77/78 (web-lagring «tilbyr ikke en fane uten ulagrede
  endringer» ustabil under last, 27/27 alene; feilet også 15.12 i andre worktrees), e2e:app 51/51. Skjermbildene tatt på nytt
  etter flettingen: uendret.
- Ikke verifisert: `pageImages.ts` (SEB) tegner de nye elementene. Den legger hele siden i en SVG
  (`foreignObject`) med fonter og bilder; e2e:web for SEB teller sidene, men ser ikke på innholdet.

- Rettingsrunden (PL): R1–R6 (commits «rettingsrunde R1–R6», R1-test), U1–U4, U5 og G1 (e5d85cdc), G2 og
  skjermbildene `d341-a-etter`, `d341-b-etter`, `d341-regneark-etter` (b72215e5), clippy. `main` flettet inn
  på nytt (format fortsatt 3.14). Tester: it::delivery d341_an_image_without_a_letter_stands_once,
  d341_equal_images_are_separate_posts_also_after_opening, d341_renaming_onto_a_letter_with_images_*,
  d341_an_image_is_refused_when_the_file_would_be_too_large; it::answers d341_the_figure_has_room_*,
  d341_the_figure_frames_* (R2); e2e tekstsvar (Esc på tom formel, klikk i teksten, tegn rett etter
  Ctrl+M) og besvarelse-pdf (bred formel). U3-testen består også uten rettingen (MathLive er lastet av
  CAS); den står som vakt.
- Utenfor eierlista i runden: `components/sheet/SheetChart.tsx` (`textScale`), `e2e/web-lagring.test.mjs`
  (tidspunktet tas i siden).
- Etter fletting: nextest 1563/1563, doc-tester, contract 10/10, clippy, check, build, unit 164/164,
  e2e:files (8 filer) 146/146, e2e:web (3 filer) 78/78, e2e:app 51/51, smoke 11/11.

- Regresjon fra U3 (Astra-kontrollen): gikk eleven ut av en formel før MathLive var lastet, fjernet
  `closeFormula` den selv om den fantes fra før, og tegnene ventet forgjeves. Nå står en formel som fantes,
  tegnene legges til LaTeX-en, og bare en ny, tom formel tas bort; åpnes en annen formel mens en venter,
  lukkes den ventende først. Test i `e2e/tekstsvar.test.mjs` (klikk, tegn og fokus ut i samme oppgave i
  siden) feilet uten rettingen («Svaret er .»). build, unit 164/164, tekstsvar 10/10.

## Pågår
- Ingenting. Rapport til PL.

## Forkastet
- Eksponere motorverdien fra `cas/rows/memo.rs` (motor eier) for Løs-punktene: unødvendig, svarteksten
  kan leses av parseren.

## Neste
- Svar fra PL.
