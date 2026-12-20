# Spor `riktighet` (KR12, T6)

Gren `t3/math-bench-correctness`, fra `main` 45607101. Bare antall, fag, årganger og kommandonavn står her; saker, fasit og rapporter ligger i `~/ATSeland/Pensumbase/arbeid/` (utenfor git).

## Status

Fase 1 (telling) er ferdig 2026-12-19. Fase 2a (G1–G4) og rettingsrunden (R1–R3, Q1) er ferdige og committet, og main er flettet inn. Den venter på PLs fletting. Fase 2b (hull og feilkoder) er ikke startet.

## Ferdig

### Riggene (utenfor git)

- `skolecas-ndla/kjor.py`, `skolecas-gap/kjor.py` og `skolecas-eksamen/kjor.py`:
  - Runneren tas fra `SKOLECAS_RUNNER`.
  - `sigfig` er 10. Appens standard er 3 desimaler, og den ga falske galt.
  - Den gamle modusen `nSolve` er gjort om til `numeric`.
  - `badInput` er en egen klasse. Den ble før talt som panic.
- `skolecas-ndla/rett_syntaks.py`: bruker forslaget i parse-feilen på saker som er skrevet etter eldre inntastingsregler. Det rettet 44 NDLA-saker og 14 gap-saker. Sikkerhetskopi ligger i `saker-backup-2026-12-19/`.
- `skolecas-eksamen/`, som er ny:
  - `trekk_ut.py` henter kandidattekst fra eksamens-PDF, matematikk.net og eksamenssett.no.
  - `BRIEF.md` og `SAKSFORMAT.md` beskriver saksformatet.
  - `oppsummer.py` teller per fag og årgang.
- Kommandoer:
  - Bygg runneren: `cargo build -p setika-api --example rad_runner`.
  - Kjør et sett: `SKOLECAS_RUNNER=<worktree>/target/debug/examples/rad_runner .pixi/envs/default/bin/python -I kjor.py saker/<sett>.jsonl > resultat/<sett>.jsonl`.
  - Tell opp: `python3 oppsummer.py resultat/*.jsonl`.

### Fasit (avvik fra briefen)

Udirs sensorveiledninger for MAT1019/1021/1023/1151 og REA R1/R2/S1/S2 har ingen svar, bare poengveiledning. MAT0015 har ingen sensorveiledning. Fasiten kommer derfor fra løsningsforslag skrevet av mennesker på matematikk.net. For 10 sett finnes bare KI-løsning fra eksamenssett.no, og den er merket `eksamenssett-ki`. 2P-Y høst 2026 har ingen kilde og er utelatt.

### Tall (siste kjøring 2026-12-19, runner bygd fra 45607101)

| Benk | Saker | lik | bare numerisk | galt | hull | feilkode | uavklart | fasit mistenkt |
|---|---|---|---|---|---|---|---|---|
| NDLA | 5636 | 5388 | 96 | 25 | 2 | 51 | 74 | 89 |
| Gap | 833 | 757 | 6 | 2 | 6 | 27 | 35 | – |
| Eksamen (67 sett) | 2220 | 1994 | 145 | 3 | 4 | 32 | 42 | 84 |

`galt` i NDLA og gap er riggens tall. Etter triage er 3 NDLA-saker ekte galt svar og 0 gap-saker. Resten av galt-sakene er riggsammenligning eller fasitfeil.

Eksamen per fag:

| Fag | Saker | galt | hull | feilkode |
|---|---|---|---|---|
| 10. trinn (MAT0015) | 181 | 0 | 0 | 0 |
| 1P | 259 | 0 | 0 | 1 |
| 1T | 246 | 0 | 0 | 1 |
| 2P | 292 | 0 | 0 | 0 |
| 2P-Y | 262 | 1 | 0 | 1 |
| R1 | 254 | 1 | 0 | 8 |
| R2 | 239 | 1 | 1 | 7 |
| S1 | 232 | 0 | 0 | 8 |
| S2 | 255 | 0 | 3 | 6 |

Tallene per årgang står i `skolecas-eksamen/oppsummer.py`.

