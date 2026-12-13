# L2 CAS-matematikk, runde 1 (Claude Opus 5.5)

Korpus: 560 oppgaver i lærebokstil (1T, 1P, R1, R2, S1, S2) i to runder, pluss ca. 170 oppfølgingssaker.
Alt kjørt gjennom `gap_runner` (debug-bygg, main 37615588) og sammenlignet med SymPy (tall og
uttrykk sammenlignes numerisk i flere punkter; mengder, intervaller og meldinger er lest for hånd).
Skript og rådata: `/tmp/skolecas-beta-r1/L2-claude/` (`corpus.py`, `corpus2.py`, `run.py`,
`rapport.tsv`, `rapport2.tsv`, `svar_*.json`, `p3–p9.jsonl`/`.out`).
Fasiten er regnet med SymPy der det gikk, men mange forventede svar (mengder, intervaller,
meldinger) er skrevet inn for hånd. Tre av dem var feil og er rettet etter kontroll (L55: `{}`,
S10: `24/7` og `17/7`, H20: `(1, 0)`), så hvert avvik er sjekket mot SymPy før det ble et funn.
Verktøylinjemodusene `solve`, `factor`, `expand`, `derivative`, `integral` og `numeric` er prøvd på
et utvalg og gir samme svar som kommandoene.

Hovedinntrykk: motoren er sterk på det vanligste. Alle 60 likningene i første runde (rasjonale,
kvadratrøtter, logaritmer, eksponentiallikninger, numeriske), alle likningssett, alle ulikheter,
derivasjon, integraler, grenser, faktorisering og matriser ga riktig svar. Falske løsninger fra
kvadrering og nevnere ble luket bort i alle saker jeg prøvde (`sqrt(3x+1) - sqrt(x-1) = 2`,
`tan(x) cos(x) = 0`, `(sin(x) - 1)/cos(x) = 0`, `ln(x-1) + ln(x-2) = ln 6` osv.). Det numeriske
søket fant alle røtter i de 20 sakene med flere røtter (`2^x = x^2`, `sin(x) = x/10`,
`x^10 = 2^x` med roten ved 58.77). Ingen krasj, heng eller tidsavbrudd. Funnene under er det jeg
fant av feil eller villedende svar.

### L2-C-1: Løs på sumlikninger gir negative og ikke-hele antall ledd som løsning
- Alvor: viktig (grensetilfelle mot blokker: et galt svar som vises som løsning, men tallet er så
  åpenbart ugyldig at en lærer ser det)
- Hvor: CAS, alle språk
- Gjenskaping: `Løs(Sum(2k; k, 1, n) = 110; n)`, `Løs(Sum(k; k, 1, n) = 55; n)`,
  `Løs(AritmetiskSum(3, 4, n) = 210; n)`, `Løs(Sum(3k + 2; k, 1, n) = 670; n)`,
  `Løs(Sum(k; k, 1, n) > 100; n)`
- Observert: `n = -11 ∨ n = 10`; `n = -11 ∨ n = 10`; `n = -21/2 ∨ n = 10`; `n = -67/3 ∨ n = 20`;
  `{n < -1/2 - 3*sqrt(89)/2, n > 3*sqrt(89)/2 - 1/2}`. Motoren avviser selv
  `AritmetiskSum(3, 4, -21/2)` med «Antall ledd (n) må være et helt tall som er minst 1», men
  `Løs` gir den samme verdien som løsning.
- Forventet: bare `n = 10` (og `n = 20`, `n > 13.65`). Antall ledd er et helt tall ≥ 0. Dette er
  en vanlig S2/R2-oppgave («hvor mange ledd må vi ta med»). LIMITATIONS.md:204 sier at «Summer med
  bokstaver som grenser forutsetter hele tall der øvre grense er minst én under nedre». Forutsetningen
  er dokumentert, men `Løs` bruker den ikke, og det står ikke at `Løs` kan gi røtter som bryter den.
  Motoren motsier seg selv: `Sum(2k; k, 1, -11)` gir `0`, ikke 110, så `n = -11` er ikke en løsning
  etter motorens egen definisjon.
