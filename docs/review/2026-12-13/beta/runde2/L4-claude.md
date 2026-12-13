# L4 runde 2 (Claude Opus 5.5): regneark, sannsynlighet og statistikk, kalkulator og Python

Reviewer: L4-claude. Bare lesing og kjøring av motoren på `main` (3022a5ca, samme kode som e0e2b101 for dette området). Skrivefiler ligger i `/tmp/skolecas-beta-r2/L4-claude/`:
- `cas/*.jsonl` og `*.out`: saker til `gap_runner` og svarene. `show.py` skriver dem ut.
- `api/`: en probe som kjører `Session` slik appen gjør (regneark, kalkulator, sannsynlighetspanelet, CSV, angre, algebrafeltet). Kjøres med `target/debug/apiprobe2 <cc|perf|countif|dist|calc|alg|csv|undo|prob>`.
- `old/` og `old-target/`: `git archive 5664f231` (siste commit før rettingene i runde 1, `f0595e65^`), bygget for å skille regresjoner fra feil som fantes på main. `*.old` er svarene derfra.

Kort sagt: rettingene fra R-STAT holder for de testede tilfellene. Det gjelder `AntallHvis` med sammensatte vilkår og negative tall, `C:C` med fyll, kopiering og innsetting av rader, histogram fra klassegrenser og feilmeldinger for tallparametre. Jeg fant ingen blokkere. Tre viktige funn gjenstår:
- ≈ på regresjon med heltallsdata gir fortsatt store brøker. Rettingen av L4-C-2 slår bare inn når raden har et desimaltall.
- I gradmodus vises trigonometriske funksjoner med en feil faktor.
- Fordelingskommandoer regnes ikke ut når et argument er en CAS-variabel eller kommandoen står inne i `Sum`, `Zip` eller en egen funksjon.

### L4-C-1: ≈ på regresjon med heltallsdata gir fortsatt store brøker og `2.718281828` (L4-C-2 er bare delvis rettet)
- Alvor: viktig
- Hvor: CAS, modus ≈ (numeric). Alle regresjonskommandoene. Alle språk.
- Gjenskaping: regn ut med ≈:
  - `RegLin({(1,2),(2,4),(3,7)})`
  - `RegEkspE({(0,3),(1,5),(2,13),(3,22),(4,52)})`
  - `RegPot({(1,2),(2,8),(3,18),(4,33)})`
  - `RegLogistisk({(0,2),(1,5),(2,12),(3,25),(4,40),(5,48),(6,50)})`
  - årstall: `h(x):=RegPoly({(2015,100),(2016,110),(2017,125),(2018,136),(2019,151)}; 3)`
- Observert:
  - `RegLin` gir `5*x/2 - 0.6666666667`.
  - `RegEkspE` gir `34862519430*2.718281828^(28747469600*x/40000000000)/12500000000`.
  - `RegPot` gir `99436440370*x^2.016795752/50000000000`.
  - `RegLogistisk` gir `260764752000/(2*(86835604200*2.718281828^(-29302521610*x/25000000000) + 2500000000))`.
  - Med årstall ganges modellen ut rundt 0: `-833333333300*x^3/10000000000000 + 5.046785714*10^15*x^2/10000000000000 - …`. Den lagrede funksjonen regner riktig (`h(2025)` = 212.9714286). Men formelen som vises, gir 212.52 når læreren regner med den, fordi tisifrede koeffisienter ikke holder rundt 2025. Kvadratisk modell: 253.3712 mot 253.3714.
  - Samme data i eksakt modus gir pene desimaltall (`2.5*x - 0.666666666667`, `2.78900155432*e^(0.718686740075*x)`, `-0.0833…*(x - 2017)^3 + …`).
  - Med ett desimaltall i dataene (`(0,2.5)` i stedet for `(0,2)`) virker rettingen: `52.2498325906/(1 + 33.7365201709*e^(-1.1613992164*x))`.
