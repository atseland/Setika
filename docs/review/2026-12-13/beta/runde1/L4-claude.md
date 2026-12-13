# L4 (Claude Opus 5.5): regneark, sannsynlighet og statistikk, kalkulator og Python

Reviewer: L4-claude. Bare lesing og kjøring av motoren. Skrivefiler ligger i `/tmp/skolecas-beta-r1/L4-claude/`:
- `d*.jsonl`: CAS-saker til `gap_runner`.
- `api/`: en probe som kjører `Session` slik appen gjør (`cas_eval`, `calculate`, `sheet_set`/`sheet_cell`, `set_settings`).
- `sh/`: en probe mot `skolecas-sheet`, `skolecas-num::inference` og `skolecas-expr::format`.
- `py/`: en probe mot Pyodide i Node.

Kort sagt: fordelingene, hypotesetestene og kvartilmetoden stemmer med SciPy og norsk skolepraksis. Den alvorligste feilen er avrundingen når et tall ligger midt mellom to verdier. Med valgt antall desimaler eller gjeldende siffer gir den feil svar etter skolens regel i CAS, Kalkulator og regneark.

### L4-C-1: Valgt avrunding runder halvveisverdier ned (1/8 ≈ 0.12, 5/2 ≈ 2, 12.5 ≈ 12)
- Alvor: blokker. Etter skolens regel er svaret feil, og appen viser det likevel uten forbehold. Det treffer så snart læreren velger et antall desimaler eller gjeldende siffer i innstillingene. Halvveisverdier er vanlige: kroner og øre, gjennomsnitt av to tall, 12,5 %. Standardvalget (10 gjeldende siffer) treffes sjelden.
- Hvor: dokumentets avrunding (`DocSettings.rounding`) i CAS-rader, Kalkulator og regnearkceller. Gjelder også regnearkets eget desimalformat per celle (`fixed_text`). Alle språk.
- Gjenskaping: velg 2 desimaler i innstillingene. Regn ut `1/8` med ≈ i CAS, skriv `1/8` i Kalkulator, og skriv `0.125` i en regnearkcelle. Velg så 0 desimaler, og regn ut `5/2` og `12.5`.
- Observert (kjørt gjennom `Session`):

  | Avrunding | Inndata | Svar |
  |---|---|---|
  | 2 desimaler | CAS `1/8` (≈) | `≈ 0.12` |
  | 2 desimaler | Kalkulator `1/8` | desimalverdi `0.12` |
  | 2 desimaler | celle `0.125` og celle `=1/8` | `0.12` |
  | 2 desimaler | CAS `1.005` (≈) | `≈ 1` |
  | 0 desimaler | CAS `5/2` | `≈ 2` |
  | 0 desimaler | Kalkulator `12.5` | `≈ 12` |
  | 0 desimaler | celle `2.5` | `2` |
  | 2 gjeldende siffer | Kalkulator `12.5` | `≈ 12` |
  | 2 gjeldende siffer | celle `0.125` | `0.12` |

  Rett mot formateringsfunksjonene: `number_text(-2.5, Decimals(0))` gir `-2`, `0.0625` med 2 gjeldende siffer gir `0.062`, `2.675` gir `2.67`, og `fixed_text(0.125, 2)` gir `0.12`. `3.5` med 0 desimaler gir `4`, så regelen er «round half to even» fra Rusts `format!`.
- Forventet: halvveis rundes opp i absoluttverdi, slik det læres i skolen: `0.13`, `3`, `13`, `−3`, `0.063`, `1.01`, `2.68`. Sannsynlighetspanelet gjør det allerede riktig med et lite slingringsmonn (`probability_text`, `crates/skolecas-api/src/probability.rs:284`).
- Bevis: [kjørt] `/tmp/skolecas-beta-r1/L4-claude/api` (`Session::set_settings` med `Rounding { Decimals, 2 }` og andre valg, deretter `cas_eval`, `calculate` og `sheet_set`/`sheet_cell`) | [kjørt] `/tmp/skolecas-beta-r1/L4-claude/sh` (`number_text`, `fixed_text`) | [kode] `crates/skolecas-expr/src/format.rs:26` (`round_significant` med `{:e}`), `format.rs:66` (`number_text` med `format!("{value:.places$}")`), `format.rs:95` (`fixed_text`)
- Forslag: legg én felles avrundingsfunksjon i `skolecas-expr::format`. Den skal runde halvveis bort fra null med en liten relativ toleranse, slik `probability_text` gjør. Bruk den i `number_text`, `round_significant` og `fixed_text`, med tester for 0.125, 2.5, −2.5, 1.005, 2.675 og 12.5 (2 gjeldende siffer).
- Sikkerhet: høy. V8 i `docs/gjenstar.md` («desimalregelen i kalkulatoren») handler om eksakt verdi for videre regning, ikke om regelen for halvveisverdier.