- Bevis: [kjørt] `p4.jsonl` (s1–s10) og `corpus2` Q28, Q37. [kode]
  `crates/skolecas-cas/src/series.rs:3-4` (forutsetningen om hele tall) går ikke videre som betingelse
  til `Løs`; `GeometriskSum(2, 3, n) = 242` og `Sum(5·1.03^(k-1); k, 1, n) = 100` ga riktig
  ene løsning fordi likningen bare har én rot.
- Forslag: la den lukkede formen med symbolsk øvre grense bære betingelsen `n ≥ nedre − 1`
  (som `Når`), slik uendelige rekker bærer `|r| < 1`, så `Løs` filtrerer bort negative røtter. Om
  ikke-heltallige røtter skal vises (tilnærming før avrunding opp), bør svaret si at n er et antall.
- Sikkerhet: høy

### L2-C-2: Numerisk av store tall viser et annet heltall, med oppdiktede nuller og «.0»
- Alvor: viktig
- Hvor: CAS (også kalkulatoren hvis den bruker samme formatering, ikke sjekket), alle språk
- Gjenskaping: `Numerisk(123456789012345678)`, `Numerisk(2^60)`, `Numerisk(10^17 + 1)`,
  `Numerisk(3^40)`; i numerisk modus `2^64`
- Observert: `= 123456789000000000.0`, `= 1152921505000000000.0`, `= 100000000000000000.0`,
  `= 12157665460000000000.0`; `≈ 18446744070000000000.0`. Fortegnet er `equals`, som UI viser som
  «=» (`ui/src/components/ResultLines.tsx:9`). Bare for svært store tall (2^100, 100!) kommer en
  ekstra linje `≈ 1.2676506·10^30`.
- Forventet: `≈ 1.234567890·10^17` (eller hele heltallet). Tallet som vises, er et annet heltall
  enn det riktige, skrevet med «.0» som om alle sifrene var eksakte. At `Numerisk` bruker
  `equals`, er et gjennomgående valg (`Numerisk(1/7)` gir også `equals 0.1428571429`), så
  problemet er de oppdiktede sifrene, ikke fortegnet alene: `0.1428571429` er synlig avrundet,
  `123456789000000000.0` ser ut som et eksakt heltall.
- Bevis: [kjørt] `p4.jsonl` n1–n14, `corpus2` X09. [kode] `crates/skolecas-cas/src/numeric.rs:390-405`
  (`decimal_expr` gir desimaltekst for |v| ≥ 1e15) og `crates/skolecas-expr/src/number.rs:44-52`
  (`f64::to_string` pluss «.0»).
- Forslag: skriv desimaltall fra 10^15 og oppover (og under 10^-6) i standardform med de gjeldende
  sifrene, eller vis heltallet eksakt når inndata er et heltall.
- Sikkerhet: høy

### L2-C-3: Gradmodus: ikke-standardvinkler gis som `asin(2/3)` uten grader og uten desimalverdi
- Alvor: viktig
- Hvor: CAS, grader
- Gjenskaping: gradmodus, `Løs(3sin(x) = 2, 0 <= x <= 360)`, `Løs(5sin(x) + 3 = 0, 0 <= x <= 360)`,
  `Løs(tan(x) = 2, 0 <= x <= 360)`, `Løs(3sin(x) - 4cos(x) = 2, 0 <= x <= 360)`
- Observert: `x = asin(2/3) ∨ x = 180° - asin(2/3)`; `x = 180° + asin(3/5) ∨ x = 360° - asin(3/5)`;
  `x = atan(2) ∨ x = 180° + atan(2)`; `x = asin(2/5) + atan(4/3) ∨ x = 180° + atan(4/3) - asin(2/5)`.
  Ingen ≈-linje. Samme likning i radianer (`0 <= x <= 2π`) får ≈-linjen
  `x = 0.7297276562 ∨ x = 2.411864997`. `Løs(sin(x) = sin(40), 0 <= x <= 360)` gir
  `x = asin(sin(40)) ∨ x = 180 - asin(sin(40))` (≈-linje `40 ∨ 140`, men uten gradtegn).
- Forventet: `x ≈ 41.8° ∨ x ≈ 138.2°` osv. Dette er den vanligste trigonometrioppgaven i 1T/R1.
  Når første ledd står uten «°» og andre med, kan `asin(2/3)` leses som radianer (0.73).
  Svarene er matematisk riktige.
