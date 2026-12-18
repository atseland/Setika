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
  - Tester: `cargo nextest run -p setika-api --test it sheet_chart` (galleriets tabell, endring på
    plass), `decimals_and_thousands_start_from_automatic`; `e2e/sheet.test.mjs` (to nye D339-tester).
  - Skjermbilder: `UI_REVIEW_SET=regneark pnpm -C ui skjermbilder:app $PWD/kjoring/skjermbilder/D339`
    (80–84).
  - Main flettet inn (D340, D344, D346): regresjonen åpnes bare fra verktøylinja; `isDataset` fjernet.
  - Kjørt etter flettingen: nextest api/geo/sheet 2085/2085, doc, clippy, check; unit 182/182;
    berørte e2e 242 ok / 0 feil (logg `.git/testkjor/5379a593b3739412/109758f3b069/logg.txt`);
    smoke 11/11; `e2e:app` 51/51.

- Rettingsrunde (review-data.md + stedfortrederens R-V/R-R²/diagramtekst), commits `a2edd449`, `84cccc31`, `23df7e09`:
  - R1/R-R²: R² er `None` («–») når y er konstant, når R² < 0 og når modellen har like mange
    parametere som punkter (`regression.rs`); modellen kan fortsatt velges. `docs/regresjon.md` Q13
    oppdatert; D147/Q13 i `beslutninger.md` må PL rette.
  - R2: `charts.rs::build` gir grunnen i rekkefølge tall → intervaller → ikke negativ → `Zero` (ny).
  - R3: `ModelFit.adjustable`; for høy grad prøves med laveste grad, og modellen står valgbar.
  - R4: histogrammets y heter alltid «Frekvenstetthet» (språkets navn); `texts_fit` avviser en fil
    med annet navn; feltet er `readonly` i UI.
  - R5: egen knapp «Automatisk antall desimaler» (Auto) i tallgruppa (agentens valg).
  - R6: galleriet åpnet med Enter fokuserer første brukbare kort når kortene kommer, bare om det er
    åpent og fokus ikke er flyttet.
  - R-V: verktøylinja på én rad (`nowrap`, 36 px knapper, Diagram og Statistikk som ikon + ▾);
    `fitTools` i `SheetPanel.tsx` måler gruppene og legger de som ikke får plass, i «⋯» fra høyre.
  - Diagramtekst: `textScale` 1.25 i regnearkets diagram.
  - Tester: `cargo nextest run -p setika-api --test it regression_view sheet_charts`;
    `e2e/sheet.test.mjs` (én rad på 680, «⋯» på 520, Auto, fokus i galleriet).
  - Kjørt: clippy rent, nextest api/geo/sheet 2088/2088, doc, contract, unit 182/182;
    regresjon+sheet+a11y-axe 91/0 (`.git/testkjor/26c54aa00bb0a65d/33e23b034567/logg.txt`);
    pupil-ux+besvarelse-pdf 32/32 (`.git/testkjor/4205ead2a34c462b/6c6d5463496e/logg.txt`);
    `e2e:app` 51/51 (`.git/testkjor/13f50d5ea4b415c6/6d630963bb88/logg.txt`).
  - Skjermbilder D338 70–74 og D339 80–84 tatt på nytt.

- F1 fra kontrollen (commit `b13944bf` + docs): «Flere/Færre desimaler» går ut fra det lagrede
  formatet (`currentDecimals` i `ui/src/sheet/decimals.ts`), og fra teksten bare når cellen er
  «Automatisk»; gjelder også når knappene er grå. Test: `ui/unit/sheet-decimals.test.ts` (tomt
  område ×2, område som starter med tekst; feiler uten rettingen). Kjørt: unit 185/185, build,
  `e2e/sheet.test.mjs` 38/38 (`.git/testkjor/7437ed0285caf5c3/5c6bfc8f8d56/logg.txt`).
  Docs: 36 px-avviket i Ikonknapp-README og `arbeidsomrader.md`; histogrammets y uten enhet i
  `docs/besvarelse.md`.

## Pågår
- Ingenting. F1 meldt til PL.

## Forkastet
- Indre rulleboks med `scroll-padding-top`: beholder to rullefelt; fjernet i stedet.
- `aria-hidden` på knappetegnene: axe sjekker den synlige teksten likevel.
- `nowrap` med 44 px knapper: linja ble bredere enn 680 px; løst med 36 px knapper og «⋯».

## Neste
- Vente på PL (kontroll og fletting).
