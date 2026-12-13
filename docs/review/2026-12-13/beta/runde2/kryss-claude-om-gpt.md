# Runde 2, krysskontroll: Claude (Opus) om GPT-rapportene L1–L5

Sjekket på `main` 53b47f84 (motoren er den samme som i e0e2b101; bare rapporter er lagt til siden). Skrivefiler: `/tmp/skolecas-beta-r2/kryss-claude/` (`saker.jsonl`, `saker2.jsonl`, `svar.jsonl`, `hist.py`). CAS-funn er kjørt med `cargo run -q -p skolecas-api --example gap_runner`, fasit med `uv run --with sympy python`. Webfunnene er sjekket i koden, ikke i en nettleser.

Merk: GPT har tre funn to ganger, med ulikt alvor: L1-G-1 = L5-G-1, L1-G-2 = L5-G-3 og L1-G-3 = L5-G-2. De bør bli ett funn hver i `funn.md`.

## Blokkere og viktige funn

| ID | dom | alvor du foreslår | kort begrunnelse | bevis [kjørt]/[kode] |
|---|---|---|---|---|
| L1-G-1 / L5-G-1 | enig | blokker | Vanlig Lagre og Lagre som i webappen setter aldri `downloadUnconfirmed`; bare lagring fra spørsmålet før dokumentbytte gjør det. Appen viser «Lagret», og Ny forkaster uten spørsmål. Krever at nettleseren spør om lagringssted (ikke standard i Chrome, Edge, Firefox og Safari, men vanlig på styrte skolemaskiner) og at læreren avbryter. Datatap med falsk kvittering, så blokker etter mandatet. Samme som L1-C-03 og L5-C-2 (Claude: viktig). | [kode] `ui/src/files.ts:58-78` (`save` uten `setDownloadUnconfirmed`), `:126` (`replacing` spør bare ved `dirty`/`downloadUnconfirmed`), `ui/src/components/CloseDialog.tsx:79-95`, `ui/src/web/files.ts` `download()` (lenkeklikk, siden får aldri vite utfallet) |
| L1-G-2 / L5-G-3 | enig i feilen, uenig i alvoret | mindre | Riktig at topptekstutkastet ikke er registrert med `onUnsentEdits`. Men tapet krever at fanen lukkes innen 400 ms etter siste tastetrykk i Fag/Navn, og det som går tapt, er noen tegn i toppteksten. Ikke vanlig bruk. | [kode] `ui/src/delivery.ts:30-34,53-64` (utkast bak `SEND_MS = 400`), `ui/src/documentScope.ts:36-39`; `onUnsentEdits` brukes bare i `answers.ts:208` og `PythonPanel.tsx:172` |
| L1-G-3 / L5-G-2 | enig i feilen, uenig i blokker (L5) | viktig | Celleteksten under redigering finnes bare i signalet `editing` i `sheetEditing.ts` og er ikke registrert med `onUnsentEdits`, så `beforeunload` ser den ikke. Tapet er én celles inntasting, ikke dokumentet. Viktig, som GPT selv satte i L1. Ingen tilsvarende Claude-funn. | [kode] `ui/src/components/sheetEditing.ts:19,36-53` (ingen registrering), `ui/src/files.ts:156-159` |
| L2-G-1 | gjenskapt | blokker | `Løs(Sum(k;k,0,n-1)=10;n)` gir `n = -4 ∨ n = 5`; også `=15` gir `n = -5 ∨ n = 6`. `Løs(Sum(2^k;k,0,n-1)=30;n)` gir `n = ln(31)/ln(2)` ≈ 4.954 der ingen hele n passer. Fasit: bare 5 og 6, og `{}`. Med grense `n` virker det (`=10` gir `n = 4`). Samme feil og rotårsak som L2-C-1 (Claude: blokker), som har flere grenser (`2n`, `n+1`, `n-1`). | [kjørt] `svar.jsonl` saker `L2G1a`–`L2G1c`, `sum2`; SymPy: n(n−1)/2=10 gir −4, 5 |
| L2-G-2 | gjenskapt, uenig i alvoret | viktig | Riktig observert: `Løs(100<Sum(2k;k,1,n)<110;n)` gir intervallet (√401/2−1/2, 10), som ikke har heltall. Men svaret er sant for formelen med reell n, og koden lar ulikheter stå som intervaller med vilje (`counts::whole`: «Ulikheter (intervaller) står som de er»). Den vanlige bruken `Løs(Sum(…)>100;n)` gir `n > 9.51`, som læreren leser riktig. Ingen feil verdi vises; det mangler en tolkning til hele antall. Dobbel ulikhet uten heltall i intervallet er sjelden. | [kjørt] saker `L2G2a`, `L2G2b`, `L2G2c` (100<…<120 gir et intervall med 10), `sum1`; [kode] `crates/skolecas-cas/src/command/counts.rs:57` |
| L2-G-3 | gjenskapt, uenig i alvoret | viktig | Begge eksemplene gir falske løsninger: `x = ±1/2` og `x = ±0.9999995`, fasit `{}` (SymPy). Men naturlige varianter er riktige: `<2`, `<=1.9`, `<=1.99`, `<=1`, `abs(x-3)+abs(x+2)<=4.9`, `abs(x-0.001)+abs(x+0.001)<=0.001` gir `{}`, og `<=2` gir [−1, 1]. Feilen krever en grense innenfor ca. 10⁻⁶ av minimum, eller hele ulikheten skalert med 10⁻⁶. Samme familie som L2-C-2 (Claude: viktig), smale abs-tilfeller. | [kjørt] saker `L2G3a`–`L2G3c`, `abs1`–`abs6`; SymPy `solveset` gir EmptySet for 1.999999, 1.9 og 4.9 |
| L2-G-4 | gjenskapt | viktig | `Løs(Sum(2k;k,1,n)=110,n>0;n)` gir `cas.assumptionOneEquation`; det samme med `Solve` og `Sum(3k+1;…)=145,n>0`. Uten antakelse og med `n>=1` kommer `n = 10`; `Løs(x^2=4,x>0;x)` virker. `counts::bounded` gjør likningen til et AND-uttrykk. Innført med c5f2b071 (R-CAS), så regresjon fra grenen. Ingen Claude-funn. | [kjørt] saker `L2G4a`–`L2G4d`, `sum3`, `sum4`; [kode] `crates/skolecas-cas/src/command/counts.rs:52-55`, `command/mod.rs:418-423` |
| L2-G-5 | gjenskapt, uenig i alvoret | mindre (viktig hvis slått sammen med L2-C-5) | Riktig: `Numerisk(tan(pi/2+10^(-16)))` gir `+1.633·10^16`, fasit −1·10^16; `Numerisk(log(1+10^(-15),2)*10^(-15))` gir 0.6243, fasit 0.6931 (`log(b,x)` er log med grunntall b, sjekket med `log(2,8)` = 3). Også 10⁻¹² gir 0.69309 og `tan(pi/2+10^(-10))` gir −1.00000053·10^10. Eksemplene er konstruerte; ingen lærer skriver π/2+10⁻¹⁶. Samme rotårsak som L2-C-5 (Claude: viktig, med `tan` nær 90° og `acos` nær 1), der eksemplene er mer realistiske. | [kjørt] sak `L2G5a`, `L2G5b`, `lg`; SymPy: −1.000000000e16, 0.693147180560 |
| L2-G-6 | gjenskapt, uenig i alvoret | mindre | `NLøs(GeometriskSum(1,2,n)=2^30;n)` gir `n ≈ 30.0000000013`. Det er den riktige reelle roten log₂(2³⁰+1) (SymPy 30.0000000013436), vist med ≈, så verdien er ikke gal; feilen er at NLøs ikke gjør heltallskontrollen som `Løs` gjør (`cas.countNotWhole`). Krever summer rundt 2³⁰. Hører til L2-C-1, som også har en NLøs-variant. | [kjørt] saker `L2G6a`, `L2G6b`; SymPy |
| L3-G-1 | gjenskapt | blokker | `Sirkel((0,0),1.1)` og `f(x):=1.1-x^2` gir bare to punkter, `(±1.095445115, −0.1)`; berøringspunktet (0, 1.1) mangler. Med 1.2 kommer alle tre; med 1.3 mangler (0, 1.3) også. Fasit: x²(x²−1.2)=0 gir tre punkter. Et punkt som mangler uten melding, er et galt svar som ser riktig ut, og tangering med desimalradius er en vanlig oppgave. Samme rotårsak som L3-C-2 (Claude: viktig, `num(radius * radius)` i `circle_equation`); L3-C-2 bør løftes til blokker sammen med dette. | [kjørt] saker `L3G1a`–`L3G1c`; [kode] `crates/skolecas-geo/src/graph.rs` `circle_equation` |
| L3-G-2 | gjenskapt, uenig i alvoret | mindre | `Areal(Mangekant((0,0),(2,1)+(2,2),(0,3),(1,0)))` gir `9/2`, mens `(4,3)` gir `geo.polygonCrosses`. Mangekanten krysser seg (kant (0,3)–(1,0) skjærer (0,0)–(4,3) ved x = 0.8), så 9/2 er bare skolisseverdien. Men det krever både et beregnet hjørne skrevet inn som sum og en kryssende mangekant. Ikke vanlig bruk. | [kjørt] saker `L3G2a`, `L3G2b` |
| L3-G-3 | gjenskapt | viktig | `p:=Mangekant((0,0),(2,0),(2,2),(0,2),(0,0))` og `Areal(p)` gir «krysser seg selv», fasit 4. Regresjon fra R-GEO, og GeoGebra-vante lærere avslutter ofte med første punkt. Samme som L3-C-5; Claude satte mindre, men viktig er riktigere fordi det er en regresjon i vanlig inntasting. | [kjørt] sak `L3G3` |
| L3-G-4 | gjenskapt, uenig i alvoret | mindre | `f(x):=x^2`, `g(x):=x^2`, `Skjæring(f,g)` gir `Skjæring(x^2, x^2)` uten melding. Rotårsaken stemmer: `is_sentence` krever punktum til slutt, og `error.geo.sameGraphs` mangler punktum på alle tre språk, så meldingen slippes ikke gjennom. Ingen gal verdi vises, og like grafer er sjeldent. Samme som L3-C-8 (Claude: mindre). | [kjørt] sak `L3G4`; [kode] `crates/skolecas-expr/src/message.rs:91-92`, `crates/skolecas-api/src/cas_rows.rs:2341-2344`, `ui/src/i18n/errors/nb.json:562` |
| L4-G-01 | gjenskapt (modell av koden i Python), uenig i alvoret | mindre | Begge datasettene gir feil frekvens: `0, 999999999, 3·10⁹` gir 1,1,1 (fasit 2,0,1) og `1000000.06, .07, .09` gir 2,0,1 (fasit 1,1,1). Men det første krever en verdi 1 unna en grense på 10⁹, det andre data rundt 10⁶ med spredning 0,03. Vanlige klassedata (høyder, 0–16, 1.06–1.09) blir riktige. Ikke vanlig bruk; hører til E22/E24 (ekstreme tall). | [kjørt] `hist.py` (samme operasjoner som `histogram` og `histogram_equal_width`, ikke selve Rust-koden); [kode] `crates/skolecas-num/src/stats.rs:209-214,253-266` |
| L4-G-02 | gjenskapt | viktig | `L:={…}` med desimal og `RegEkspE(L)` i ≈-modus gir `144869124200*2.718281828^(141831144400*x/200000000000)/50000000000`; samme punkter direkte gir `2.89738248454*e^(0.709155722095*x)`. Samme som L4-C-1 (Claude: viktig). | [kjørt] sak `L4G02` |