- Bevis: [kjørt] `p6.jsonl` g1–g8, `corpus2` W04, W15, W18. Med `mode: numeric` kommer
  `x = 63.43494882° ∨ x = 243.4349488°`, så det er visningen i eksakt modus som mangler.
- Forslag: gi samme ≈-linje i grader som i radianer når svaret inneholder `asin`/`acos`/`atan`
  av et tall, og forenkle `asin(sin(a))` når a ligger i hovedintervallet.
- Sikkerhet: høy

### L2-C-4: Løs med intervall gir opp på standardlikninger med dobbel vinkel
- Alvor: viktig
- Hvor: CAS, radianer og grader
- Gjenskaping: `Løs(2sin(x)cos(x) = 1/2, 0 <= x <= 2π)`, `Løs(sin(x)cos(x) = 0.2, 0 <= x <= 2π)`,
  `Løs(cos(x)/(1 + sin(x)) = 0, 0 <= x <= 2π)`, `Løs(sin(x)/(1 + cos(x)) = 0, 0 <= x <= 2π)`;
  gradmodus `Løs(4 sin(x) cos(x) = 1, 0 <= x <= 180)`
- Observert: feilen `cas.veryManySolutions`: «Likningen har svært mange (kanskje uendelig mange)
  løsninger. Bruk NLøs med et intervall.» Rådet virker: `NLøs(2sin(x)cos(x) = 1/2, 0 <= x <= 2π)`
  gir de fire røttene som tilnærming, og `NLøs(cos(x)/(1 + sin(x)) = 0, 0 <= x <= 2π)` gir
  `x = 1.57079632679`. Uten intervall er meldingen dokumentert (LIMITATIONS.md:11).
- Forventet: eksakt `π/12, 5π/12, 13π/12, 17π/12`; `π/2` (3π/2 er falsk); `0, 2π`… (fasit SymPy).
  Dette er standardoppgaver med dobbel vinkel i R2, der eksakt svar er poenget. Med et lukket
  intervall er det dessuten ikke «svært mange» løsninger, så meldingen er villedende i seg selv.
  Funnet gjelder bare `Løs` med intervall.
- Bevis: [kjørt] `p3.jsonl` r1–r7, d1–d4; `p7.jsonl` n1; `corpus2` A26, W16. [kode]
  `crates/skolecas-cas/src/solve/candidates.rs:226-238`: meldingen gis bare der, når det globale
  søket (`global_roots`) melder flere røtter enn det kan liste. Intervallet ser altså ikke ut til å
  begrense dette søket (ikke sporet steg for steg).
  `sin(2x) = 1/2`, `sin(x)cos(x) = 0` og `sin(x)^2 - cos(x)^2 = 0` løses riktig.
- Forslag: skriv om `sin·cos` med dobbel vinkel (og `cos/(1 ± sin)`) før den periodiske metoden,
  og la det numeriske søket bruke intervallet når det er gitt (som `NLøs` gjør). Meldingen bør
  ikke si «svært mange» når intervallet er oppgitt.
- Sikkerhet: høy (gjenskapt); middels på årsaken

### L2-C-5: Polynomdivisjon med parameter gir en feilmelding som ikke stemmer
- Alvor: viktig
- Hvor: CAS
- Gjenskaping: `Polynomdivisjon(x^3 + k x - 6, x - 2)`, `Polynomdivisjon(a x^2 + b, x - 1)`
- Observert: «Forventet to polynomer i samme variabel.» Begge er polynomer i x.
  `Polynomdivisjon(x^3 + k x - 6, x - 2; x)` gir «Polynomdivisjon har ingen valg etter semikolon».
- Forventet: kvotient `x^2 + 2x + k + 4` og rest `2k + 2`. «Bestem k slik at divisjonen går opp» er
  en vanlig R1-oppgave. Omveien `f(x) := x^3 + k x - 6`, `Løs(f(2) = 0; k)` virker (`k = -1`).