### Fase 2a: rettinger (committet)

| G | Commit | Årsak og retting | Test |
|---|---|---|---|
| G2 | 6c97271f | Fortegnsskjemaet regnet ut polen i flyttall, og en sum med `ln`-koeffisienter ble et stort tall i stedet for en pol, så polen ble et lukket endepunkt. Nå er et eksakt nullpunkt i nevneren alltid en pol (`setika-cas/src/inequality/sign_chart.rs`). | `setika-cas/tests/riktighet.rs` |
| G4 | 9a4cd125 | `Kommando(...)(a)` gir `parse.callOnResult` i stedet for stille ganging (`setika-expr` parser). `x/y/z([...])` med en skrevet vektor gir koordinaten (lexer og `setika-api` measure). Regelen står i `docs/inntasting.md`. | `setika-expr/tests/call_on_result.rs`, `setika-api` session-test |
| G3 | fe0061c8 | Svaret fra `Deriver` inne i `Løs` ble merket som regnet ut, så betingelsene fra `ln` falt bort. Geo-evaluatoren mistet også definisjonsmengden til en definert funksjon inne i `Deriver`. Begge er rettet (`setika-cas/src/constraint.rs`, `command/mod.rs`, `setika-geo` evaluator). | `setika-cas/tests/riktighet.rs`, `setika-api` session-test |
| G1 | fdbe2346 | En grense på én side søkes i `[a, 10⁶]` med jevne steg på flere enheter, så røtter som ligger tett forsvant. Et intervall bredere enn 10⁴ får nå tette prøver nær origo og endepunktene (`setika-num/src/search/roots.rs`). | `setika-num/tests/search_roots.rs` |

Rettingsrunden (PLs funn fra Codex, R1–R3, og svaret på Q1):

| | Commit | Årsak og retting | Test |
|---|---|---|---|
| R1 (G3) | 7c866f20, dbd0a429 | Betingelsene ble lest fra den ferdige deriverte, der `ln x` som `1/x` har mistet `x > 0`. `derivative_scope` husker funksjonen, og `as_written` leser betingelsene i den også. Det gjelder også den utfoldede funksjonen fra geo. En vakt hindrer at `e^x` leser seg selv; uten vakten rant stakken over, og det var benken som fant det. G2-testen prøver nå polen med et kommandosvar (`Løs(Forenkle(…) > 0)`), fordi den gamle fasiten for `lg` av en brøk var gal. | `setika-cas/tests/riktighet.rs` |
| R2 (G4) | e8241441 | Sjekken lå etter bindingsstyrken, så `2*Deriver(…)(2)` ble ganging. Den står nå foran. | `setika-expr/tests/call_on_result.rs` |
| Q1 (G4) | 77131dd5 | Lexeren gjør `x ( f(…) )` til et kall når kallet er hele argumentet. Geo-evaluatoren gir koordinaten når svaret er en vektor eller et punkt, og ganging ellers. Regelen står i `docs/inntasting.md`. | `call_on_result.rs`, `setika-api` session-test |
| R3 (G1) | 6b89b153 | Et steg på flere enheter kan ha to røtter mellom to prøver selv om `\|f\|` i prøven er stor. I et vidt intervall prøves de 64 dypeste bunnene med `close_pair`. Tiden for 20 vanlige `Løs` med grense på én side er den samme før og etter (debug, 0.28 s), og svarene er like. | `setika-num/tests/search_roots.rs` |

| F1, F2 (G4, kontrollen) | 04778d27 | F1: et koordinatkall som blir ganging, bandt som et kall (`x(f(2))^2` ble `(3x)^2`). Lexeren lager ikke kallet når `^` eller `/` står foran, eller `^`, `!`, `%`, `°` eller hevet skrift står etter. Der blir det ganging som på main. F2: en funksjon eleven har kalt `x`, `y` eller `z`, går foran koordinaten til en skrevet vektor i `measure.rs`. | `call_on_result.rs`, `setika-api` session-test |

Hver test er sjekket: den feiler uten rettingen. Etter F1 og F2 (9b616371, `main` flettet inn) er alle tre benkene kjørt på nytt (`resultat/2a-k/`, `resultat-2a-k/`). Tallene er de samme som i tabellen under, og ingen sak har endret klasse.