- Forventet: desimaltall og `e` også når dataene er heltall, slik rettingen av L4-C-2 lovet («desimaltall i ≈-modus, som i eksakt modus»). Lærernes data er ofte heltall: årstall, antall og kroner. Ved årstall bør modellen stå rundt `x − 2017` også i ≈-modus.
- Bevis: [kjørt] `gap_runner < /tmp/skolecas-beta-r2/L4-claude/cas/dec2.jsonl` og `year.jsonl`, `year2.jsonl`. Svarene er like på `old-target` (`cmp.old`, `year2.old`), så feilen fantes på main. [kode] `crates/skolecas-api/src/cas_engine.rs:244`: `decimalize` brukes bare `if skolecas_cas::has_decimal(expr)`. Ellers går raden gjennom `Numerisk`, som gjør koeffisientene om til brøker. Fasit: NumPy (`polyfit`) gir de samme koeffisientene og verdiene.
- Forslag: la ≈-raden bruke `decimalize` også når svaret fra regresjonen har desimaltall, eller når raden er en regresjonskommando. Da beholdes formen rundt `x0`.
- Sikkerhet: høy

### L4-C-2: I gradmodus vises trigonometriske funksjoner med feil faktor (`sin(12500000001*x/12500000000)*0.5`)
- Alvor: viktig
- Hvor: CAS, gradmodus. Både eksakt og ≈.
- Gjenskaping: velg grader. Skriv `0.5*sin(x)`, `1.5*cos(x)`, `2.5*tan(x)+1` eller `f(x):=0.5*sin(x)` i en CAS-rad (eksakt). Skriv så `sin(x)` eller `sin(x)/2` og regn ut med ≈.
- Observert:
  - Eksakt: `0.5*sin(x)` → `sin(12500000001*x/12500000000)*0.5`, `1.5*cos(x)` → `1.5*cos(12500000001*x/12500000000)`, `0.5*sin(2x)` → `sin(9999999999*x/5000000000)*0.5`.
  - ≈: `sin(x)` → `sin(1570796327*x/(500000000*π))`.
  - Verdiene er riktige: `f(30)` = 1/4. Det er bare visningen som er feil.
  - I radianer er alt riktig: `0.5*sin(x)` → `sin(x)*0.5`.
- Forventet: `0.5*sin(x)` (gradmodus). Faktoren 1.00000000008 er et restledd fra π/180 regnet med 10 siffer. Læreren ser en formel som ser feil ut, eller som er feil hvis den skrives av. Funksjoner med desimalkoeffisient i gradmodus er vanlige i 1T (vinkler i grader).
- Bevis: [kjørt] `gap_runner < /tmp/skolecas-beta-r2/L4-claude/cas/dec2.jsonl` (sakene `d_*`, `degrees: true`). Svarene er de samme på `old-target` (`cmp.old`), så feilen fantes på main. [kode] `crates/skolecas-geo/src/angles.rs:30` (`radian_form` gjør `sin(x)` om til `sin(x°)`), og `:126` (`degree_form`/`in_degrees`). Faktoren 180/π strykes ikke mot π/180 når motoren alt har gjort π/180 om til et desimaltall (`decimalize` eller `Numerisk`).
- Forslag: gjør argumentet til trigonometriske funksjoner om fra radianer før desimalformen lages. Alternativt holder du `x°` som plassholder (`skeleton` i `angles.rs`) gjennom `decimalize` og `Numerisk`. Test med `0.5*sin(x)` og `sin(x)` i ≈.
- Sikkerhet: høy for oppførselen, middels for rotårsaken.

### L4-C-3: Fordelingskommandoer regnes ikke ut med CAS-variabler, i `Sum`/`Zip` eller i en egen funksjon, og raden får ≈ uten melding
- Alvor: viktig
- Hvor: CAS. Alle språk.
- Gjenskaping:
  1. `n:=10`, så `Binomisk(n,0.3,3,false)`.
  2. `Sum(Binomisk(10,0.3,k,false); k, 0, 3)` (P(X ≤ 3) som sum, slik det skrives i S1/S2).
  3. `Zip(Binomisk(10,0.3,k,false); k, {0,1,2})` (tabell over fordelingen).
  4. `f(x):=Normal(0,1,x,false)`, så `f(1)`.
  5. `p:=1.3`, så `Binomisk(10,p,3,false)`.