- Bevis: [kjørt] `p4.jsonl` p1, p2, p6; `corpus2` P24.
- Forslag: tillat bokstaver som koeffisienter (variabel = x når den finnes, eller valg etter
  semikolon), eller si i meldingen at bokstaver utenom variabelen ikke støttes.
- Sikkerhet: høy

### L2-C-6: Bytt i en løsning med betingelse viser løsningen selv når betingelsen blir usann
- Alvor: viktig
- Hvor: CAS, `Bytt` på en rad med `Løs` og parameter (samme kommando som V5 i `docs/gjenstar.md`,
  der den brukes på en funksjon)
- Gjenskaping: rad 1 `Løs(x^2 + k x + 4 = 0; x)`, rad 2 `Bytt($1; k = 0)`. Tilsvarende
  `Løs(x^2 = a; x)` med `Bytt($1; a = -4)`, `Løs(sqrt(x) = a; x)` med `Bytt($1; a = -2)` og
  `Løs(e^x = k; x)` med `Bytt($1; k = -1)`.
- Observert: `{x = -2*i når -16 ≥ 0, x = 2*i når -16 ≥ 0}`; `{x = -2*i når -4 ≥ 0, x = 2*i når
  -4 ≥ 0}`; `{x = 4 når -2 ≥ 0}`; `{x = ln(-1) når -1 > 0}`. Betingelsen er et tallutsagn som er
  usant, men står igjen som vilkår, og løsningene vises med «→». I det tredje tilfellet er
  `x = 4` en falsk løsning av `sqrt(x) = -2`. Når betingelsen blir sann, virker det:
  `Bytt($1; k = 5)` gir `x = -4 ∨ x = -1` og `Bytt($1; a = 4)` gir `x = -2 ∨ x = 2`, uten vilkår.
- Forventet: `{}` (ingen reelle løsninger) når betingelsen blir et usant tallutsagn. Å løse med
  parameter og så sette inn verdier («for hvilke k har likningen to løsninger, prøv k = 0») er en
  vanlig R1/S1-oppgave, og det er nettopp verdiene utenfor betingelsen læreren vil vise.
- Bevis: [kjørt] `p7.jsonl` b0–b4, `p10.jsonl` c1–c2. LIMITATIONS.md:189-190 sier at «motstridende
  antakelser kan gi en løsning med betingelser som aldri holder» (eksempelet er antakelser i
  `Løs`). Her er det ingen antakelse, bare et tallutsagn som motoren alt fjerner når det er sant,
  så jeg regner det som udokumentert.
- Forslag: når et tallutsagn i betingelsen er usant etter `Bytt`, fjern grenen (og gi `{}` når
  ingen er igjen), slik sanne utsagn alt fjernes.
- Sikkerhet: høy på at det skjer; middels på hvor ofte lærere bruker `Bytt` på løsninger

### L2-C-7: Absoluttverdien av et komplekst tall står uregnet, også med Numerisk
- Alvor: mindre (komplekse tall er utenfor de fleste VGS-kursene)
- Hvor: CAS
- Gjenskaping: `abs(3 + 4i)`, `abs(1 + i)`, `Numerisk(abs(3 + 4i))`, `z := 3 + 4i` og `abs(z)`
- Observert: `|3 + 4i|` uregnet, også i `Numerisk`. `e^(iπ)` står også uregnet.
- Forventet: `5`, `sqrt(2)`, `5`; `e^(iπ) = -1`.
- Bevis: [kjørt] `corpus` K03, `corpus2` K20, K21, K25, K26.
- Forslag: regn `abs(a + bi) = sqrt(a² + b²)` når a og b er reelle tall.
- Sikkerhet: høy

### L2-C-8: Arg i gradmodus gir radianer
- Alvor: mindre
- Hvor: CAS, grader
- Gjenskaping: gradmodus, `Arg(1 + i)`, `Arg(-1 - i)`
- Observert: `π/4`, `-3*π/4`. I samme modus gir `asin(0.5)` `30` og `atan(1)` `45`.
- Forventet: `45°`, `-135°`, likt med de andre vinkelfunksjonene.
- Bevis: [kjørt] `corpus` K12, `corpus2` W17.
- Forslag: la `Arg` følge vinkelenheten som `asin`/`atan`.
- Sikkerhet: høy

