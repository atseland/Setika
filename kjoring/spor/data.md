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

- **D339 (T24, T25)** (commits 3eb46b7e … se `git log`; siste under «Commits»):
  - Motor: `crates/setika-api/src/panels/sheet.rs` og `sheet/charts.rs`: rpc `sheet_chart_gallery`
    (kort per type med forhåndsvisning eller grunn `ChartUnfit`), `fit()` er én regel for galleriet
    og innsettingen, `ChartArgs` med delvise felt (endring på plass via `index`), `x_unit`/`y_unit`
    og `ChartHeaders` fjernet. `commands.rs`: `sheet_chart_headers` byttet med `sheet_chart_gallery`
    (PL spurt; ikke svart da dette ble skrevet).
  - UI: `SheetTools.tsx` (grupper: fet/justering, prosent/desimaler/tusenskille, kantlinjer/fyll),
    `ChartGallery.tsx` (ny), `ChartFrame.tsx` (ny; tittel og akser redigeres på diagrammet, ⋯-meny),
    `SheetPanel.tsx` («Fil ▾», fx, «Diagram ▾», «Statistikk»). `ChartSend.tsx` og formatlinja fjernet.
    Tegnene på knappene står i `data-glyph` og tegnes med CSS (axe label-content-name-mismatch).
    Verktøylinja brytes over to rader i et smalt panel; galleriet står under linja.
  - Tester: `cargo nextest run -p setika-api --test it sheet_chart` (galleriets tabell, endring på
    plass), `decimals_and_thousands_start_from_automatic`; `e2e/sheet.test.mjs` (to nye D339-tester).
  - Skjermbilder: `UI_REVIEW_SET=regneark pnpm -C ui skjermbilder:app $PWD/kjoring/skjermbilder/D339`
    (80–84).
  - Main flettet inn (D340, D344, D346): regresjonen åpnes bare fra verktøylinja; `isDataset` fjernet.
  - Kjørt etter flettingen: nextest api/geo/sheet 2085/2085, doc, clippy, check; unit 182/182;
    berørte e2e 242 ok / 0 feil (logg `.git/testkjor/5379a593b3739412/109758f3b069/logg.txt`);
    smoke 11/11; `e2e:app` 51/51.

## Pågår
- Ingenting. D339 meldt til PL.

## Forkastet
- Indre rulleboks med `scroll-padding-top`: beholder to rullefelt; fjernet i stedet.
- `aria-hidden` på knappetegnene: axe sjekker den synlige teksten likevel.
- `nowrap` på verktøylinja: linja ble bredere enn panelet og galleriet ble klippet.

## Neste
- Svar fra PL på `commands.rs`; rettingsrunde etter review.
