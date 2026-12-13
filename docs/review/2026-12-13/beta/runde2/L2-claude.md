# L2 CAS-matematikk, runde 2 (Claude)

Grunnlag: `main` på 3022a5ca. Numrene L2-C-1 osv. er denne rapportens egne. Funn fra runde 1 omtales som «runde 1: L2-C-n». Alt er kjørt med `target/debug/examples/gap_runner` (én ny økt per sak) gjennom et lite skript i `/tmp/skolecas-beta-r2/L2-claude/run.py`. Inndatafilene ligger samme sted (`a*.txt`, `s*.txt`, `d*.txt`, `u*.txt`, `b*.txt`). Fasit er regnet med SymPy (`uv run --with sympy`). Hvert funn er merket «regresjon fra grenen» (R-CAS innførte det) eller «fantes på main» (rettingen dekker det ikke).

Gjenskaping, eksempel:

```
echo '{"id":"x","rows":[{"input":"Løs(Sum(k; k, 1, 2n) = 55; n)"}]}' | cargo run -q -p skolecas-api --example gap_runner
```

### L2-C-1: Antall ledd: summer med `2n`, `n + 1` eller `n − 1` som grense gir fortsatt negative og ikke-hele løsninger
- Alvor: blokker (samme feil som runde 1: L2-C-1, som ble avgjort som blokker; se merknaden under)
- Hvor: CAS, `Løs` og `NLøs`, alle språk
- Gjenskaping:
  - `Løs(Sum(k; k, 1, 2n) = 55; n)`
  - `Løs(Sum(2k; k, 1, 2n) = 110; n)`
  - `Løs(Sum(k; k, 1, 3n) = 45; n)`
  - `Løs(Sum(2k-1; k, 1, n+1) = 36; n)`
  - `Løs(AritmetiskSum(1, 2, 2n) = 100)`
  - `Løs(AritmetiskSum(3, 4, n-1) = 210)`
  - `Løs(AritmetiskLedd(3, 4, 2n) = 43)`
  - `NLøs(Sum(k; k, 1, 2n) = 55; n)`
- Observert, i samme rekkefølge:
  - `n = -11/2 ∨ n = 5`
  - `n = -11/2 ∨ n = 5`
  - `n = -10/3 ∨ n = 3`
  - `n = -7 ∨ n = 5`
  - `n = -5 ∨ n = 5`
  - `n = -19/2 ∨ n = 11`
  - `n = 11/2`: ett svar som ser ut som en løsning
  - `≈ n = -5.5 ∨ n = 5`
- Forventet:
  - De fem første radene skal bare gi den hele, ikke-negative løsningen: `n = 5`, `n = 5`, `n = 3`, `n = 5` og `n = 5`.
  - `AritmetiskSum(3, 4, n-1) = 210` skal gi `n = 11`.
  - `AritmetiskLedd(3, 4, 2n) = 43` har ingen løsning, fordi 2n = 11. Den skal gi `cas.countNotWhole`.
  - SymPy: `solve(Eq(summation(k,(k,1,2*n)),55),n)` gir `[-11/2, 5]`. Bare 5 gir et helt antall ledd, og `solve(Eq(3+4*(2n-1),43),n)` gir `[11/2]`.
- Bevis:
  - [kjørt] `s1.txt` og `s2.txt`.
  - [kode] Grensen leses bare når den er en bokstav alene: `crates/skolecas-cas/src/command/counts.rs:25` (`Expr::Symbol(n)` som øvre grense i `Sum`) og `:39` (`[_, _, Expr::Symbol(n)]` i skolehjelperne). Med `2n` eller `n+1` blir det ingen kontroll.
  - [docs] `crates/skolecas-cas/LIMITATIONS.md:28` lover at «et antall ledd må være et helt tall som ikke er mindre enn startverdien», og gjør bare unntak for likningssystemer. `:225` sier at antallet kontrolleres når `Sum(…)` står skrevet i `Løs`- eller `NLøs`-raden. Det gjør det her. Tilfellet er altså ikke en kjent begrensning, og det står ikke i E33.