### L2-C-9: Enkle grenseverdier gis bare som ≈ med seks siffer
- Alvor: mindre
- Hvor: CAS
- Gjenskaping: `Grense(sqrt(x^2 + x) - x; x, ∞)`, `Grense(n sin(π/n); n, ∞)`
- Observert: `≈ 0.5`, `≈ 3.14159`. Riktig merket som tilnærming, men
  `Grense(sqrt(x^2 + 4x) - x; x, ∞)` gir eksakt `2` og `(sqrt(x+4) - 2)/x` gir `1/4`, så den
  eksakte metoden finnes for nære slektninger.
- Forventet: `1/2`, `π`. Rotdifferanse mot uendelig er en standard R1-oppgave med konjugatsetningen.
- Bevis: [kjørt] `corpus` G03, G08; `corpus2` Z11, Z12. 1^∞-typen (`(1 + 1/x)^x → ≈ 2.71828`) er
  utelatt her fordi den står i LIMITATIONS.md:35.
- Forslag: konjugatsetning for rotdifferanser og `sin(u)/u` med `u = π/n`, eller la `Grense`
  kjenne igjen et tilnærmet svar som en enkel brøk eller π og si det.
- Sikkerhet: høy

### L2-C-10: «Hvis» i Grense, Deriver, Integral og Løs peker til Utforsk, ikke til delt forskrift
- Alvor: mindre
- Hvor: CAS
- Gjenskaping: `g(x) := If(x < 1, x^2, 2x - 1)`, så `Grense(g(x); x, 1, -)`, `Deriver(g)`,
  `Integral(g(x); x, 0, 2)`, `Løs(g(x) = 1)`
- Observert: «"Hvis" regnes bare ut når vilkåret kan avgjøres. Gi de ukjente en verdi, eller skriv
  funksjonen i Utforsk for å tegne den.»
- Forventet: R1-oppgaver om kontinuitet og deriverbarhet bruker delt forskrift. Skrivemåten
  `g(x) := x^2, x < 1; 2x - 1, x >= 1` virker (testet i `piecewise_commands.rs`), men meldingen
  sier ikke det.
- Bevis: [kjørt] `p4.jsonl` i1–i5, `corpus2` H05, H06. [kode]
  `crates/skolecas-api/tests/piecewise_commands.rs:74-92`.
- Forslag: la meldingen vise skrivemåten for delt forskrift, eller gjør om `If` med ett vilkår i x
  til delt forskrift.
- Sikkerhet: høy

### L2-C-11: `x 2^x` gir «Forventet ")", men fant et tall»
- Alvor: mindre
- Hvor: CAS
- Gjenskaping: `Løs(x 2^x = 1)`, `Sum(k 0.5^k; k, 1, ∞)`
- Observert: parsefeil «Forventet «)», men fant et tall.»
- Forventet: enten produktet (som `x e^x`, `x ln(x)` og `2 x` som virker), eller en melding som
  sier at det mangler et gangetegn mellom bokstav og tall.
- Bevis: [kjørt] `corpus2` B08, Q20.
- Forslag: tolk bokstav, mellomrom, tall som produkt, eller foreslå `x·2^x` i meldingen.
- Sikkerhet: høy

### L2-C-12: Logaritme med ugyldig tallgrunntall gir falsk løsning
- Alvor: mindre (galt svar som vises som løsning, men bare for grunntall ingen lærer bruker med vilje)
- Hvor: CAS
- Gjenskaping: `Løs(log(-2, x) = 2)`, `Løs(log(1, x) = 2)`, `log(1, 1)`
- Observert: `x = 4`; `x = 1`; `0`. Samtidig står `log(-2, 4)` uregnet (ikke 2), og
  `Løs(log(-2, x) = 3)` gir `{}`. Med bokstav som grunntall er det riktig:
  `Løs(log(a, x) = 2; x)` gir `x = a^2 når a > 0 og a ≠ 1`.
- Forventet: `{}` begge steder, og `log(1, 1)` udefinert. Grunntallet må være positivt og ulikt 1.
- Bevis: [kjørt] `p8.jsonl` g01–g06, `p9.jsonl` h1–h4. [kode] `constraint.rs:290-294` lager
  vilkårene `b > 0` og `b ≠ 1`; `solve/inversion.rs:79` inverterer til `x = b^c` uten at
  kandidaten merkes for kontroll. Det ser ut til at vilkår uten den ukjente ikke prøves når
  grunntallet er et tall (ikke sporet).