Benkene er kjørt på nytt med runneren fra dbd0a429, med `main` flettet inn. Resultatene ligger i `resultat/2a-r/` og `resultat-2a-r/`. Sammenligningen er per sak mot fase 1:

| Benk | Saker | lik | galt | lik → noe annet |
|---|---|---|---|---|
| NDLA | 5646 | 5388 → 5388 | 25 → 34 | 10 lik → galt. Alle er en funksjon med logaritme og en derivert i `Løs`. Svaret er nå avgrenset til definisjonsmengden, og fasiten ser bort fra den (for eksempel nullpunktet til den deriverte i et punkt der `ln` ikke er definert). Det er fasitfeil, ikke regresjoner. |
| Gap | 765 | 687 → 693 | 2 → 2 | ingen |
| Eksamen | 2220 | 1994 → 1996 | 3 → 1 | 1 lik → syntaks. Det er G4: `Kommando(…)(0)` gir en feilkode der stille ganging traff fasit ved et tilfelle. |

Det siste eksamens-galte er én sak der x = 0 er et ekte nullpunkt i endepunktet av intervallet. Fasiten oppgir bare toppunktet, så den er for snever.

Avviket i gap (833 mot 759): 833 er linjer i `resultat/2026-12-19/alle.jsonl`. 74 id-er står to ganger, fordi pilotfilene overlapper fagfilene, så tallet med unike saker er 759. Riktig tall er unike saker, og nå er det 765 i `resultat/2a-r/alle.jsonl` (839 linjer). Tallet 833 i tabellen over er feil telling.

Gap-benken sender nå `space` (riggen er rettet). Den bruker Python-miljøet til NDLA-benken, fordi gap ikke har et eget miljø.

Åpent:
- `Deriver(U)` vist alene viser ikke definisjonsmengden. Det gjelder bare visningen.
- `z(r(4))^2` med en vektorfunksjon `r` er ganging, som på main, fordi potensen står etter. `z(r(4))` alene gir koordinaten.

### Feilklasser til fase 2 (lag)

Galt svar som ser riktig ut:

- **G1** `Løs` med en grense på bare én side finner for få røtter eller ingen. Lag: setika-cas/setika-num.
- **G2** Ulikhet med `lg` i `Løs(Deriver(...)>0)` tar med endepunktet. Med `ln` er svaret riktig. Lag: ulikhetsløseren.
- **G3** `Deriver` mister definisjonsmengden. `Løs(Deriver(f)=0)` gir da røtter utenfor definisjonsmengden eller utenfor intervallet. Lag: setika-cas.
- **G4** `navn(a)` blir stille til multiplikasjon når `navn` ikke er en funksjon. Det gjelder `uttrykk(a)` etter en parentes og `z(punkt)` på et listeverdi-punkt. Svaret er tall eller uttrykk uten feilmelding. Lag: setika-expr/setika-cas.

Hull og feilkode der svar burde komme:

- Trigonometri på arcus-verdier blir ikke forenklet, for eksempel `sin(atan(..))` og `cos(asin(..))`.
- Potenser slås ikke sammen (`4·4^k`), og `e^(k ln x)` blir stående.
- `Sum` med symbolsk øvre grense, og `Sum` med stor N, gir `tooLarge`.
- `Plan` og `Projeksjon` med avledede objekter blir stående uregnet.
- `Løs` med `Normalfordeling`, eller med ukjent inne i et funksjonskall, gir `cannotSolve`.
- `Løs(f(x)=y)` med definisjonsmengde gir `boundUndecided` eller `assumptionForm`.
- `Integral` gir `cannotIntegrate` med symbolsk parameter og på enkelte rotuttrykk.
- `Grense` på `Hvis` med tre deler gir `ifUndecided`, og med en parameter i delegrensen gir den `piecewiseUnsupported`.
- `Midtpunkt` med parameter gir `notPoint`.
- `RegEksp` på negative verdier gir `stats.notPositive`.
- `Kule` fra en likning gir `notRelation`.
- Variabel fra `Løs` kan ikke brukes som tall (`notRelation`).
- Mangler: `IntegralMellom`, `SumUnder`, `Invers(f)` og `erf`. Nye kommandoer krever eierens valg.
- Ytelse: annuitetslikning med `Løs` og `Binomisk`-filter går over 10 s i debug.