- Observert: status ok, og svaret er uttrykket skrevet tilbake med verdiene satt inn, med ≈-tegn: `Binomisk(10, 0.3, 3, false)`, `Binomisk(10, 0.3, 0, false) + … + Binomisk(10, 0.3, 3, false)`, `{Binomisk(10, 0.3, 0, false), …}` og `Normal(0, 1, 1, false)`. Med `p:=1.3` kommer heller ingen feilmelding: rettingen av L4-C-4 gjelder bare tall skrevet rett inn. Uten variabler virker `Binomisk(10,0.3,3,false)` (0.266827932), `1-Binomisk(10,0.3,3,sann)` og `$1*2`.
- Forventet: 0.266827932, 0.6496107184 (SciPy `binom.cdf(3,10,0.3)`), en liste med tre sannsynligheter og 0.2419707245. Å definere `n` og `p` først, og å summere punktsannsynligheter, er vanlig i sannsynlighetsundervisningen. Lærerne får et uregnet svar som ser ut som et svar.
- Bevis: [kjørt] `gap_runner < /tmp/skolecas-beta-r2/L4-claude/cas/prob.jsonl` (saker l2, l4, l6, l8) og `apiprobe2 dist`. Likt på `old-target` (`prob.old`), så feilen fantes på main. [kode] `crates/skolecas-api/src/probability.rs:899–943`: `cas_value` ser bare på hele raden (`target`), regner ut med `c.eval` mot konstruksjonen, der CAS-variabler som `n:=10` ikke finnes, og gir `None` ellers.
- Forslag: sett inn CAS-definisjonene før `cas_value`. Regn ut fordelingskallene som deluttrykk, også i `Sum`/`Zip` og etter at en funksjon er satt inn, før den symbolske motoren får raden. Gi `prob.commandParameters` også når argumentene blir tall etter innsetting.
- Sikkerhet: høy

### L4-C-4: `R2(punkter)` med en navngitt liste står fortsatt uregnet uten melding (L4-C-5 er bare delvis rettet)
- Alvor: mindre
- Hvor: CAS
- Gjenskaping: `pk:={(1,2),(2,3.9),(3,6.1),(4,8)}`, så `R2(pk)`.
- Observert: status ok, svaret `R2(pk)`, ingen melding. `R2({(1,2),…})` med listen skrevet rett inn gir nå `fit.input` («Oppgi en regresjon, eller datapunktene og en funksjon.»). `R2(RegLin(pk))` og `R2(pk, RegLin(pk))` virker (0.999118511263).
- Forventet: samme melding som for listen skrevet rett inn. Punktene står ofte i en navngitt liste.
- Bevis: [kjørt] `apiprobe2 dist` | [kode] `crates/skolecas-api/src/cas_rows.rs:1084` (`bare_r_squared` krever `[Expr::List(_)]`)
- Forslag: sjekk om argumentet er en liste etter oppslag av navnet, eller sjekk antall argumenter når det eneste argumentet ikke er en regresjon.
- Sikkerhet: høy

### L4-C-5: `Histogram` i CAS gir «Forventet et uttrykk, ikke en liste.» der algebrafeltet gir den nye meldingen med formene, og ugyldige klassegrenser gir et tomt objekt
- Alvor: mindre
- Hvor: CAS (algebrafeltet er riktig)
- Gjenskaping: i en CAS-rad:
  - `Histogram({0,10,20,50},{5,8})` (en frekvens for lite)
  - `Histogram({1,2,2,3,3,3,4,4,5},{0,2,4,6})` (rådata og grenser, som er utelatt etter E24)
  - `g:={0,10,20,50}`, `fr:={5,8}`, `Histogram(g,fr)`
  - `Histogram({0,20,10,50},{5,8,3})` (grenser som ikke stiger)
  - `Histogram({0,10,20,50},{5,-8,3})`
- Observert:
  - De tre første gir `cas.notList` «Forventet et uttrykk, ikke en liste.». I algebrafeltet (`eval_input`) gir de to første `histogram.forms` («Histogram tar Histogram(liste), Histogram(liste, antall) eller Histogram(klassegrenser, frekvenser) …»).
  - De to siste gir status ok og et objekt `sted1` med verdien «?», som ikke tegner noe, uten melding. Det gjelder både CAS og algebrafeltet.
  - I CAS vises vellykkede histogrammer som `sted1 = sted1 := Histogram(…)`: navnet står to ganger, og «sted» er navnet for geometrisk sted.
