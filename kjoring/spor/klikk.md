# Spor `klikk`: D342 (T7) klikk på svar

Gren `t3/cas-answer-click-insertion`. Brief fra PL i T3-tråden.

## Ferdig
- Rust: svardelene. `crates/setika-api/src/cas/parts.rs` deler svaret slik det vises (tekst og LaTeX side om side) i flater; `ResultLine` har fått `insert` (hele svaret når motoren leser det igjen) og `parts` (`AnswerPart { latex, pick: Option<AnswerPick { text, said, kind }> }`). Delene satt sammen er alltid `value.latex`.
  - Alle steder som bytter `line.value` går nå gjennom `result::set_value`, så delene følger verdien (protocol.rs, object.rs, names.rs, compute.rs, figure_answer.rs).
  - Tester: `cargo nextest run -p setika-api -E 'test(/answer_parts::|cas::parts/)'` (15, grønne). Fasiten `tests/data/cas_rows_golden.json` skrevet på nytt (bare de nye feltene).
  - Contract: `ui/src/generated/dto.ts` regenerert.

- UI: flatene i `ResultLines`/`Formula` (merker rundt den ekte LaTeX-en, `ui/src/cas/answerMarks.ts`, som blir `<mrow class="svar-flate" data-part>` i MathML-en; lange flater brytes som før, test `ui/unit/answer-marks.test.ts`), klikk og tastatur i `ui/src/cas/answerPick.ts`, CSS i `ui/src/styles/answer-pick.css`, innsetting i CAS-feltet (`keyboard.ts` `insertValue`, `CasController.insertAnswer`) og i tekstsvaret som ferdig formel (`TextAnswer.tsx`, `registerTextAnswerTarget`).
- Docs: CASrad-README (punkt «Klikk på svar»), Besvarelse-README (Tekstsvar), `docs/besvarelse.md`.
- E2e: `ui/e2e/klikk-svar.test.mjs` (4 tester: flate, hele svaret, dra, tastatur med skjermlesertekst og Esc, tekstsvar).
- Skjermbilder i den ekte appen, lyst tema: `kjoring/skjermbilder/D342/70–75` med `UI_REVIEW_SET=klikk pnpm -C ui skjermbilder:app ../kjoring/skjermbilder/D342` (settet `klikk` i `ui/e2e-app/ui-review.mjs` sjekker også at Alt+↑, ↑, →, Enter og klikk i tekstsvar virker i WKWebView).
- Resultater på siste kode (etter `git merge main`): 19 berørte e2e-filer 285 ok av 287, 0 feil, 2 hoppet over (`.git/testkjor/98ffc4f35a51ee1b/f8fb76b526fb/logg.txt`); `unit` 185/185; `smoke` 11/11 (`.git/testkjor/0b2a3fa468c05376/2a034654da95/logg.txt`); `e2e:app` 51/51 (`.git/testkjor/0b2a3fa468c05376/6d630963bb88/logg.txt`); Rust `cargo nextest run -p setika-api` grønn (Rust uendret siden).
- `ui/e2e/affected-rules.mjs`: regel for `klikk-svar`.

