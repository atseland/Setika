# Spor `rest` (bølge 3)

Gren `t3/fix-sheet-mode-cas-focus`. Punkter: E62 (1) regnearkets `MODE`, E98, E103, regler i `ui/e2e/affected.mjs`.

## Ferdig

- **E62 (1) `MODE` i regnearket.** `SheetOp::Mode` (`typetall`, `mode`) i `commands.rs`; `Sorted::modes` i
  `crates/setika-sheet/src/statistics.rs` med regelen fra `Typetall` i CAS; `Scope::mode` i `functions.rs`.
  Ett typetall vises som tall; flere gir `#VERDI` `cell.severalModes` (lister dem, peker på `Typetall(…)` i CAS),
  ingen gir `#VERDI` `cell.noMode`. Valget står i `docs/inntasting.md` (forslag fra sporet). Test:
  `setika-sheet::sheet mode` (feilet før: `#NAVN?`). Kjørt: clippy, nextest `setika-expr`, `setika-sheet`, `setika-api`.

## Pågår

- E98.

## Neste

- E103, `affected.mjs`.
