# Spor S3 «flater» i feilrunden (D358)

Gren `t3/feil-s3`, worktree `t3-a7c03cac-e0f727d7197c136a`. Implementer: Opus 5.5, medium.

## Ferdig

| Feil | Retting | Test |
|---|---|---|
| E156 | `ui/src/shared/number.ts` (`formatNumber`, punktum som desimaltegn), brukt i Python-tiden, figurteksten, innstillingene og sendedialogen | `ui/unit/number.test.ts`, `e2e/python-ui.test.mjs` |
| E133 | Hovedfanene i `Header.tsx` har ett tabstopp (roving tabindex) | `e2e/a11y.test.mjs` |
| E128 | `SheetGrid.tsx` merker cellen `data-for-bredt`, og `sheet.css` viser `###` | `e2e/sheet.test.mjs`, skjermbilde `E128-regneark.png` |
| E154 | `CellDto.error` gir forklaringen i verktøytipset og `aria-description`; Produkt er tatt ut av regnearkhjelpen | `e2e/sheet.test.mjs`, `commands_help::tests::every_range_form_in_the_sheet_works_in_the_sheet` |
| E150 | Hjelpen viser «sann» og «usann» (`tests/hjelp.rs`, `lists.rs`) | `cargo test -p setika-api --test hjelp` |
| E125 | `python_restore` sjekker at programmet hadde bokstav ved slettingen | `python_subtasks::undo_does_not_mix_with_a_program_that_lost_its_letter_after_the_delete` |
| E109 | Regel i `ui/e2e/affected-rules.mjs` for DTO-ene | `ui/unit/affected-rules.test.mjs` |
| E122 | Ctrl+Z og Ctrl+Y virker i Besvarelse, som Angre i toppfeltet (`App.tsx`) | `e2e/besvarelse.test.mjs`; `e2e-app/pdf.test.mjs` endret |
| E123 | `typedLatex` escaper tegnene før MathLive er lastet | `ui/unit/answer-text.test.ts` |
| E124 | Luft i piksler rundt figuren (`assignments/answers.rs`, `padded`) | `it::answers::d341_the_figure_has_room_around_every_point`, skjermbilde |
| E130 | `regressionFrom` tilpasser grafikken til tallparene | `e2e/sheet.test.mjs`, skjermbilde |
| E134 | Ingen kodeendring: paletten sjekkes alt av `a11y.test.mjs` (4.5:1, 7:1 med høy kontrast); B9 er avklart i `docs/universell-utforming.md` | `e2e/a11y.test.mjs` |
| E135 | VoiceOver-testen godtar bare dialogtittelen, ikke menyvalget | `pnpm -C ui a11y:voiceover` 14 av 14 |
| T33 (2) | Musepekerteksten i regnearkdiagram bruker `valueTexts` fra motoren, som cellen | `it::sheet_charts::the_hover_text_shows_the_number_as_the_cell_does` |
| T33 (3) | `ContextMenu` legger menyen over knappen når det ikke er plass under | `e2e/cas-rows.test.mjs`, skjermbilde `T33-flere-meny.png` |

## Står igjen

- E137: trenger feilkoden `calc.documentName` (S1 eier `ui/src/i18n/errors/`). Teksten står i rapporten.
- T33 (1): (i) i forslagslisten krever ny tastaturflyt; står i `gjenstar.md`.

## Forkastede veier

- E154: Produkt i regnearket krever en ny SheetOp i `setika-expr/src/commands.rs` (S1). Hjelpen er rettet i stedet.

## Kjørt på siste kode

fmt, clippy, `cargo nextest run -p setika-api -p setika-sheet` (1649), doc-tester, `pnpm -C ui build`, `unit` (253), de 42 berørte e2e-filene (582 av 584; de to feilene er rettet og filene kjørt på nytt), `e2e:app` 53 av 53, `smoke`, `a11y:voiceover`.
`e2e/a11y.test.mjs` «leser formelen i CAS-feltet på appens språk» feilet én gang og besto alene: ustabil.

## Neste handling

Flette inn `main`, `cargo clean`, rapport til PL.