### Fase 2b (committet)

| | Commit | Årsak og retting | Test |
|---|---|---|---|
| Binomisk | e552f538 | Kumulativ binomisk summerte brøker ledd for ledd, og n i hundretallet tok over 3 s i debug og gikk ut på tid i benken. Summen regnes nå eksakt som en heltallssum over én nevner (`setika-num/src/commands.rs`, `binomial_cdf`). Samme verdi, under 20 ms. | `a_cumulative_binomial_is_exact_and_quick` i `setika-num` (feiler uten rettingen: 0.62 s mot grensen 0.2 s) |

Sluttkjøring på e552f538 (runneren er bygd fra samme motorkode; commiten skiller seg bare i tallene i en enhetstest og en kommentar): `skolecas-ndla/resultat/2b/`, `skolecas-gap/resultat/2b/`, `skolecas-eksamen/resultat-2b/`. Resultatsiden er `docs/riktighet.md`.

| Benk | Saker | galt fase 1 (rå → etter triage) | galt nå (rå → etter triage) | lik fase 1 → nå | lik → noe annet |
|---|---|---|---|---|---|
| NDLA | 5646 | 25 → 3 | 34 → 0 | 5388 → 5388 | 10 lik → fasit mistenkt (definisjonsmengden, G3) |
| Gap | 765 | 2 → 0 | 2 → 0 | 687 → 694 | ingen |
| Eksamen | 2220 | 3 → 3 | 1 → 0 | 1994 → 1997 | 1 lik → syntaks (G4, `Kommando(…)(0)`) |

Triagen for hånd ligger i `skolecas-eksamen/triage.json` (id, klasse, grunn og svaret som ble gjennomgått) og brukes av `oppsummer.py` for alle tre benkene. Den gjelder bare så lenge svaret er det samme. Klassene: `fasit_mistenkt` 14 (definisjonsmengden, `n` som øvre grense i en sum), `rigg` 15 (rader som mangler en begrensning fra oppgaven eller gir kandidater uten å klassifisere dem (R1 fra PL), endepunkter er ikke ekstremalpunkter etter brukerens valg D20, svar i flere deler der riggen leser det første, punkt mot x-verdi), `hull` 8 (riktig, men uforenklet trigonometri på grad- og arcusverdier). I alle 14 `fasit_mistenkt` er SymPy enig med fasiten, ikke med Setika, så de er gjennomgått for hånd. Den automatiske merkingen (Giac og SymPy, eller Setika og SymPy, mot fasit) gir 90 NDLA og 84 eksamen, ingen av dem galt. `tabell.py` i samme mappe lager tabellene på resultatsiden.

Gjennomgått og ikke rettet (ikke hull):
- `space.pointTimesNumber`, `cas.pointSum`, `pointDifference`, `space.pointAsNormal`: valgt oppførsel for punkt og vektor (`docs/inntasting.md`, `docs/to-flater.md`).
- `cas.noLimit`: grensen på begge sider finnes ikke. SymPy gir grensen på én side.
- `plane.spaceVector`/`spaceValue`: saker i benken som mangler `space`; riggen.
- `cas.unknownCommand`: S21, utenfor kjøringen.

Funnet og ikke rettet:
- Mellomrom som gangetegn inne i et `Løs`-system: rettet i R2.2 under.
- Hull som gjenstår (10 NDLA, hvorav 8 er uforenklet trigonometri; 5 gap; 3 eksamen) og feilkoder (52, 23, 32): `Sum` der indeksen er lik øvre grense, `Plan` med kryssprodukt, `Projeksjon` på plan, funksjonskall som blir stående, `Løs` med ukjent parameter går ut på tid, `Løs` med `Normalfordeling`, `cannotIntegrate`, `assumptionForm`, trigonometri på arcusverdier blir ikke forenklet. Ingen gir galt svar.