- Merknad om alvor: `AritmetiskLedd(3, 4, 2n) = 43` gir ett svar som ser riktig ut. «Summen av de 2n første leddene» er en vanlig formulering i R2 og S2. `GeometriskSum(2, 3, n+1)` og `GeometriskSum(2, 3, 2n)` ga riktige svar, fordi eksponentlikningen bare har én reell rot.
- Forslag: les grensen som et lineært uttrykk `a·n + b`, og krev at `a·n + b` er et helt tall som er minst `nedre − 1`, og at `n` er helt. Et alternativ er å gi `cas.countWithParameters` når grensen ikke er en bokstav alene.
- Status: fantes på main (rettingen dekker bare grense = bokstav).
- Sikkerhet: høy

### L2-C-2: Abs-ulikhet med et smalt nullintervall gir bare endepunktene, eller tar med det indre i `>`
- Alvor: viktig
- Hvor: CAS, `Løs` med ulikhet, alle språk
- Gjenskaping:
  - `Løs(abs(x-100)+abs(x-100.001)<=0.001)`
  - `Løs(abs(x-100)+abs(x-100.001)<=1/1000)`
  - `Løs(abs(x-2.5)+abs(x-2.5001)<=0.0001)`
  - `Løs(abs(x-10^6)+abs(x-10^6-1/100)<=1/100)`
  - `Løs(abs(x-1)+abs(x-1-10^-9)<=10^-9)`
  - `Løs(abs(x-1)+abs(x-1-10^-9)>10^-9)`
- Observert:
  - Den første raden gir `x = 100 ∨ x = 100.001`, og det samme gir varianten med 1/1000.
  - `x = 2.5 ∨ x = 2.5001`.
  - `x = 1000000 ∨ x = 100000001/100`.
  - `x = 1 ∨ x = 1000000001/1000000000`.
  - Den siste raden gir `{x < 1, 1 < x < 1000000001/1000000000, x > 1000000001/1000000000}`.
  - Det samme mønsteret med 1000 og 1000.01 og med 10^10 og 10^10 + 1 gir riktig intervall, og det gjør også 0.1 og 0.2.
- Forventet:
  - De lukkede intervallene `[100, 100.001]`, `[2.5, 2.5001]`, `[10^6, 10^6 + 1/100]` og `[1, 1 + 10^-9]`.
  - For `>`: `x < 1 ∨ x > 1 + 10^-9`. Det indre er ikke en løsning, fordi summen er nøyaktig 10^-9 der.
  - SymPy `reduce_inequalities(Abs(x-100)+Abs(x-Rational(100001,1000))<=Rational(1,1000),x)` gir `(100 <= x) & (x <= 100001/1000)`.
- Bevis:
  - [kjørt] `a2.txt` og `a3.txt`.
  - [kode] `crates/skolecas-cas/src/inequality.rs:418`. Nær likhet avgjøres eksakt bare når `|p − q| ≤ 1e-12·max(|p|, |q|)`. Sidene er omtrent 0.001, men avrundingsfeilen i `|x − 100| + |x − 100.001|` følger størrelsen til x (omtrent 1e-14 absolutt). Den relative feilen blir dermed omtrent 1e-11, så flyttallene avgjør, og alle prøvepunktene får samme gale svar.
  - [docs, ikke kjørt på eldre commit] Før R-CAS ga slike ulikheter en feilmelding (runde 1: L2-C-13 i `runde1/funn.md`). Nå gir den nye stykkevise veien (`piecewise_zeros`, `:189`) et svar som ser riktig ut.
  - Årsaken er en hypotese ut fra koden. 1000 og 1000.01 har samme forhold mellom leddene og sidene, men går gjennom, trolig fordi avrundingsstøyen der tilfeldigvis gir et prøvepunkt på hver side.
- Merknad om alvor: et galt svar som vises som riktig, fra grenen, oppfyller ordlyden for blokker. Jeg setter viktig bare fordi inndataene er uvanlige: to knekkpunkter som ligger mye tettere enn størrelsen på x. En vanlig skoleoppgave som `|x − 1| + |x + 1| ≤ 2` er riktig. Orkestratoren kan heve alvoret etter samme regel som i runde 1.
- Forslag: mål toleransen mot størrelsen på leddene (eller på x) i stedet for mot verdien av sidene. Et alternativ er å merke intervallene der `piecewise_zeros` fant `roots.all`, og avgjøre dem eksakt.
- Status: regresjon fra grenen (før kom en feilmelding, nå et galt svar)
- Sikkerhet: høy for observasjonen, middels for årsaken