- Forslag: avvis tallgrunntall ≤ 0 eller lik 1 før inversjonen, eller prøv vilkår uten den ukjente.
- Sikkerhet: høy på symptomet; middels på årsaken

### L2-C-13: Ulikhet med abs-sum sier «Likningen har uendelig mange løsninger», også når ingen x passer
- Alvor: mindre (abs-summer er sjeldne i VGS, men meldingen sier det motsatte av svaret)
- Hvor: CAS
- Gjenskaping: `Løs(abs(x - 1) + abs(x + 1) < 2)`, `Løs(abs(x - 1) + abs(x + 1) >= 2)`,
  `Løs(abs(x - 1) + abs(x + 1) <= 2)`
- Observert: alle tre gir feilen `cas.infinitelyManySolutions`: «Likningen har uendelig mange
  løsninger.» Ulikheter med samme venstreside og annen høyreside virker:
  `Løs(abs(x - 1) + abs(x + 1) <= 4)` gir `{-2 <= x and x <= 2}`.
- Forventet: `{}`, `{x ∈ ℝ}` og `{-1 <= x and x <= 1}`. Den første har ingen løsninger, men
  meldingen sier uendelig mange.
- Bevis: [kjørt] `p9.jsonl` h6, `p10.jsonl` c3–c6. [kode] `inequality.rs:168-192`: fortegnsskjemaet
  henter nullpunktene til `venstre − høyre` med `solve::zeros`; når differansen er null på et helt
  intervall, gir det feilen for likningen, og den sendes uendret videre (`Err(e) => return Err(e)`).
- Forslag: i ulikheter, la et nullintervall bli to delepunkter (endene) i fortegnsskjemaet, eller
  i det minste fang feilen og gi en melding om ulikheten.
- Sikkerhet: høy

## Ikke rapportert som funn (står i LIMITATIONS eller er bevisste valg)

- Kommaform `Integral(f, x, 0, 1)`, `Grense(f, x, 0)`, `Sum(k, k, 1, n)` gir klare meldinger med
  riktig semikolonform (brukerens valg V18).
- `Løs((x^2 - 1)/(x + 1) = x - 1)` og `Løs(1/(x - 1) - 1/(x + 1) = 2/(x^2 - 1))` gir `{x ∈ ℝ}`
  uten unntakene x ≠ ±1. Dokumentert i LIMITATIONS («alle tall der uttrykket er definert»). Jeg
  mener likevel dette bør vurderes før betaen: «Husk definisjonsmengden» er et hovedpoeng i 1T, og
  `{x ∈ ℝ}` sier bokstavelig noe som er galt. Ikke blokker, siden det er dokumentert.
- `Løs(abs(x) = x)` og `Løs(sqrt(x^2) = x)` gir «uendelig mange løsninger» i stedet for `x ≥ 0`
  (samme klasse som `floor(x) = 2` i LIMITATIONS). Det samme gjelder `Løs(abs(x - 3) + abs(x + 1) = 4)`
  (svar `-1 ≤ x ≤ 3`). Ulikhetene i samme klasse er L2-C-13.
- `Sum(1/(k(k + 1)); k, 1, n)` står uregnet; `Sum(1/k^2; k, 1, ∞)` avvises (LIMITATIONS).
- Riktige, men tunge former: `Sum(1/2^k; k, 0, n)` gir `2 - 2*(1/2)^(n + 1)`,
  `Faktoriser(0.5x^2 - 2)` gir `(x - 2)*(x + 2)*0.5`, `Polynomdivisjon(x^3, x - 0.5)` gir
  `x^2 + x*0.5 + 0.25`, `KLøs(z^2 = i; z)` gir `±sqrt(i)`.
- Gradmodus er konsistent: `Deriver(sin(x))` gir `π cos(x)/180`, `Grense(sin(x)/x; x, 0)` gir
  `π/180`, `Integral(cos(x); x, 0, 90)` gir `180/π`. Det er riktig for x i grader, men kan
  overraske en R2-lærer som har glemt å bytte til radianer. Ingen endring foreslått.