### Rettingsrunden for 2b (committet)

| | Commit | Årsak og retting | Test |
|---|---|---|---|
| R1 | 3baad7c8 | To saker flyttet fra `fasit_mistenkt` til `rigg` i `triage.json` (rad uten begrensningen fra oppgaven, og kandidater uten klassifisering). | – |
| R2.1 | 4a05ef87 | sin, cos og tan av arcusverdier og gradverdier ble ikke forenklet. `node/functions.rs`: blandede arcus-funksjoner av en brøk (`sin(acos x)` = `sqrt(1 − x²)` osv.) og kvartomdreininger (`sin(π/2 + asin x)`); `simplify.rs`: Pytagoras for speilede vinkler (`sin²(50°) + sin²(40°)`). | `trigonometry_of_arcus_and_degree_values_is_simplified` |
| R2.2 | ddbd2c1a | En bokstav `Løs` løser for, ble lest som funksjon foran en parentes (`q (1 − q)`), og systemet ga `cannotSolve`. `parser/mod.rs`: en bokstav som er en ukjent i kallet, er alltid en verdi inni kallet. | `setika-expr/tests/solved_variable.rs` |
| R2.3 | c3581708 | `Sum(…; k, 1, k)` ga `cas.seriesBoundsVariable`. `series.rs`: løpevariabelen får nytt navn når en grense nevner den; feilkoden er fjernet. | `a_bound_named_like_the_index_is_the_outer_variable` |
| R2.4 | c3581708 | Annuitetslikningen gikk ut på tid: rasjonale røtter og andregradsfaktorer ble prøvd med eksakt brøkdivisjon. `upoly.rs`: heltallsfiltre før divisjonen. | `large_coefficients_do_not_make_solve_slow` (4.0 s uten, 0.10 s med) |
| R2.4 | 717a2830 | `Løs` og `NLøs` med en fordelingskommando ga `cannotSolve`: den numeriske løseren kjente ikke fordelingene. `numeric.rs`: miljøet regner dem ut; sannhetsordene har flyttet til `setika-num` (`cumulative_flag`). | `solve_with_a_distribution_command` |
| R2.4 | 597f1c75 | Logistisk modell med desimaltall i eksponenten tok 6–9 s og gikk ut på tid i eksamensbenken under last: tredjegradsfaktorer ble prøvd med eksakt divisjon. `upoly.rs`: kandidaten må dele p(2) og p(−2). | `a_logistic_model_with_decimals_is_quick` (1.6 s uten, 0.04 s med) |
| R2.5 | 83259858 | `1 + tan(u)²` ble ikke kjent som den deriverte av `tan(u)`: `cannotIntegrate`. `integrate/mod.rs`: siste utvei skriver `c + tan(u)²` som `c − 1 + 1/cos(u)²`. | `one_plus_tangent_squared_is_the_derivative_of_tangent` |
| R2.5 | 93ec1714 | `n := Kryssprodukt(a, b)` ble bare en CAS-verdi, og `Plan(P, n)` sto uregnet: parseren gjør kallet om til `a × b`, som geo ikke regnet. `geo/vectors.rs`: `u × v` av romvektorer er en vektor i figuren. En rad uten navn får navnet figuren gir (som `Enhetsvektor`). | `a_cross_product_written_as_an_operation_is_a_space_vector`; tre forventninger i `setika-api/tests/it/vectors.rs` endret fra `[…]` til `w = […]` |
| R2.1, kontroll | 116f77dc | Regresjon funnet av Astra: kvartomdreiningen gjorde `sin(π/2 − acos(1.3))` (og `sin(90 − acos(1.3))` i grader) om til `cos(acos(1.3))`, og regelen `cos(acos x) = x` fjernet kallet, så svaret ble 1.3. `node/functions.rs`: `arcus_defined` sjekker at tallet ligger i definisjonsmengden (`|x| ≤ 1` for `asin` og `acos`, alle reelle for `atan`) før kvartomdreiningen og før regelen for samme invers fjerner kallet. Med bokstaver er regelen for samme invers som på `main`. Pytagoras for speilede vinkler gjelder bare rasjonale π-multipler og fjerner ingen arcus-kall; `mixed_inverse` sjekket allerede. | `arcus_outside_its_domain_is_never_removed` (radianer) og `numbers::a_quarter_turn_keeps_arcus_outside_its_domain` i setika-api (grader og radianer); begge feiler uten rettingen. De 524 benksakene med trigonometri eller arcus (NDLA 350, gap 62, eksamen 112) er kjørt på nytt: ingen endret klasse mot 2e. |

