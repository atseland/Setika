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

## Venter (avtale med PL 2026-12-17)

- E98 (del 2): når `ytelse` er flettet, får sporet `compute.rs` og `parse.rs`: flett inn `main`, koble
  `parameter_line_answer` i `compute.rs` (grenen som ender i `in_degrees`), og la `input_view_latex` lages av
  uttrykket før `parameter_line`-omskrivingen. Så radtest i `setika-api/tests` (gap_runner viste feilen) og fjern
  `#[expect(dead_code)]`.

## Neste

- Kjør e2e-filene `pnpm -C ui affected` gir.