## Mindre funn (bare uenighet)

- L4-G-03 og L4-G-04: enig, begge gjenskapt (`R2(L)` står uregnet; `Binomisk(10,p,3)` med `p:=1.3` står uregnet). L4-G-03 = L4-C-4. L4-G-04 er en del av L4-C-3 (Claude: viktig, som også dekker `Sum`, `Zip` og egne funksjoner).
- L5-G-4 (500 MiB CSV leses helt inn): bekreftet i koden (`ui/src/web/files.ts:31-35` leser `arrayBuffer()` uten størrelsessjekk), men foreslår **mindre**: en lærer velger ikke en fil på hundrevis av MiB i vanlig bruk, og minnebruken er ikke målt.

## Samme som Claude-funn

| GPT | Claude | Merknad |
|---|---|---|
| L1-G-1, L5-G-1 | L1-C-03, L5-C-2 | Claude viktig, GPT blokker; jeg foreslår blokker |
| L2-G-1, L2-G-6 | L2-C-1 | Samme rotårsak (grense som ikke er bare `n`, og NLøs) |
| L2-G-3 | L2-C-2 | Samme familie (abs-ulikhet nær grensen), ulike eksempler |
| L2-G-5 | L2-C-5 | Samme rotårsak (feilanslag nær poler) |
| L3-G-1 | L3-C-2 | Samme rotårsak (`radius * radius` i flyttall) |
| L3-G-3 | L3-C-5 | Samme feil |
| L3-G-4 | L3-C-8 | Samme feil |
| L4-G-02 | L4-C-1 | Samme feil |
| L4-G-03 | L4-C-4 | Samme feil |
| L4-G-04 | L4-C-3 | GPT-funnet er én variant av Claude-funnet |

Uten motstykke hos Claude: L1-G-2/L5-G-3, L1-G-3/L5-G-2, L2-G-2, L2-G-4, L3-G-2, L4-G-01, L5-G-4.

## Ikke verifisert

- Webfunnene (L1, L5) er bare lest i koden, ikke prøvd i en nettleser.
- L4-G-01 er kjørt i en Python-modell av Rust-koden, ikke gjennom regnearket.
- At L2-G-4 virket før R-CAS, er sluttet fra commiten som innførte `counts::bounded`, ikke kjørt på en eldre commit.