### L2-C-3: ≈-knappen (numerisk modus) viser heltall mellom 10^10 og 10^15 med oppdiktede nuller
- Alvor: viktig
- Hvor: CAS i numerisk modus (≈), alle språk
- Gjenskaping: velg numerisk modus og regn ut `2^35`, `15^10`, `2^40`, `37!/30!`, `sqrt(2)*10^11` og `12345678901`.
- Observert:
  - `≈ 34359738370`, `≈ 576650390600`, `≈ 1099511628000`, `≈ 51889178880` (dette er riktig), `≈ 141421356200` og `≈ 12345678900`.
  - Til sammenlikning gir `Numerisk(2^40)` i eksakt modus `1.099511628·10^12`, slik rettingen av runde 1: L2-C-2 lover.
  - `Numerisk(Numerisk(2^40))` gir `= 1099511628000`, og rad 1 `Numerisk(2^40)`, rad 2 `$1` gir det samme.
- Forventet:
  - `2^35 = 34359738368`, `15^10 = 576650390625` og `2^40 = 1099511627776` (SymPy).
  - Enten hele heltallet, eller standardform som i `Numerisk(…)`. Nullene på slutten ser ut som eksakte sifre. Det er akkurat det L2-C-2 skulle rette, og ≈-knappen er den vanligste veien til et desimalsvar.
- Bevis:
  - [kjørt] `d1.txt`, `d2.txt` og `d3.txt`.
  - [kode] `crates/skolecas-cas/src/numeric.rs:403–405` (standardform når `rounded_away` eller ≥ 10^15). Testen `large_decimals_use_standard_form` (`crates/skolecas-cas/tests/beta_r1.rs:158`) prøver bare `Numerisk(…)` i eksakt modus.
  - Sannsynlig årsak, [kjørt] med `Numerisk(Numerisk(2^40))` i `d4.txt`: `rounded_away` (`numeric.rs:403`) sammenlikner bare med tallet i dette kallet. Får `decimal_expr` en verdi som allerede er avrundet til 10 siffer, endrer ikke avrundingen noe, og 1099511628000 skrives som heltall. Numerisk modus og radreferanser runder trolig to ganger. Hvilket kall som runder først, er ikke sporet.
  - E33 nevner `Numerisk(9999999999.7)` (et tall nær en tierpotens som blir heltall). Her gjelder det alle heltall mellom 10^10 og 10^15 i numerisk modus.
- Forslag: la standardformen avgjøres av hvor mange siffre tallet har foran desimaltegnet (over `digits`), ikke av om denne avrundingen endret noe. Legg en test i `beta_r1_cas.rs` med `CasMode::Numeric`.
- Status: fantes på main (rettingen dekker ikke numerisk modus)
- Sikkerhet: høy

### L2-C-4: Et avrundet svar som brukes videre, regnes som eksakt og får «=» med oppdiktede sifre
- Alvor: viktig
- Hvor: CAS, radreferanser og definisjoner, alle språk
- Gjenskaping, rad for rad i samme økt:
  - Rad 1: `N := 8*10^9*1.01^100` (befolkningsvekst). Rad 2: `N/8`. Rad 3: `N`.
  - Rad 1: `Numerisk(2^64)`. Rad 2: `2*$1`.
  - Én rad: `Numerisk(2^60) + 1`.
  - Rad 1: `Numerisk(20!)`. Rad 2: `$1 - 20!`.
- Observert:
  - `N = 2.163851064·10^10`, så `= 2704813830` og `= 21638510640`, begge med «=».
  - `= 36893488140000000000`, med en ≈-linje under.
  - `= 1152921505000000001`.
  - `= -176640000`.
  - Rad 1 vises i standardform, men verdien brukes videre som et eksakt heltall.