### L4-C-2: ≈-modus i CAS gjør desimalkoeffisienter om til store brøker (regresjon og vanlige funksjoner)
- Alvor: viktig
- Hvor: CAS, modus `numeric` (≈, eller Ctrl/Cmd+Enter, `ui/src/components/CasController.ts:541`). Gjelder både regresjonskommandoer og vanlige uttrykk med desimaltall.
- Gjenskaping: skriv `RegLin({(1,2),(2,3.9),(3,6.1),(4,8)})`, `RegEkspE({(0,3),(1,5.5),(2,13),(3,22),(4,52)})` eller bare `f(x):=2.02x-0.05` i en CAS-rad, og regn ut med ≈.
- Observert:
  - `f(x) = 101*x/50 - 0.05`
  - `h(x) = 144869124200*2.718281828^(141831144400*x/200000000000)/50000000000`, med LaTeX `\frac{144869124200 \cdot 2.718281828^{\frac{141831144400 x}{200000000000}}}{50000000000}`
  - `RegPoly(…;2)` gir `403571428600*x^2/100000000000 - …`
  - `3.14159265358*x` gir `157079632700*x/50000000000`
  - `e` blir også byttet med `2.718281828`.
- Forventet: desimaltall i ≈-modus, som i eksakt modus: `f(x) = 2.02x − 0.05` og `h(x) = 2.8974·e^(0.70916x)`. Koeffisientene selv er riktige. Log-lineær tilpasning stemmer med NumPy: a = 2.89738, b = 2.03227.
- Bevis: [kjørt] `cargo run -q -p skolecas-api --example gap_runner < /tmp/skolecas-beta-r1/L4-claude/d6.jsonl` og `d7.jsonl`
- Forslag: finn steget i den numeriske veien som rasjonaliserer desimaltallene, og behold desimaltall og `e` i svar som er funksjoner. Kan overlappe med L2, men treffer regresjon direkte.
- Sikkerhet: høy for oppførselen. Rotårsaken er ikke funnet.

### L4-C-3: `Histogram` kan ikke lage histogram fra klassegrenser (grupperte data med ulik klassebredde)
- Alvor: viktig
- Hvor: CAS/algebra-kommandoen `Histogram`, og regnearkets statistikkdialog.
- Gjenskaping: `Histogram({0,10,20,50},{5,8,3})`.
- Observert:
  - Feilen `cas.notList` «Forventet et uttrykk, ikke en liste.» sier ikke hvilke former kommandoen tar.
  - Kommandoen tar bare `Histogram(liste)` eller `Histogram(liste, antall)`, med like brede klasser fra minste til største verdi og frekvens som høyde. Det står også i hjelpen.
  - Dialogen i regnearket bruker også bare like brede klasser (Sturges). Kommandoen bruker `ceil(√n)`, så de to gir ulike histogrammer for de samme dataene.
  - For heltallsdata som `{1,2,2,3,3,3,4,4,5}` blir klassegrensene 2.33 og 3.67.
- Forventet: grupperte data med gitte klassegrenser og ulik klassebredde, der høyden er frekvens delt på klassebredde, er pensum i 1P/2P/S1. Læreren må kunne lage det histogrammet.
- Bevis: [kjørt] `gap_runner < /tmp/skolecas-beta-r1/L4-claude/d8.jsonl` | [kode] `crates/skolecas-geo/src/paths.rs:115` og videre, `crates/skolecas-api/src/stats.rs:224` (Sturges), `crates/skolecas-api/src/commands_help/registry.rs:918`
- Forslag: legg til `Histogram(klassegrenser, frekvenser)` med høyde = frekvens / bredde (`skolecas_num::histogram` tar allerede egne grenser), og gi en feilmelding som viser formene.
- Sikkerhet: høy for oppførselen, middels for alvorlighetsgraden.

### L4-C-4: Fordelingskommandoer med ugyldige parametre blir stående uregnet uten feilmelding
- Alvor: mindre
- Hvor: CAS
- Gjenskaping: `Binomisk(10,1.3,3,false)`, `Binomisk(10.5,0.3,3,false)`, `Normal(0,-1,1)`, `Normal(0,0,1)`, `InversNormal(0,1,1)`, `Poisson(-1,2)`, `Hypergeometrisk(10,12,5,2,false)`, `TFordeling(0,1)`, `InversT(5,1.5)`, `Binomisk(10,0.3)`.
- Observert: status `ok`, og svaret er inndata skrevet på nytt (`Binomisk(10, 1.3, 3, false)`). Videre godtas `Binomisk(10,0.3,3,4)` (tallet 4 leses som `sann`), og `Binomisk(10,0.3,2.5,false)` gir 0 uten merknad.
- Forventet: en kort feil som «p må ligge mellom 0 og 1» eller «σ må være positiv», slik sannsynlighetspanelet gir med `FieldError`.
- Bevis: [kjørt] `gap_runner < /tmp/skolecas-beta-r1/L4-claude/d3.jsonl`
- Forslag: gi en melding når alle argumentene er tall og fordelingen avviser dem. Behold uregnet form bare når et argument er symbolsk.
- Sikkerhet: høy