## Dekket

- Løs: 60 likninger (polynom, rasjonale med falske løsninger, kvadratrøtter, abs, eksponential,
  logaritmer med definisjonsmengde, numeriske), 30 saker for definisjonsmengde, kvadrering og deling,
  20 saker for fullstendighet i numerisk søk, 10 likningssett, 38 ulikheter, 38 trigonometriske
  likninger og ulikheter (radianer og grader, med og uten intervall), 13 likninger med parameter
  (betingelser kontrollert).
- Faktoriser og Utvid (32), Forenkle (4), Polynomdivisjon og Delbrøk (17).
- Derivasjon (40, inkludert f'(a) i knekk og loddrett tangent), ekstremal- og vendepunkter (14),
  tangent, ubestemte og bestemte integraler (60, inkludert uegentlige og divergente), grenser
  (45, ensidige, ±∞, ikke-eksisterende).
- Rekker og følger (55, symbolske grenser, uendelige geometriske med vilkår, sumlikninger).
- Eksakt mot desimal og avrunding (55: blanding av brøk og desimal, store og små tall,
  `Numerisk` med sifre, numerisk modus).
- Gradmodus (45), matriser (22), komplekse tall (25), feilmeldinger (deling på null, ln(0),
  singulære matriser, dimensjoner, divergens).
- Kodelesing: `solve/mod.rs`, `solve/candidates.rs` (numerisk søk, `search`, kontroll av kandidater),
  `solve/inversion.rs` og `solve/forms.rs` (kvadrering, abs, logaritmer, sin/cos-former,
  eksponentialformer: hvilke omforminger som merker kandidaten for kontroll),
  `constraint.rs:282-306` (vilkår for definisjonsmengde per funksjon), `inequality.rs:160-405`
  (ulikheter løses med fortegnsskjema over nullpunkter, nevnerens nullpunkter og grensene for
  definisjonsmengden, og hvert intervall prøves i flere punkter; det ganges ikke gjennom med
  uttrykk som kan skifte fortegn), `series.rs`, `numeric.rs`/`number.rs` (formatering).
  Etter kodelesingen kjørte jeg 65 målrettede saker mot de umerkede stiene (`p8`, `p9`: log med
  tallgrunntall, asin/acos/atan utenfor verdimengden, også i grader, `x^(1/n)` med negativ høyre
  side, `ln(x^2) = 2ln(x + 1)`, abs-summer, ulikheter med nevnere og røtter, bestemte integraler
  med poler og knekker inne i intervallet). Bare L2-C-12 ga galt svar; integraler over poler ble
  meldt som divergente, og `1/(2 + sin(x))` over en periode gir riktig ≈-verdi.

## Ikke dekket

- `LøsODE`, `Taylorpolynom`, `Delbrøk` utover ett tilfelle, `Produkt`, vektorer i CAS.
- `NLøs`/`Nullpunkt` med intervall utover enkelttilfeller.
- Kodelesing av `solve/cases.rs`, `solve/edge.rs` og `integrate/definite.rs`, og resten av
  `constraint.rs`. Disse er bare dekket med svartesting (over).
- Nynorsk og engelsk kommandonavn og meldinger.

## Ikke verifisert

- Alt er kjørt gjennom `gap_runner` (`Session`), ikke i den ekte appen. Hvordan svarene ser ut i
  CAS-visningen (for eksempel om «=»-linjen i L2-C-2 vises sammen med en ≈-linje), har jeg bare
  lest av `ResultLines.tsx`, ikke sett.
- Om kalkulatoren og regnearket bruker samme formatering av store tall som i L2-C-2.
- L2-C-6 er kjørt med `$1` i `gap_runner`; at radreferansen og `Bytt` oppfører seg likt i appen,
  er ikke sett.
- Årsaken i L2-C-12 (hvorfor vilkårene fra `constraint.rs` ikke stopper kandidaten) er ikke sporet.
- Årsaken i L2-C-4: at meldingen kommer fra det globale søket, er lest i koden; hvorfor intervallet
  ikke begrenser det, er ikke sporet.