- Forventet:
  - `N/8 ≈ 2704813829.42` og `N ≈ 21638510635.37` (SymPy `N(10**9*Rational(101,100)**100)`), med ≈ og ikke =.
  - `2·2^64 = 36893488147419103232`. Det som vises med «=», er et annet heltall.
  - Differansen `$1 - 20!` er nøyaktig avrundingen (SymPy: `20! − 2432902008·10^9 = 176640000`). Det er riktig regnet ut fra et avrundet tall, men «=» sier at den er eksakt.
  - Ved bruk av en rad i numerisk modus (`2^64` med ≈, så `$1 + 1`) blir den eksakte verdien med videre (`= 18446744073709551617`). Rader med `Numerisk(…)` og definisjoner med desimaltall gjør ikke det.
  - Brukerens valg 2026-12-07 (`crates/skolecas-api/src/cas_rows.rs:1161–1163`) er at svaret i en rad med desimaltall, også via en definisjon, skrives med desimaler, «så en desimalbrøk aldri står som eksakt». Her står et avrundet tall som eksakt. Valget dekker altså ikke dette utfallet.
- Bevis:
  - [kjørt] `gap_runner < /tmp/skolecas-beta-r2/L2-claude/l4.jsonl` (sakene `N`, `dobbel`, `pluss`, `fak`, `num` og `ref`).
  - [kode] `standard_form` (`numeric.rs`) lager `Mul(desimaltall, 10^n)`, som blir et heltall ved neste utregning. Før R-CAS ga `decimal_expr` `Expr::int` for avrundede heltall under 10^15. At definisjonen ga samme utfall før rettingen, er ikke prøvd.
  - [docs] Ingen treff i `LIMITATIONS.md` eller `docs/gjenstar.md` på gjenbruk av avrundede svar (søkt på «desimal», «avrund» og «definisjon»).
- Forslag: la et avrundet resultat bære med seg at det er tilnærmet, slik den numeriske modusen allerede gjør med `carried`. Et alternativ er at regnestykker med et slikt tall får ≈ og ikke =.
- Status: fantes på main i hovedsak (avrunding til 10 siffer, så eksakt bruk). Standardformen gjør det ikke synlig i rad 1.
- Sikkerhet: høy for observasjonen, middels for årsaken

### L2-C-5: Gale sifre med ≈ nær poler og kanter av definisjonsmengden (`tan` nær 90°, `acos` nær 1)
- Alvor: viktig
- Hvor: CAS, numerisk modus og ≈-linjen, radianer og grader
- Gjenskaping:
  - Numerisk modus: `tan(π/2-10^-10)`, `tan(π/2-10^-12)`, `tan(1.57079632)` og `acos(1-10^-12)`.
  - Gradmodus: `tan(89.9999999)` og `tan(90-10^-9)`.
- Observert, med fasit fra SymPy:
  - `tan(π/2-10^-10)` gir `≈ 9999993049`. Fasit: 10000000000.0.
  - `tan(π/2-10^-12)` gir `≈ 999849889600`. Fasit: 1.000000000·10^12.
  - `tan(1.57079632)` gir `≈ 147169271.8`. Fasit: 147169273.65.
  - `acos(1-10^-12)` gir `≈ 0.000001414198`. Fasit: 1.41421356·10^-6, så sifferet er galt allerede på 5. plass.
  - `tan(89.9999999)` (grader) gir `≈ 572957714.4`. Fasit: 572957795.13.
  - `tan(90-10^-9)` (grader) gir `≈ 57295317320`. Fasit: 57295779513.
  - Til sammenlikning reduseres `1/cos(89.9999999)` riktig til `5.72958·10^8`. `tan(89.99999)` gir `5729578`, også riktig med færre sifre.
- Forventet: færre sifre eller `cas.unreliableDecimal`, slik vakten gjør for `sin` og `cos`. Feilen er av samme slag som runde 1: L2-G-3 (feil sifre som ser pålitelige ut). `LIMITATIONS.md:44` lover at det kommer en melding når feilgrensen viser at sifrene ikke holder. `:123` gjelder røtter fra `NLøs` nær en pol, ikke utregning av en verdi.
- Bevis:
  - [kjørt] `u2.txt`, `u3.txt` og `u4.txt`, og SymPy `N(tan(Rational(157079632,10**8)),15)` osv.
  - [kode] `crates/skolecas-cas/src/numeric.rs:495`. Stigningen anslås med en differansekvotient og steget `h = |a|·1e-7`. Nær π/2 er steget mye større enn avstanden til polen, så kvotienten går over polen (eller ut av definisjonsmengden for `acos`), og stigningen blir undervurdert med mange tierpotenser.