- Forventet: `histogram.forms` også i CAS, og en melding om at grensene må stige og at frekvensene ikke kan være negative. Når et histogram er feilskrevet, er meldingen det eneste som hjelper læreren videre.
- Bevis: [kjørt] `gap_runner < /tmp/skolecas-beta-r2/L4-claude/cas/hist.jsonl` og `apiprobe2 alg` | [kode] `crates/skolecas-geo/src/paths.rs:84–94` (lengdesjekken bare for lister skrevet rett inn), `:136` (`grouped_heights(...)?` gir `None` uten feil), `crates/skolecas-geo/src/naming.rs:45`
- Forslag: la CAS-raden vise `histogram.forms` når `Histogram` får to lister. Gjør `None` fra `grouped_heights` om til en melding i `check`.
- Sikkerhet: høy

### L4-C-6: Den nye meldingen `prob.commandParameters` er generisk og slår også til for en liste som argument
- Alvor: mindre (regresjon fra grenen i meldingsteksten)
- Hvor: CAS og Kalkulator
- Gjenskaping: `Binomisk(10,0.3,{0,1,2,3},false)` og `Normal(0,-1,1)`.
- Observert:
  - Begge gir «… har ugyldige parametre: antall og trekk er ikke-negative heltall, sannsynligheten ligger mellom 0 og 1, standardavviket er større enn 0, og frihetsgradene er positive.».
  - For en liste av k-verdier ga main før R-STAT «Forventet et uttrykk, ikke en liste.». Nå sier meldingen at parametrene er ugyldige, selv om de ikke er det.
  - For `Normal` nevnes antall, trekk og frihetsgrader, som ikke angår normalfordelingen.
- Forventet: en melding om den parameteren som er feil, slik sannsynlighetspanelet gjør (`prob.p`, `prob.sigmaPositive`). En liste som argument bør enten regnes ut ledd for ledd eller gi en egen melding.
- Bevis: [kjørt] `gap_runner` `prob.jsonl` sak l1, ny mot gammel (`prob.out`/`prob.old`), `apiprobe2 dist` | [kode] `crates/skolecas-api/src/probability.rs:923–934`
- Forslag: gjenbruk feltfeilene fra panelet (`field_error`) per fordeling. Gi `cas.notList` når et argument er en liste.
- Sikkerhet: høy

### L4-C-7: `C:C` virker, men `$C:$C`, `c:c` og `C2:C` gir `#SYNTAKS`, og formelen vises som `C$1:C$9999` etter kopiering
- Alvor: mindre
- Hvor: regneark
- Gjenskaping: tall i C2:C5. `=Sum(C:C)`, `=Sum($C:$C)`, `=Sum(c:c)` og `=Sum(C2:C)`. Kopier så `=Sum(C:C)` til E1, eller fyll den nedover.
- Observert:
  - `C:C`, `C:D`, `Gjennomsnitt`, `AntallHvis`, `Median` og `Antall` virker. Tekst i C1 blir hoppet over, og innsetting og sletting av rader beholder `C:C`.
  - `$C:$C`, `c:c` og `C2:C` gir `#SYNTAKS`.
  - Etter kopiering eller fyll står formelen som `=Sum(F$1:F$9999)` eller `=Sum(C$1:C$9999)`, ikke som `F:F`.
  - En sum nederst i samme kolonne (`C7 = Sum(C:C)`) gir `#SIRKEL`, og deretter `#SIRKEL` i alle andre celler som bruker `C:C`, også `Maks(C:C)`. Det er som i Excel, men meldingen sier ikke at summen må stå i en annen kolonne.
  - Ytelsen er god: 300 rader med `=C1/Sum(C:C)` fylles på 10 ms, og en endring regnes på nytt på 2 ms.
- Forventet: `$C:$C` er det Excel-brukere ofte skriver. Etter kopiering bør formelen se ut som det læreren skrev (`F:F`).
- Bevis: [kjørt] `apiprobe2 cc` og `apiprobe2 perf 300` | [kode] `crates/skolecas-sheet/src/scan.rs:90` (`column_range` godtar bare store bokstaver uten `$`, og skriver området som `C$1:C$9999`)
- Forslag: godta `$` og små bokstaver i `column_range`, og skriv hele kolonner tilbake som `X:X` når området er rad 1–9999.
- Sikkerhet: høy

