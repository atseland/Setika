# Spor `klikk`: D342 (T7) klikk på svar

Gren `t3/cas-answer-click-insertion`. Brief fra PL i T3-tråden.

## Ferdig
- Rust: svardelene. `crates/setika-api/src/cas/parts.rs` deler svaret slik det vises (tekst og LaTeX side om side) i flater; `ResultLine` har fått `insert` (hele svaret når motoren leser det igjen) og `parts` (`AnswerPart { latex, pick: Option<AnswerPick { text, said, kind }> }`). Delene satt sammen er alltid `value.latex`.
  - Alle steder som bytter `line.value` går nå gjennom `result::set_value`, så delene følger verdien (protocol.rs, object.rs, names.rs, compute.rs, figure_answer.rs).
  - Tester: `cargo nextest run -p setika-api -E 'test(/answer_parts::|cas::parts/)'` (15, grønne). Fasiten `tests/data/cas_rows_golden.json` skrevet på nytt (bare de nye feltene).
  - Contract: `ui/src/generated/dto.ts` regenerert.

## Pågår
- UI: flatene i `ResultLines`/`Formula` (plassholder `\text{@@partN@@}` i LaTeX som byttes med en egen `<mrow data-part>` i MathML-en; `\htmlData` overlever ikke KaTeX sin MathML).

## Forkastet
- `\htmlData`/`\htmlClass` i KaTeX: mathmlBuilder dropper attributtene (katex.mjs, `type: "html"`).
- Dele ved å lese `value.text` på nytt som uttrykk: ville vise noe annet enn det som står. Delingen går på den viste teksten og LaTeX-en.

## Funn
- [kode] MathLive 0.111.4 har ingen binding på `alt+[ArrowUp]` (bare `shift+[ArrowUp]` og `alt+ctrl+[ArrowUp]` = les opp). Må sjekkes med ekte tast i `e2e:app`.

## Neste
UI-klikk i CAS, så tastaturet, så tekstsvar, så e2e og skjermbilder.