## Rettingsrunden (R1–R7, K-når, K-øye)
- `b0ab07dd` R1 (≈-svaret settes inn med `=` og de viste tallene), R2 (løsningen i tilfeller er flate, betingelsen glue), R3 (høyresiden av objektlikninger ut fra objekttypen, `names.rs`), K-øye (Løs-rad uten navn får `noGraph`: øyet laget en liste `L` som ikke tegnet noe). Tester i `tests/it/answer_parts.rs` og `answer_form.rs`.
- `4b1b36e9` R6 i motoren: `AnswerPick.at` (UTF-16-posisjonen i `value.text`), invarianten sjekker den.
- `524ccefb`, `0a2b2d43` (merge main): R4 (`forgetAnswerPress` i `markPress`), R5 (klikkflaten er `.result-answer`, betingelsen utenfor), R6 (`ResultLines linear`), R7 (`hold` i TextAnswer holder formelen åpen gjennom trykket), K-når (`ui/src/cas/textAccents.ts`: KaTeX deler å i a + ˚ i `<mover>`, slått sammen til ett tegn; unit `text-accents.test.ts` sjekker også at i18n og motortekstene er NFC). E2e i `klikk-svar.test.mjs`; R4, R5 og R7 er sjekket å feile uten rettingen, R6 har ingen flater uten.
- `86af7ba0`: «Definisjonsmengde …» venter på mattefeltet når radmenyen er åpnet fra svaret (raden var ikke i bruk). Feiler uten rettingen også i vanlig visning (testen «radmenyen fra svaret» i `klikk-svar.test.mjs`); ikke kjørt på `main`, så «fantes fra før» er ikke verifisert. Rører `CasTools.ts`, som ikke sto i briefen.
- `34ae1a49`: lineær visning like høy som før (`span.kode` som omslag; en `div.kode` fikk 24 px padding), «når» én gang i betingelsen i lineær visning (motorteksten er «når a ≥ 0»; den gamle `linearAnswer` viste «gjelder når når»), og merkene tåler at KaTeX slår `\text{@@e1@@}` sammen med lettlest-«eller» (unit i `answer-marks.test.ts`).
- `767b7a95`: R7 i WKWebView: verdien kom i den åpne formelen, men fokuset gikk til siden og formelen ble lukket etterpå; nå går fokuset tilbake til formelen. Bilde 78 sjekker det i den ekte appen.
- Skjermbilder 70–78 på endelig kode; 74 viser «gjelder når» riktig, 77 lineær visning, 78 åpen formel. Luften foran `=` (E127) er rettet i `1c40ef04`.
- `17e2e28c` F1: `insertAnswer` gir CAS-feltet nederst (eller raden som har tastene) direkte til `insertValue(text, into)`, ikke det globale feltet i `keyboard.ts`. E2e «etter en formel i tekstsvaret går verdien i CAS-feltet» i `klikk-svar.test.mjs` består, men feiler ikke uten rettingen: fokuset kommer fram straks både i Chromium og i WKWebView (prøvd med en egen e2e-app-test, tatt ut igjen). Rettingen fjerner avhengigheten.
- `1c40ef04` K-mellomrom (E127, luften foran `=`): `.cas-row .math-part` er inline med `nowrap`, ikke inline-block. Årsak målt i WKWebView: inline-block-delen ble 9 px bredere enn `<math>` når den har en rot (`msqrt`). Test i `e2e-app/smoke.test.mjs` med to og tre løsninger; feilet uten rettingen (`0, 9, 9, 0, 9, 0, 0, 0, 9` px). Bilde 70–76 tatt på nytt.
- Golden: 573 flater (`"kind"`) før og etter `4b1b36e9`.

## Avgjort av sporet (agentens forslag)
- Et klikk på svaret velger ikke lenger raden (før gjorde det det).
- I tekstsvaret er «raden over» for Alt+↑ siste rad med svar over i samme deloppgave; rammen vises bare mens et tekstsvar er i bruk.
- Hele svaret settes bare inn når motoren kan lese teksten igjen; tilfeller har derfor bare flater.
- Klikk på betingelsen under svaret gjør ingenting (velger heller ikke raden).

## Forkastet
- `\htmlData`/`\htmlClass` i KaTeX: mathmlBuilder dropper attributtene (katex.mjs, `type: "html"`).
- Dele ved å lese `value.text` på nytt som uttrykk: ville vise noe annet enn det som står. Delingen går på den viste teksten og LaTeX-en.
- `moveTo` i WebDriver gir ikke `:hover` i WKWebView; bilde 70 tegner rammen fra siden med samme stil.
- Flaten som én plassholder i LaTeX-en: da kunne en lang høyreside ikke brytes (funnet av advisor). Byttet til merker rundt den ekte LaTeX-en.

## Funn
- [kode] MathLive 0.111.4 har ingen binding på `alt+[ArrowUp]` (bare `shift+[ArrowUp]` og `alt+ctrl+[ArrowUp]` = les opp). Sjekket med ekte tast i den ekte appen (settet `klikk`): Alt+↑ virker.
- [kode] Fantes fra før (ikke fra grenen): i WKWebView fikk en linjebrutt formel (`math-part`) ekstra luft foran `=` (rettet i `1c40ef04`). Ringen i «når» er rettet i K-når.
- Forkastet for K-mellomrom: `form="prefix"` på minus først i en gruppe etter `=` (endret ikke bredden; målt).

## Neste
F1 og K-mellomrom ferdig og meldt til PL; `cargo clean` kjørt. Main er ikke flettet inn på nytt (PL).