### L4-C-8: En CSV med én kolonne og desimalkomma, uten overskrift, deles i to kolonner med heltall uten varsel
- Alvor: mindre
- Hvor: regneark, CSV-import (og liming som går samme vei)
- Gjenskaping: importer en fil med innholdet `5,5` / `6,25` (én kolonne fra norsk Excel, uten overskrift).
- Observert: A1 = 5, B1 = 5, A2 = 6 og B2 = 25, uten melding. Med overskrift (`Høyde` / `5,5` / `6,25`) og med semikolon som skilletegn blir tallene riktig satt inn som tekst, med meldingen `decimalCommaCells` og knappen som gjør dem om.
- Forventet: tallene 5.5 og 6.25, eller tekst med samme melding og knapp. Tolkningen er tvetydig, men `6,25` som to heltall er sjelden det læreren mener. Det minste er et varsel.
- Bevis: [kjørt] `apiprobe2 csv` (tilfellet «one col comma») | [kode] `crates/skolecas-api/src/sheet/edit.rs:243` (`single_column` krever minst én linje uten komma)
- Forslag: når alle linjene har nøyaktig ett komma og begge sidene er tall, behandle filen som én kolonne med desimalkomma, eller spør.
- Sikkerhet: høy for oppførselen, middels for hvor ofte det skjer.

### L4-C-9: Kalkulatoren kjenner ikke `Ans` med stor A
- Alvor: mindre
- Hvor: Kalkulator
- Gjenskaping: regn ut noe, og skriv så `Ans+1`.
- Observert: svaret er `Ans + 1 = Ans + 1`. `ans+1`, `2ans` og `ans1` virker. Til sammenlikning gir `Binomisk(10,0.3,3,falsk)` i CAS `Binomisk(10, 0.3, 3, f*a*l*s*k)` (bare `usann`/`false` virker).
- Forventet: `Ans`, slik det står på lommeregnerne lærerne kjenner, eller en melding. Et ukjent navn bør ikke gi et svar med likhetstegn.
- Bevis: [kjørt] `apiprobe2 calc`, `gap_runner prob.jsonl` sak l14
- Forslag: godta `ans` uten hensyn til store og små bokstaver i kalkulatoren, og `falsk` som synonym for `usann`.
- Sikkerhet: høy

## Kontrollert uten funn

- [kjørt] **`AntallHvis` etter R-STAT** (`apiprobe2 countif`): `0.1+0.2`, `1.2-1`, `-0.3` og `-0.1-0.2`, mot vilkårene `0.3`, `">0.3"`, `"<=0.3"`, `x>0.3`, `x<=0.3`, `x≠0.3`, `"<>0.3"`, `x!=0.3`, `(x>0.1)&&(x<=0.3)`, `0.1<x<=0.3`, `x=0.2`, `"=-0.3"`, `x>=-0.3`, `x^2=0.09`, `abs(x)=0.3`, `!(x<0.3)`, `"≥0.3"` og `x==0.3`. Alle teller riktig, og ingen verdi telles i to kategorier. `">0,2"` gir `#VERDI` (desimalkomma avvises som ellers).
- [kjørt] **Feilmeldinger for tallparametre** (L4-C-4 fra runde 1): `Binomisk(10,1.3,3,false)`, `Binomisk(10,0.3)`, `Normal(0,0,1)`, `InversNormal(0,1,1)`, `Poisson(-1,2)`, `TFordeling(0,1)`, `Hypergeometrisk(10,12,5,2,false)`, `KjiKvadrat(0,2)` og `Uniform(3,1,2)` gir melding i CAS og Kalkulator. I regnearket gir de `#TALL`, men `=Binomisk(10,0.3)` gir `#NAVN?`. `Normal(0,1)` gir hintet om normalfordeling.
- [kjørt] **≈ med desimaltall** (L4-C-2 fra runde 1, `dec.jsonl`): `f(x):=2.02x-0.05`, `0.1*e^x`, `0.5*π` (1.570796327), `Løs(1.5^x=10)`, `Løs(0.3x+2=sqrt(3))`, `Integral(0.5x^2; 0, 3)`, `Integral(0.5*e^x; 0, 1)`, `Faktoriser(0.5x^2-2)`, `Sum(0.5^k; k, 1, 10)`, `Bytt(0.5x+1; x=sqrt(2))`, `0.5*123456789012345678`, `Løs(0.5x^2<2)` og `Løs(0.5*sin(x)=0.25, 0<=x<=360)` i grader. Alt er riktig og vises med desimaltall. Unntakene er L4-C-1 og L4-C-2.
- [kjørt] **Sannsynlighetspanelet** (`apiprobe2 prob`, mot SciPy): binomisk n = 1000 mellom 280 og 320 (0.84289), normal μ = 170, σ = 8 mellom 160 og 180 (0.7887), poisson λ = 4 mellom 2 og 5, `p = 1/3`, ikke-heltallig grense 2.5 (blir P(X ≤ 2)) og omvendte grenser (`prob.bounds`). Desimalkomma gir `decimalComma` med forslag.
- [kjørt] **Regresjon med årstall** i eksakt modus: modellen står rundt et punkt i dataene (`100.033…*1.1092…^(x - 2015)`), og verdien for 2025 stemmer med NumPy. `R2(RegEksp(…))` virker.
- [kjørt] **Angre i regnearket**: fyll nedover, innsetting av rader og tømming av et område kan angres og gjøres om, og `Sum(A:A)` følger med.
- [kjørt] **Kalkulator `ans`**: `ans+1`, `ans*2` med `1/3` (eksakt 2/3), `ans^2` med `sqrt(2)` (2), `2ans` og `ans1`. Uten historikk gir `ans` meldingen `noAnswer`.
- [kode] **Kalkulatorens nye oppsett på lav flate** (`ui/src/styles/calculator.css`, `ui/src/design/tokens.css`, `CalculatorPanel.tsx` i 0893249f):
  - Tastaturet kan krympe og rulle (`flex: 0 1 auto; overflow-y: auto`).
  - Loggen har alltid minst `--historikkrad + 28px`.
  - Etiketten over feltet er bare for skjermlesere under 680 px.
  - Segmentknappene er minst 36 px.
  - Grader/Radianer viser hint og en beskjed ved bytte.
  - Jeg fant ingen feil i koden. Se «Ikke verifisert».
