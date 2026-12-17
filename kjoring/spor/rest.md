# Spor `rest` (bølge 3)

Gren `t3/fix-sheet-mode-cas-focus`. Punkter: E62 (1) regnearkets `MODE`, E98, E103, regler i `ui/e2e/affected.mjs`.

## Ferdig

- **E62 (1) `MODE` i regnearket.** `SheetOp::Mode` (`typetall`, `mode`) i `commands.rs`; `Sorted::modes` i
  `crates/setika-sheet/src/statistics.rs` med regelen fra `Typetall` i CAS; `Scope::mode` i `functions.rs`.
  Ett typetall vises som tall; flere gir `#VERDI` `cell.severalModes` (lister dem, peker på `Typetall(…)` i CAS),
  ingen gir `#VERDI` `cell.noMode`. Valget står i `docs/inntasting.md` (forslag fra sporet). Test:
  `setika-sheet::sheet mode` (feilet før: `#NAVN?`). Kjørt: clippy, nextest `setika-expr`, `setika-sheet`, `setika-api`.

- **E103 fokus.** `claimFocus` i `ui/src/components/cas/CasController.ts`: inntastingen (`#cas-ny`) får fokus ved
  oppstart og når `documentEpoch` endres (Ny, Åpne); ellers bare når ingenting har fokus. Ikke fra en åpen
  dialog eller meny. Årsak [kode]: bare lagrede rader hadde `autofocus`, komponisten aldri. Sifrene 1–6 velger
  fortsatt verktøy når fokus står i grafikken (bevisst snarvei, testet i `cas-tools`); de traff bare fordi
  ingenting hadde fokus. Test: `ui/e2e/oppstart-fokus.test.mjs` (feilet før: «ventet forgjeves på fokus»).
- **affected.** `ui/e2e/affected-rules.mjs`: `APP_PATHS`/`appRun` (skriver `pnpm -C ui e2e:app` for `src-tauri/`,
  `ui/e2e-app/`, `setika-cas|expr|num/src`, `setika-api/src/cas/`, `solve_note.rs`, `result.rs`, `format.rs`,
  meldingene i `i18n`, 3D), `APP_ELSEWHERE` (Linux/Windows-skriptene), `RUST_ONLY` (Rust-tester gir ingen e2e),
  regel for `solve_note.rs` og `oppstart-fokus`. Test: `ui/unit/affected-rules.test.mjs`.
- **E98 (del 1).** `parameter_line_answer` og `parameter_form` i `figure_answer.rs` med enhetstester
  (`figure_answer::tests`). Årsak [kode]: `rows/parse.rs:115` skriver raden om til `Linje(…)`; med en ukjent blir
  det ikke noe objekt, så `names.rs` ikke viser parameterformen.

## Rettingsrunde etter Astra-review av 6b68b54f (ferdig)

- **R1 Typetall.** Én regel for CAS og regneark: `setika_num::same_value` og `mode_groups`
  (`crates/setika-num/src/stats.rs`). `lists.rs` bruker dem (`same` og kroppen i `mode`, PLs avtale), og
  `Scope::mode` i `setika-sheet/src/functions.rs` samler tallene i rekkefølge (`in_order`) uten sortering.
  `Sorted::modes` (med `approx`) er fjernet. Test i `setika-sheet::sheet mode`: 10^12-tilfellet gir `cell.noMode`
  (feilet før: `Number(2.0)`), og et tilfelle med tre parvis nesten like tall. CAS-testene i `lists_vectors.rs` er
  uendret og grønne. Commit 6757f69d.
- **R2 fokus.** `claimFocus` gir opp når eleven trykker eller tabber mens MathLive lastes (oppstart, Ny, Åpne).
  Test i `oppstart-fokus.test.mjs` (feilet før). Commit 03c80b4e.
- **R3 affected.** `APP_PATHS` dekker `setika-geo/src/`, `setika-api/src/commands.rs` og `object.rs`;
  enhetstesten utvidet. Commit 01158c53.
- Kjørt etter fletting av main (2e72dd3f): fmt, clippy, nextest `setika-num setika-sheet setika-geo` (651 ok) og
  `setika-api` (1391 ok), doc-tester; e2e `sheet lists-vectors oppstart-fokus numbers` 57/57
  (`.git/testkjor/277bdbe973bb6288/6f1875aab173/`), smoke 11/11, `e2e:app` 45/45
  (`.git/testkjor/277bdbe973bb6288/cf16a6720475/`).

## Venter (avtale med PL 2026-12-17)

- E98 (del 2): når `ytelse` er flettet, får sporet `compute.rs` og `parse.rs`: flett inn `main`, koble
  `parameter_line_answer` i `compute.rs` (grenen som ender i `in_degrees`), og la `input_view_latex` lages av
  uttrykket før `parameter_line`-omskrivingen. Så radtest i `setika-api/tests` (gap_runner viste feilen) og fjern
  `#[expect(dead_code)]`.

## Kjørt på siste kode (etter fletting av main 42e404e8)

- fmt, clippy, `cargo check --workspace --all-targets`, nextest `setika-expr setika-sheet setika-api` (1594 ok),
  doc-tester, `pnpm -C ui unit` (137 ok), `pnpm -C ui build`.
- E2e: de 15 filene `affected` ga, pluss `a11y`, `layout-ux`, `cas-tools`, `app`: 259/261 før testene ble rettet;
  `a11y` og `layout-ux` på nytt: 58/58 (logg `.git/testkjor/d365170fee600408/`). `oppstart-fokus` på skrivebord
  og i webappen ok. `pnpm -C ui smoke` 11/11. `pnpm -C ui e2e:app` 45/45 (logg `.git/testkjor/22f5cc16eeed9e8d/cf16a6720475/`).
- Testene `a11y` (hopplenken) og `layout-ux` (skjermtastaturet etter omlasting) beskrev oppførselen E103 endrer, og
  er rettet: fokus står i inntastingen ved oppstart, hopplenken er fortsatt første stopp i tab-rekkefølgen.

## Neste

- E98 del 2 når PL sier fra (se «Venter»). `cargo clean` er kjørt.
