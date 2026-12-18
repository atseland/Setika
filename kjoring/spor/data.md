# Spor `data` (langkjøringen 2026-12-18)

Punkter: D338 (T20) med T37, deretter D339 (T24, T25). Gren: `t3/regression-spreadsheet-ui`.

## Ferdig
- **D338 + T37** (commit følger under «Commits»):
  - Motor: `crates/setika-api/src/panels/regression.rs`: fast rekkefølge (`MODEL_KINDS`, enum i samme
    rekkefølge, så `REGRESSION_MODELS` følger), R² `None` når alle y er like eller ulike punkter ≤
    konstanter (`constants`, `distinct_points`), `ModelFit.expression` fra `cas::engine::answer`.
  - UI: `ui/src/components/sheet/ModelPicker.tsx` (ny listbox), `RegressionPanel.tsx` i tre steg,
    `ui/src/styles/regression.css` skrevet om, tekster `regression.step*`, `pasteHint`, `fit`,
    `apply` = «Velg denne modellen»; fjernet `regression.models`, `regression.r2Undefined`.
  - T37: årsak den indre rulleboksen (`max-height: 40vh`) med klebende `th`; tabellen ruller nå med panelet.
  - Tester: `cargo nextest run -p setika-api --test it regression_view` (nye:
    `the_choice_has_a_fixed_order_and_reasons`, `r_squared_is_none_when_it_says_nothing`,
    `choosing_gives_the_function_that_was_shown`); `pnpm -C ui e2e:files e2e/regresjon.test.mjs`
    13/13 grønn (nye: modellvalget, T37).
  - Skjermbilder: `UI_REVIEW_SET=regresjon pnpm -C ui skjermbilder:app $PWD/kjoring/skjermbilder/D338`.
  - Docs: `docs/regresjon.md` («Tre steg»), README Regresjonstabell, ARCHITECTURE, arbeidsomrader.

  - Commits: e2be6504 (D338), skjermbilder etter ikonfiks, main flettet inn. Meldt til PL.
  - Kjørt: berørte e2e (a11y-axe, a11y, autocomplete, error-language, language, regresjon, sheet)
    138 ok / 0 feil; `e2e:app` 51/51; clippy, nextest setika-api 1516/1516, unit 166/166, build.

## Pågår
- D339.

## Forkastet
- Indre rulleboks med `scroll-padding-top`: beholder to rullefelt; fjernet i stedet.

## Neste
- D339: kartlegg SheetPanel/SheetTools/SheetChart, bygg verktøylinja og galleriet.