- [kode] **Python**: COOP og COEP står i `src-tauri/tauri.conf.json:19–20`, så `SharedArrayBuffer` (input() og Stopp) har grunnlaget den trenger, også i WebView2.

## Dekket
- Rettingene fra R-STAT: `AntallHvis` (enkle og sammensatte vilkår, sortert telling), `C:C` (funksjoner, tekst i kolonnen, kopiering, fyll, innsetting og sletting av rader og kolonner, sirkel, ytelse med 300 rader), `Histogram(grenser, frekvenser)` i CAS og algebrafeltet, feilmeldinger for fordelingskommandoer, `R2` med ett argument, og ≈ med desimaltall.
- Varianter: negative tall, heltallsdata, årstall, grader, navngitte lister og variabler, lister som argument, og `Sum`/`Zip`.
- Regresjon i eksakt modus og ≈ (alle modellene, også med årstall).
- Sannsynlighetspanelets utregning (`Session::probability`) mot SciPy.
- Kalkulatorens `ans` og fordelinger i kalkulatoren.
- CSV-import (semikolon, komma, tabulator, anførselstegn, CRLF, tusenskille og prosent) og angre i regnearket.
- Kalkulatorens nye oppsett lest i koden.
- For hvert funn er det sjekket mot main før runde 1 (`5664f231`) om det er en regresjon.

## Ikke dekket
- Regnearkets statistikkdialog (`stats_one`) med `C:C` som område, og hvordan histogrammet fra klassegrenser ser ut i grafikken. Høydene er bare kontrollert gjennom enhetstestene i `skolecas-num`.
- Python: matplotlib, turtle og input() er ikke kjørt (Pyodide i Node uten pakker). Det samme gjelder uendelige løkker og Stopp.
- Hypotesetestene i panelet (`hypothesis_test`) utover runde 1.
- Engelsk og nynorsk for de nye meldingene. `cargo test` sjekker at kodene finnes, men jeg har ikke lest tekstene.

## Ikke verifisert
- Kalkulatorens oppsett på lav flate er bare lest i CSS. Jeg har ikke sett det ved 1366 × 768 med 125–150 % skalering, i bredder mellom 800 og 1100 px der tastene står ved siden av hverandre (16 kolonner, `minmax(0, 1fr)`), eller med tekst-tastene «Forrige» og «Tøm felt». Om de får plass der, er ikke sjekket. Ingen dev-server eller e2e var tillatt.
- Windows (WebView2) er ikke kjørt. Funnene over er i motoren og gjelder begge plattformene.
- L4-C-3: Jeg har ikke sjekket om en glider eller et tall i algebrafeltet (et konstruksjonsobjekt) virker der en CAS-variabel ikke gjør det. Koden tyder på det (`c.eval` mot konstruksjonen).