- Forslag: velg `h` mindre enn avstanden til nærmeste pol eller kant, for eksempel med en analytisk derivert for `tan`, `asin` og `acos`. Gi `cas.unreliableDecimal` når anslagene fra begge sider er svært ulike.
- Status: fantes på main (vakten er ny i R-CAS, men fanger ikke dette)
- Sikkerhet: høy

### L2-C-6: `Bytt` med verdien som er unntatt i betingelsen, gir «ikke definert» og ikke de andre grenene
- Alvor: viktig
- Hvor: CAS, `Bytt` på en rad med `Løs` og en parameter, alle språk
- Gjenskaping:
  - Rad 1: `Løs(a x^2 + x = 0; x)`, som gir `{x = 0, x = -1/a når a ≠ 0}`. Rad 2: `Bytt($1; a=0)`.
  - Rad 1: `Løs(a x = 1; x)`, som gir `{x = 1/a når a ≠ 0, {} når a = 0}`. Rad 2: `Bytt($1; a=0)`.
- Observert: begge gir `cas.undefined` («Uttrykket er ikke definert (for eksempel divisjon med null).»).
- Forventet: `x = 0` i første tilfelle og ingen løsning i andre. Grenen med `a ≠ 0` skal falle bort, og det var det runde 1: L2-C-6 rettet. Parameterdrøfting av typen «hva skjer når a = 0?» er nettopp der læreren bruker `Bytt`.
- Bevis:
  - [kjørt] `b1.txt` og `b2.txt`.
  - [kode] `crates/skolecas-cas/src/lib.rs:121`: `all(v)?` regner ut hver gren (og `-1/0` gir `Undefined` via `?`) før `filter(|e| !never(e))` får se betingelsen.
- Forslag: avgjør betingelsen i `Når(…)` før verdien regnes ut, og hopp over grenen når den er usann.
- Status: fantes på main, men varianten er nær runde 1: L2-C-6, og rettingen virker ikke her
- Sikkerhet: høy

### L2-C-7: Små tall i hovedsvaret i CAS skrives med mange nuller, ikke med tierpotens
- Alvor: viktig
- Hvor: CAS, hovedsvaret i en eksakt rad med desimaltall og i numerisk modus, alle språk
- Gjenskaping:
  - `6.63*10^-34*3*10^8/(500*10^-9)`
  - `1.6*10^-19` i numerisk modus
  - `1/3*10^-20` i numerisk modus
- Observert: `= 0.0000000000000000003978`, `≈ 0.00000000000000000016` og `≈ 0.000000000000000000003333333333`. `exp(-745)` i numerisk modus gir et tall med over 300 nuller.
- Forventet: `3.978·10^-19` osv. Ifølge `crates/skolecas-expr/src/format.rs:4` og `:11` skal all tallvisning gå gjennom den modulen, med tierpotens under 10^-7. ≈-linjen under et eksakt svar gjør det allerede (`Løs(x^2=10^-20)` gir `≈ x = -1·10^-10 ∨ x = 1·10^-10`). Hovedsvaret, som lages av `decimal_expr`, gjør det ikke. Regnearket og kalkulatoren er ikke prøvd. Standardform er pensum (1P), og 18 nuller er lette å feiltelle. Funnet gjelder visningen av svar, ikke innskriving av tierpotens (B18).
- Bevis:
  - [kjørt] `d1.txt` og `d3.txt`.
  - [kode] `numeric.rs:403–405` gir standardform bare for store tall.
- Forslag: bruk `standard_form` også når |v| < 10^-7, med samme grense som i `format.rs`.
- Status: fantes på main (runde 1: L2-C-2 foreslo det også for små tall)
- Sikkerhet: høy

### L2-C-8: Feilmeldingen fra `Bytt` med komma viser et internt navn
- Alvor: mindre
- Hvor: CAS, feilmelding, bokmål (andre språk ikke sett)
- Gjenskaping: rad 1 `Løs(x^2=a; x)`, rad 2 `Bytt($1, a=4)`.
- Observert: `Valgene i «Bytt» står etter semikolon. Skriv Bytt(Zref_1; a = 4).`
- Forventet: `Skriv Bytt($1; a = 4).`
- Bevis: [kjørt] `b1.txt` før rettingen til semikolon (feltet `parseError.message` og `params.example`).
- Forslag: skriv radreferansen tilbake til `$n` i eksempelet.
- Status: fantes på main (ikke kjørt på eldre commit)
- Sikkerhet: høy