### L4-C-5: `R2(punkter)` / `Forklaringsgrad(punkter)` med ett argument står uregnet uten melding
- Alvor: mindre
- Hvor: CAS
- Gjenskaping: `R2({(1,2),(2,3.9),(3,6.1),(4,8)})`.
- Observert: raden skrives tilbake uregnet med status `ok`. Med to argumenter (`R2(punkter, f)`) virker den.
- Forventet: R² for lineær modell, eller en melding om at modellen må gis. Registeret sier 1–2 argumenter (`commands.rs:1063`).
- Bevis: [kjørt] `d4.jsonl`, `d5.jsonl`
- Forslag: gi en melding, eller la enargumentsformen bruke lineær modell.
- Sikkerhet: høy

### L4-C-6: Hele kolonner (`C:C`) virker ikke i regnearkformler
- Alvor: mindre
- Hvor: regneark
- Gjenskaping: `=Sum(C:C)` i en celle.
- Observert: `#SYNTAKS` («forventet ")", fant ":"»).
- Forventet: summen av kolonnen, eller en melding som foreslår `C1:C100`. Lærere som kommer fra Excel, skriver `C:C`.
- Bevis: [kjørt] `/tmp/skolecas-beta-r1/L4-claude/api` (`sheet_set`/`sheet_cell`)
- Forslag: tolk `X:X` som det brukte området i kolonnen, eller gi en egen melding.
- Sikkerhet: høy

### L4-C-7: Andelstesten har bare normaltilnærming, og p-verdien avviker merkbart for små utvalg uten varsel
- Alvor: mindre
- Hvor: sannsynlighetspanelet, testen «z-test for en andel»
- Gjenskaping: n = 20, antall suksesser = 15, p₀ = 0.5, H₁: p > p₀.
- Observert: p = 0.0127 (z = 2.236). Varselet om lite utvalg kommer ikke, fordi n·p₀ = 10 ≥ 5.
- Forventet: den binomiske testen som brukes i S2 gir P(X ≥ 15) = 0.0207 (SciPy). Med n = 50 og 32 suksesser er tallene 0.0239 (z) mot 0.0325 (binomisk). Testen er riktig merket som z-test, og den binomiske sannsynligheten kan regnes i fordelingsdelen av panelet. Likevel vil en lærer som sjekker en S2-fasit, få et annet tall.
- Bevis: [kjørt] probe `sh` (`proportion_test`) og `scipy.stats.binom.sf` | [kode] `crates/skolecas-num/src/inference.rs` (`proportion_test`)
- Forslag: tilby eksakt binomisk test som valg, eller vis den binomiske p-verdien ved siden av.
- Sikkerhet: høy for tallene. Behovet er min vurdering.

## Kontrollert uten funn

- [kjørt] **Fordelinger mot SciPy** (34 tilfeller, `d1`/`d2.jsonl`): binomisk (også n = 1000 og 5000), hypergeometrisk, poisson (λ = 500), normal (også −8σ og −40σ), t (df = 1, 2, 2.5, 100, 200), kjikvadrat, eksponential og uniform, og alle inversene. Alt stemmer på 10 siffer.
- [kjørt] **Hypotesetester og konfidensintervall** (`skolecas-num::inference` mot `scipy.stats`): t-test (tosidig og ensidig), Welch (også df), kjikvadrat for uavhengighet og tilpasning, og z-test for forventning. Statistikk, p-verdi og intervall er like med SciPy. [kode] Intervallet er merket «(tosidig)» i grensesnittet (`probability.confidence` i `nb.json`).
- [kjørt] **Kvartilmetoden** er skolemetoden: medianen holdes utenfor halvdelene ved odde antall. `Kvartil1({1..7}) = 2`, `Kvartil3 = 6`, `Kvartil1({1..6}) = 2`, og regnearket gir det samme. [kode] Boksplott bruker samme `quartiles`.
- [kjørt] **Regresjon** i eksakt modus: RegLin, RegPoly, RegEksp/RegEkspE (log-lineær, som i skolen), RegPot, RegLog, RegLogistisk og RegSin, mot NumPy. Feilene for for få punkter og ikke-positive verdier er forståelige. At `RegPoly(liste, 2)` med komma avvises med en melding som viser semikolon, ser ut til å være bevisst (V18), og er ikke tatt med som funn.
- [kjørt] **Regneark gjennom `Session`**: `=Binomisk(10,0.3,3,sann)`, `=Normal(0,1,1.96)`, `=sann` og `=true` virker. `=sin(30)` gir 0.5 med grader valgt.
- [kjørt] **Regneark i `skolecas-sheet`**:
  - Sirkulære referanser gir `#SIRKEL` og retter seg når sirkelen brytes.
  - Feilverdiene `#DIV/0`, `#TALL`, `#NAVN?` og `#SYNTAKS` (med forslag for `1E3`) forplanter seg.
  - Fyll ned holder `$`-låser og fortsetter tallfølger.
  - Kopiering utenfor arket gir `#REF`.
  - Sletting og innsetting av rader flytter referansene riktig.