Riggen (utenfor git): `space: true` er satt på 3D-sakene i gap-benken som ga `plane.space*`, `crossProduct` eller uregnet funksjonskall (13 id-er, 16 linjer, `skolecas-gap/saker/r2-*.jsonl`). Med `space` regnes de.

Utelatt, med grunn:
- `Løs(…, 0 < a < r; a)` med en parameter som grense gir `assumptionForm`; med `b < k` gir den `boundUndecided`. Å svare krever at løseren gir svar med vilkår på parameteren (`når k > 0`), som er ny logikk og ny svarform. Ikke et galt svar.
- `Integral(sqrt(x² − c·x⁴); x)`: den antideriverte er `−sign(x)(…)^(3/2)/…`; fasiten gjelder bare for x > 0. Motoren nekter med vilje (`defined_at_breaks`).
- `Plan(P, Vektor((0, 0, 0), n))` med `n` en vektor, og `Plan(P, Kryssprodukt(a, b))` skrevet inni kallet, står fortsatt uregnet: `Plan` regner ikke ut vektoruttrykk i argumentene. Med `n := Kryssprodukt(a, b)` på egen rad virker det nå.
- `Projeksjon` på plan: ingen sak i benkene gir det etter at `space` er satt; ikke undersøkt videre.

Sluttkjøring på 597f1c75 (siste motorkode, runneren bygd fra samme commit): `skolecas-ndla/resultat/2e/`, `skolecas-gap/resultat/2e/`, `skolecas-eksamen/resultat-2e/`. Sammenlignet med 2b per sak: ingen sak fra riktig til noe annet, ingen galt. Tabellene i `docs/riktighet.md` er laget på nytt.

| Benk | Saker | riktig 2b → 2e | galt | hull 2b → 2e | feilkode 2b → 2e | Endret |
|---|---|---|---|---|---|---|
| NDLA | 5646 | 5484 → 5494 | 0 → 0 | 10 → 1 | 52 → 51 | hull → lik 9, feilkode → lik 1 |
| Gap | 765 | 700 → 719 | 0 → 0 | 5 → 0 | 23 → 9 | feilkode → lik 13 (riggen: `space`), hull → lik 5, feilkode → bare numerisk 1 |
| Eksamen | 2220 | 2142 → 2150 | 0 → 0 | 3 → 1 | 32 → 26 | feilkode → lik 6, hull → lik 2 |

Hullene som står igjen: NDLA `Plan(P, Vektor((0, 0, 0), n))` med `n` en vektor, og eksamen `Projeksjon(punkt, plan)`. `Projeksjon` er i dag vektor på vektor eller linje; punkt på plan er en ny betydning av kommandoen, som ikke er bygget. Begge viser raden uregnet, ikke et galt svar. De 8 `hull`-sakene i `triage.json` (trigonometri) gir nå riktig svar, så triagen gjelder ikke lenger for dem.

Tester etter fletting av `main` (f6478050): `cargo check --workspace --all-targets`; nextest for setika-num, setika-cas, setika-geo og setika-api grønne; clippy uten advarsler; `pnpm -C ui e2e:files` med de 10 filene `pnpm -C ui affected` peker ut: 110 av 110; `pnpm -C ui smoke`: bestått (11 ok, 0 feil). `e2e:app` er ikke kjørt (ingen endring i `src-tauri/`).

## Pågår

Ingenting. Rettingen etter kontrollen er rapportert til PL.

## Forkastet

- Udirs sensorveiledning som fasit: den har ingen svar (se over).

## Neste handling

Venter på PL: fletting av rettingsrunden for 2b.