### L2-C-9: `acos(cos(10^-8))` gir «utenfor området» og ikke et tall
- Alvor: mindre
- Hvor: CAS, numerisk modus, radianer
- Gjenskaping: `acos(cos(10^-8))` i numerisk modus.
- Observert: `cas.decimalOutOfRange`.
- Forventet: `1·10^-8` (SymPy), eller `cas.unreliableDecimal`. Meldingen om at tallet er utenfor området, er feil, fordi tallet er lite og ikke stort.
- Bevis: [kjørt] `u4.txt`
- Forslag: la samme vakt som i L2-C-5 gi `cas.unreliableDecimal` her.
- Status: ukjent (ikke kjørt på eldre commit)
- Sikkerhet: middels

### L2-C-10: Likningssystem med `x/x` mister vilkåret x ≠ 0
- Alvor: mindre
- Hvor: CAS, `Løs` med system
- Gjenskaping: `Løs({x/x=1, x+y=2}; x, y)`
- Observert: `x = 2 - y`
- Forventet: `x = 2 − y` med `y ≠ 2`. Det er en variant av runde 1: L2-G-1 (definisjonsmengden) i systemer. Enkeltlikningene er rettet (`Løs(x/x=1)` gir `{x < 0, x > 0}`).
- Bevis: [kjørt] `g1.txt`
- Forslag: ta vilkårene fra `constraint::as_written` med også i systemløseren.
- Status: fantes på main (rettingen dekker bare enkeltlikninger)
- Sikkerhet: høy

### L2-C-11: Geometrisk følge med negativ kvotient: `GeometriskLedd(2, -3, n) = -54` gir opp
- Alvor: mindre
- Hvor: CAS, `Løs` med skolehjelperne
- Gjenskaping:
  - `Løs(GeometriskLedd(2, -3, n) = -54)`
  - `Løs(GeometriskSum(2, -2, n) = 22)`
  - `Løs(GeometriskLedd(2, -3, n) = 162)`
- Observert: `cas.cannotSolve`. De to andre radene gir `≈ n = 5`, men bruker over 500 ms og viser bare ≈.
- Forventet: `n = 4`, fordi 2·(−3)³ = −54. De to andre skal gi `n = 5` eksakt.
- Bevis: [kjørt] `s1.txt`
- Forslag: for helt antall ledd og tallkvotient kan n finnes ved å prøve |q|^(n−1) og fortegnet hver for seg.
- Status: fantes på main (ikke kjørt på eldre commit)
- Sikkerhet: høy

### L2-C-12: Nynorsk «Løys» gir en misvisende feilmelding
- Alvor: mindre
- Hvor: CAS, nynorsk
- Gjenskaping: `Løys(x^2 = 4)`
- Observert: `cas.notRelation`: «Forventet et uttrykk, ikke en likning eller ulikhet.»
- Forventet: at `Løys` virker, eller en melding om at kommandoen heter `Løs`. Nynorsk bruker bevisst bokmålsnavnene ([kode] `crates/skolecas-expr/src/commands.rs:27`), men en nynorsklærer vil prøve «Løys».
- Bevis: [kjørt] `r1.txt`
- Forslag: legg til `Løys` som alias, eller gi «ukjent kommando, mente du Løs?».
- Status: fantes på main
- Sikkerhet: høy

## Dekket

- **Stykkevis abs i ulikheter** (cirka 80 saker), kontrollert for hånd eller med SymPy:
  - summer og differanser av abs med heltall, brøker, desimaltall, `sqrt(2)` og `π`
  - nullintervall i midten
  - produkter og kvotienter med et abs-nullintervall
  - grenser rundt nullintervallet
  - svært store tall (10^10–10^20) og svært smale intervaller
  - `<`, `≤`, `>` og `≥`

  Utenom L2-C-2 var alt riktig.
