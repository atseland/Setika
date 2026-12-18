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

## Pågår
- Feller som gjenstår: ⌘M mot minimize i ekte app med ekte tast (osascript); `pageImages.ts` (SEB).

## Forkastet
- Eksponere motorverdien fra `cas/rows/memo.rs` (motor eier) for Løs-punktene: unødvendig, svarteksten
  kan leses av parseren.

## Neste
- docs/besvarelse.md; e2e-filene (besvarelse, besvarelse-pdf, cas-row-sliders, python-deloppgave, sheet,
  web, layout-ux, e2e-app/pdf, e2e-app/oppgaver, ui-review.mjs, affected-rules.mjs) + nye e2e for
  redigering, ⌘M og PDF; e2e:app; skjermbilder D341; merge main; rapport.
