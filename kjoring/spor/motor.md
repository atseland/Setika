# Spor `motor` (langkjøringen 2026-12-18)

Gren: `t3/setika-motor-answer-logic`. Punkter i rekkefølge: T38, T35, T36, T34, D345, D344 K1.

## Ferdig
- **T38** minustegn foran brøken: `fraction`/`without_minus` i `crates/setika-expr/src/latex.rs`
  (test `latex::tests::minus_before_fraction`); fasiten `cas_rows_golden.json` skrevet på nytt
  (bare LaTeX endret: `\frac{-1}{3}` → `-\frac{1}{3}` o.l.). C3 (definisjon som skrevet) kommer med H1 i D345.

## Pågår
- T35

## Avtaler med PL
- T35-hashen skrives her straks den finnes (sporet `flate` trenger den).

## Forkastede veier

## Neste handling
- T35: `t(x):=Tangent(4,f)`.