- **Summer og antall ledd** (cirka 55 saker): `Sum`, de fire skolehjelperne og `NLøs`, med negative og ikke-hele løsninger, nedre grense 0, 5 og −3, ulikheter og parametre. Bare L2-C-1 og L2-C-11 avvek.
- **`cas.unreliableDecimal` og standardform** (cirka 110 saker):
  - tallfølger mot e
  - differansekvotienter
  - utslokning
  - store og små tall og fakultet
  - `sin` av store argumenter
  - funksjoner nær poler og kanter
  - falske alarmer: ingen funnet i vanlige uttrykk som `0.1+0.2-0.3`, `sqrt(2)^2-2` og renteformler
  - gjenbruk av svar i neste rad
- **Log-base** (cirka 60 saker): ugyldige grunntall, x som grunntall, ulikheter med grunntall under 1, parametre, derivasjon og integrasjon. Alle var riktige.
- **Polynomdivisjon med parametre** (30 saker), med kontroll av kvotient og rest. Alle var riktige eller ga dokumentert melding.
- **Trigonometri i gradmodus** (45 saker): ≈-linje i grader, dobbel vinkel i intervall, a·sin + b·cos og ulikheter. Alle var riktige.
- **Definisjonsmengde (varianter av runde 1: L2-G-1, 37 saker)**: riktige, utenom systemet i L2-C-10.
- **Fasit:**
  - Mot SymPy: funnene L2-C-1 til L2-C-5 og L2-C-9, abs-sakene med smale intervaller, tan- og acos-sakene og store tall.
  - Regnet for hånd: resten av abs-ulikhetene, summene, log-sakene, polynomdivisjonen (kvotient ganger divisor pluss rest), trigonometrien, `Delbrøk` og matrisene. Dette er altså kontrollert manuelt, ikke med SymPy.
- **Bytt** (17 saker).
- **R-AVR** (avrunding): 20 000 tilfeldige verdier, med vekt på halvveisverdier, gjennom `skolecas_expr::format::number_text` og `fixed_text` med `Decimals` og `Significant`, mot Pythons `Decimal` med `ROUND_HALF_UP` på den korteste desimalteksten. Ingen avvik i avrundingen. Ett avvik var bare tierpotens ved 10^15, som er villet.
- **Fra «Ikke dekket» i runde 1**: `Taylorpolynom`, `Delbrøk` (fire tilfeller, sjekket for hånd), `Produkt`, `LøsODE` (sju tilfeller), `NLøs` og `Nullpunkt` med intervall, matriser (`Determinant`, `Invers`, produkt, potens, `Transponer`), likningssystemer og nynorske kommandonavn. Utenom L2-C-12 var alt riktig, eller det kom en dokumentert melding.

## Ikke dekket

- Vektorer i CAS (3D-vektorer gir `plane.spaceVector`; ikke undersøkt om det er villet).
- `Produkt` med symbolsk øvre grense står uregnet (`Produkt((k+1)/k; k, 1, n)`). Det er ikke vurdert som funn.
- Samspill mellom mange CAS-rader utover radreferansene i L2-C-4 og L2-C-6.
- Engelske kommandonavn utover `Solve`, og feilmeldinger på nynorsk og engelsk.
- Kodelesing av hele `inequality.rs` og `numeric.rs`. Bare de endrede delene er lest.

## Ikke verifisert

- Alt er kjørt gjennom `gap_runner` (`Session`), ikke i den ekte appen på Windows eller Mac. Hvordan «=» og ≈ vises i L2-C-3, L2-C-4 og L2-C-7, er lest av radenes `sign` og ikke sett i appen.
- R-AVR er prøvd direkte mot `skolecas-expr::format`, ikke i en CAS-rad med avrunding valgt i dokumentet. `gap_runner` setter bare vinkelenhet.
- Om L2-C-2, L2-C-4 og L2-C-5 fantes i samme form før runde 1, er ikke kjørt på en eldre commit. Merkingen bygger på koden og `runde1/funn.md`.
- Hvilket kall som runder først i numerisk modus (L2-C-3), er ikke sporet. At det skjer to ganger, er vist med `Numerisk(Numerisk(2^40))`.
- Regnearket og kalkulatoren er ikke prøvd for små tall (L2-C-7).
