# Spor `klikk`: D342 (T7) klikk på svar

Gren `t3/cas-answer-click-insertion`. Brief fra PL i T3-tråden.

## Ferdig
- Rust: svardelene. `crates/setika-api/src/cas/parts.rs` deler svaret slik det vises (tekst og LaTeX side om side) i flater; `ResultLine` har fått `insert` (hele svaret når motoren leser det igjen) og `parts` (`AnswerPart { latex, pick: Option<AnswerPick { text, said, kind }> }`). Delene satt sammen er alltid `value.latex`.
  - Alle steder som bytter `line.value` går nå gjennom `result::set_value`, så delene følger verdien (protocol.rs, object.rs, names.rs, compute.rs, figure_answer.rs).
  - Tester: `cargo nextest run -p setika-api -E 'test(/answer_parts::|cas::parts/)'` (15, grønne). Fasiten `tests/data/cas_rows_golden.json` skrevet på nytt (bare de nye feltene).
  - Contract: `ui/src/generated/dto.ts` regenerert.

- UI: flatene i `ResultLines`/`Formula` (plassholder `\text{@@partN@@}` som byttes med `<mrow class="svar-flate" data-part>` i MathML-en), klikk og tastatur i `ui/src/cas/answerPick.ts`, CSS i `ui/src/styles/answer-pick.css`, innsetting i CAS-feltet (`keyboard.ts` `insertValue`, `CasController.insertAnswer`) og i tekstsvaret som ferdig formel (`TextAnswer.tsx`, `registerTextAnswerTarget`).
- Docs: CASrad-README (punkt «Klikk på svar»), Besvarelse-README (Tekstsvar), `docs/besvarelse.md`.
- E2e: `ui/e2e/klikk-svar.test.mjs` (4 tester: flate, hele svaret, dra, tastatur med skjermlesertekst og Esc, tekstsvar).
- Skjermbilder i den ekte appen, lyst tema: `kjoring/skjermbilder/D342/70–75` med `UI_REVIEW_SET=klikk pnpm -C ui skjermbilder:app ../kjoring/skjermbilder/D342` (settet `klikk` i `ui/e2e-app/ui-review.mjs` sjekker også at Alt+↑, ↑, →, Enter og klikk i tekstsvar virker i WKWebView).
- Resultater: 19 berørte e2e-filer 285/285 bestått (2 hoppet over), logg `.git/testkjor/0b2f5ba844ee1a76/f8fb76b526fb/logg.txt`; etter CSS-endringen klikk-svar, tekstsvar, cas-rows, besvarelse 49/49 (`.git/testkjor/0ccb9f67c9a95529/2b4534d3bcf9/logg.txt`); `smoke` 11/11; `e2e:app` 51/51.

## Avgjort av sporet (agentens forslag)
- Et klikk på svaret velger ikke lenger raden (før gjorde det det).
- I tekstsvaret er «raden over» for Alt+↑ siste rad med svar over i samme deloppgave; rammen vises bare mens et tekstsvar er i bruk.
- Tilfeller (`\begin{cases}`) deles ikke i flater; hele svaret settes bare inn når motoren kan lese teksten igjen.

## Forkastet
- `\htmlData`/`\htmlClass` i KaTeX: mathmlBuilder dropper attributtene (katex.mjs, `type: "html"`).
- Dele ved å lese `value.text` på nytt som uttrykk: ville vise noe annet enn det som står. Delingen går på den viste teksten og LaTeX-en.
- `moveTo` i WebDriver gir ikke `:hover` i WKWebView; bilde 70 tegner rammen fra siden med samme stil.

## Funn
- [kode] MathLive 0.111.4 har ingen binding på `alt+[ArrowUp]` (bare `shift+[ArrowUp]` og `alt+ctrl+[ArrowUp]` = les opp). Sjekket med ekte tast i den ekte appen (settet `klikk`): Alt+↑ virker.
- [kode] Fantes fra før (ikke fra grenen): i WKWebView står ringen i «når» (`\text{gjelder når}`) løsrevet, og en linjebrutt formel (`math-part`) får ekstra luft foran `=`. Bilde 74 er byte-likt med og uten flatene.

## Neste
Melde til PL, `cargo clean`.