- [kode] Desimalkomma i en celle avvises med forklaring (`sheet/edit.rs:60`). Liming gjør slike tall til tekst, med varsel og en knapp som gjør dem om (`sheet_paste`, `sheet_use_points`).
- [kjørt] **Kalkulator** med standard avrunding: `1/3`, `0.1+0.2` (= 0.3), `10^20` (eksakt og `1·10^20`), `2.5*10^-9`, `sqrt(2)` og `Binomisk(…)` gir riktige eksakte svar og desimalsvar, og riktig = eller ≈.
- [kjørt] **Python i Node** (`py/probe.mjs`): `open('/etc/passwd')` gir FileNotFoundError, og rotmappen inneholder bare Pyodides minnefilsystem. Uendelig rekursjon gir RecursionError. `sys.setrecursionlimit(10**7)` med 2 millioner nivåer krasjet ikke Pyodide. (At `urllib` og `socket` gir «Host is unreachable», viser bare Node-oppførsel, ikke sandkassen i webviewen.)
- [kode] **Python-sandkassen i appen**:
  - `lockDown` sperrer `fetch` og XHR til andre opphav og fjerner WebSocket, Worker, varige lagre og `navigator.storage`.
  - CSP har `connect-src 'self' ipc: http://ipc.localhost` og ingen `unsafe-eval`, og legges også på workeren (`src-tauri/src/lib.rs:473`).
  - Stopp sender SIGINT, skriver det på nytt hvert 100. ms og starter workeren på nytt etter 2 s (`runner.ts:224`).
  - Konsollen holder maks 200 000 tegn.

## Dekket
- Fordelingskommandoene i CAS mot SciPy.
- Hypotesetestene og konfidensintervallene i `inference.rs`.
- Kvartiler, median og standardavvik i CAS og regneark.
- Regresjonskommandoene i eksakt og ≈-modus.
- `Histogram` og `Boksplott` som kommandoer, og koden bak regnearkdialogen (`stats.rs`).
- Regnearkets formler, referanser, fyll, kopier, rader, sirkler og feilverdier, både i `skolecas-sheet` og gjennom `Session`.
- Dokumentets avrunding ende til ende gjennom `Session` (CAS, Kalkulator, regneark).
- Kalkulatorens desimalsvar og tierpotens.
- Python: filsystem og rekursjon kjørt i Node. Nett og avbrudd lest i koden.

## Ikke dekket
- Sannsynlighetspanelets grensesnitt (`ProbabilityDistribution.tsx`, grafen, pilene på grensene) utover koden i `probability.rs`.
- Kalkulatorens historikk og `ans`.
- Regnearkets ytelse med mange celler, CSV-import med ulike skilletegn, og angre i regnearket.
- Python-grafikk (matplotlib, turtle) og `input()`.

## Ikke verifisert
- **Uendelige løkker og avbrudd i Python er ikke kjørt.** Stopp og SIGINT, ny SIGINT, omstart etter 2 s og en løkke som fanger `KeyboardInterrupt` er bare lest i `runner.ts`/`worker.ts`. E2e var ikke tillatt.
- Nettsperra i webviewen (`lockDown` og CSP) er bare lest. Probene i Node sier ingenting om WKWebView eller WebView2, og heller ikke om stakkgrensen der.
- L4-C-1 er kjørt gjennom `Session` med innstillingene satt i koden, ikke klikket gjennom i appens innstillingsdialog. Desimalformatet per celle er bare kjørt mot `fixed_text`.
- Rotårsaken til L4-C-2 (hvor brøkene oppstår) er ikke funnet.
- Hvordan regnearkdialogens histogram og boksplott ser ut, er bare lest i koden.
