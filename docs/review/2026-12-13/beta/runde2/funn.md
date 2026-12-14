# Runde 2: felles funnliste

Kilder: `L1–L5-gpt.md`, `L1–L5-claude.md`, `kryss-gpt-om-claude.md` og `kryss-claude-om-gpt.md`. Main var 3022a5ca da reviewen startet.

**Alvor:** Der modellene var uenige om alvor, har orkestratoren avgjort det (brukerens valg Q3). Regelen er at et funn bare er en blokker hvis en lærer kan treffe det i vanlig bruk og det gir et galt svar som ser riktig ut, eller gir datatap. «Regresjon» betyr at feilen kom med rettingene i runde 1. Ellers fantes den på main.

## R2-CAS: CAS (skolecas-cas, skolecas-api)

| ID | Alvor | Funn | Merknad |
|---|---|---|---|
| L2-G-1 = L2-C-1 | blokker | Sumlikninger med sammensatt grense (`n-1`, `2n`) gir negative eller ikke-hele antall ledd | begge: blokker |
| L2-C-4 | blokker | Et avrundet svar (`N:=8*10^9*1.01^100`) brukes videre som eksakt og får «=» (`N/8 = 2704813830`) | GPT: blokker, Claude: viktig. Orkestratoren: blokker (galt svar med =) |
| L2-C-10 | blokker | Likningssystem mister definisjonsmengden (`y=(x²-1)/(x-1), y=x+1`) | GPT: blokker. Orkestratoren: blokker |
| L2-G-2 | viktig | `100<Sum(2k;k,1,n)<110` gir et intervall uten heltall | GPT: blokker, Claude: viktig |
| L2-G-3 | viktig | Eksakte abs-røtter utenfor det stykkevise søket regnes som nullpunkter med toleranse | GPT: blokker, Claude: viktig |
| L2-G-4 | viktig | `Løs(Sum(…)=110, n>0; n)` avvises (regresjon fra R-CAS) | begge: viktig |
| L2-C-2 | viktig | Et smalt nullintervall i abs-ulikhet gir bare endepunktene (regresjon fra R-CAS) | |
| L2-C-3 | viktig | ≈ viser store heltall med oppdiktede nuller (`2^35 ≈ 34359738370`) | |
| L2-C-5 = L2-G-5 | viktig | Gale sifre nær poler (`tan(89.9999999°)`) slipper gjennom `unreliableDecimal` | |
| L2-C-6 | viktig | `Bytt($1; a=0)` gir «ikke definert» selv om x=0 fortsatt gjelder | |
| L2-C-7 | viktig | Små tall i CAS-svaret skrives med mange nuller, ikke 10^n | henger sammen med B18 U1 |
| L2-G-6 | mindre | `NLøs` godtar en rot som ikke er et heltall som antall ledd | |
| L2-C-8, C-9, C-11, C-12 | mindre | Se `L2-claude.md` | |

Status 2026-12-14: flettet etter to rettingsrunder, siste GPT-kontroll ren. [kode] alle blokkere og viktige funn er rettet, med tester i `crates/skolecas-cas/tests/beta_r2.rs` og `crates/skolecas-api/tests/beta_r2_cas.rs`. Av de mindre er L2-G-6, L2-C-8 og L2-C-9 rettet. To av tre saker i L2-C-11 gir nå `n = 5`. Ikke rettet: L2-C-11 med negativt ledd (`-54`) og L2-C-12 (`Løys`). L2-C-7 er rettet i visningen av CAS-svaret (`skolecas-api/src/format.rs`), ikke i tallene motoren regner videre med. Restene står i E35 i `docs/gjenstar.md`.

Rettingsrunde 1 etter GPT-review av grenen [kode]: med grensen `2n` er det grensen som må være et helt tall (`AritmetiskLedd(3, 4, 2n) = 43` gir `n = 11/2`, også i `NLøs`). `Numerisk` merker svaret som avrundet med et eget nivå (`skolecas_cas::Approximation::Rounded`), som gir `≈` videre uten å runde av på nytt, så `Numerisk(1/3; 15)` beholder 15 sifre, også i numerisk modus. `Numerisk(3*10^12)` gir `3000000000000` som `Numerisk(10^12)`. `Numerisk(x + 1)` er ikke avrundet og får ikke `≈`. Testene: `counts_with_expression_bounds` og `numeric_keeps_what_was_asked`.

Rettingsrunde 2 [kode]: i `NLøs` med grense som uttrykk velges den eksakte kandidaten nærmest den numeriske roten, og kandidater som bryter søkebetingelsene, forkastes (`NLøs(AritmetiskLedd(1, 1, (10000000n)^2) = 1, 0 <= n <= 1; n)` ga `n = -1/10000000`, nå `n = 1/10000000`). Test: `counts_with_expression_bounds`.

## R2-GEO: Geometri og grafikk (skolecas-geo)

Status 2026-12-14: flettet etter to rettingsrunder, med kjente begrensninger (E34 (6) i `docs/gjenstar.md`). Rettet unntatt det som står i `docs/gjenstar.md` (L3-C-6, vinkelverktøyet for linjer, flyttallsradius i kjeglesnitt fra verktøy og sirkel gjennom tre punkter). Rettingsrunde 1 etter GPT-review: like grafer avvises før søket bare når motoren har vist at differansen er null overalt (`x` mot `x + 10^-15·x` gir origo), radius med navn kvadreres eksakt, og snappingen av kvarte omdreininger gjelder bare avrunding fra gradomregning. Rettingsrunde 2: `geo.sameGraphs` bare når begge grafene er én forskrift uten vilkår, bevist definert for alle x, og motoren viser at differansen er null. En lik gren gir de andre punktene (`x` mot `x, x < 10; 2x - 11, x >= 10` gir (11, 11)), og like grafer med ulik definisjonsmengde (`x²/x`, `sqrt(x)^2`, `ln(x²)` mot `2ln x`, `x, x > 100`) gir den nye meldingen `geo.graphsOverlap`.

| ID | Alvor | Funn | Merknad |
|---|---|---|---|
| L3-G-1 = L3-C-2 | blokker | Røring mellom graf og sirkel med desimalradius mister punktet eller forskyver det | begge: blokker. Rettet: r² kvadreres eksakt fra radiusen slik den er skrevet, også i sirkel gjennom et punkt og i kjeglesnitt skrevet som likning |
| L3-C-3 | blokker | `Skjæring` av like grafer (`2^x`, `e^(x ln 2)`) gir 50 falske punkter | begge: blokker. Rettet: motoren melder «null overalt», og figuren gir `geo.sameGraphs` |
| L3-C-5 = L3-G-3 | viktig | `Mangekant(A,B,C,A)` meldes som at den krysser seg selv (regresjon fra R-GEO) | Rettet: like nabohjørner er en kant med lengde null |
| L3-C-4 | viktig | Eksakt skjæring mellom graf og sirkel gjør draing treg (50–180 ms per omregning; regresjon fra R-GEO) | Rettet: under en bevegelse bare numerisk, eksakt ved slipp. Målt 30–1200 ms før, 1–5 ms etter per steg (release, Mac mini) |
| L3-C-1 | viktig | Avrundingsstøy i avledede verdier (`y = 6.1·10^-17`) | Rettet ved kilden: eksakte sin/cos for hele kvarte omdreininger. Andre vinkler (30°) har fortsatt vanlig flyttallsavrunding |
| L3-C-7 | viktig | `Vinkel(linje, linje)` virker ikke i 2D | Rettet for skrevet kommando (0°–90°, som i 3D). Verktøyet står i `docs/gjenstar.md` |
| L3-G-4 = L3-C-8 | mindre | Like grafer blir stående uregnet i CAS uten melding | Claude: mindre. Rettet: CAS-raden gir `geo.sameGraphs` |
| L3-G-2 | mindre | Kryssjekken av mangekanter omgås med beregnede hjørner | Rettet: `(2,1)+(2,2)`, `2*(2,1.5)`, `(8,6)/2` og `-(-4,-3)` kontrolleres |
| L3-C-6 | mindre | Kryssende areal blir `?` uten forklaring i 2D | Ikke rettet, står i `docs/gjenstar.md` |

## R2-WEB: Webappen og filer

| ID | Alvor | Funn | Merknad |
|---|---|---|---|
| L1-G-1 = L5-G-1 = L1-C-03 = L5-C-2 | blokker | Ctrl+S i webappen regner dokumentet som lagret selv om nedlastingen ble avbrutt. Ny eller lukking forkaster arbeidet | begge: blokker. Rettet: «Ble filen lagret?» etter hver lagring i webappen, «Lagret» først etter ja (`saveDocument` i `files.ts`) |
| L5-G-2 = L1-G-3 | viktig | En celle som redigeres uten Enter, går tapt ved omlasting uten varsel | GPT: blokker, Claude: viktig. Rettet: endret celle meldes med `onUnsentEdits`, bare fokus gir ikke varsel |
| L1-C-02 | viktig | En filvelger som åpnes sent (over ca. 5 s), låser motorkøen for godt | Rettet: uten brukeraktivering vises ingen velger, kallet svarer som avbrutt og eleven får beskjed. Rest (4) under |
| L1-C-01 = L5-C-1 | viktig | «Lagre som kopi …» foreslår samme filnavn som filen dialogen advarer mot (skrivebord) | Rettet: «navn (kopi)», og den endrede fila kontrolleres igjen hvis den velges. Mappen: rest (3) under |
| L5-G-4 | viktig | Webappen leser hele filen før størrelsesgrensen sjekkes | Rettet: høyst `MAX_FILE_BYTES` + 1 byte leses |
| L1-G-2 = L5-G-3 | mindre | Topptekst i PDF som ikke er sendt ennå (400 ms), varsles ikke ved lukking | Claude: mindre. Rettet: utkastet meldes med `onUnsentEdits` |
| L5-C-4, C-5, C-6, L1-C-06 | mindre | Lagring uten endring gir «Filen er endret»; UTF-16-CSV; tom gjenoppretting; Ctrl+N i nettleseren | Rettet: C-5 (UTF-16 med merke), C-6 delvis (eleven får melding), L1-C-06 (Ctrl+N vises ikke i webappen). C-4 og resten av C-6: rest (1) og (2) under |

Rester etter R2-WEB (agentens avgrensning, ikke brukerens valg; orkestratoren gir dem nummer i `docs/gjenstar.md`):

1. L5-C-4: Ctrl+S uten endring skriver fila på nytt med ny `metadata.modified`, så en annen økt får «Filen er endret» uten at noe er endret. [forslag] I `Host::save_to`, når disken er lik avtrykket: bygg dokumentet med den gamle `modified` og skriv ikke hvis bytene er like (zip-tidene er faste uten `time`-featuren). Utsatt fordi det rører skrivestien og trenger egen test for at visningsendringer fortsatt lagres. [kode]
2. L5-C-6: når gjenopprettingen i webappen feiler, får eleven nå en melding, men kopien beholdes ikke og tilbys ikke som nedlasting; den tomme motorens kopi erstatter den. [kode]
3. L1-C-01: «Lagre som kopi …» setter ikke mappen i velgeren (`set_directory` i `src-tauri/src/lib.rs`); operativsystemet velger. [kode]
4. L1-C-02: filvelgeren vises fortsatt først når kallet kommer fram i motorkøen; er køen opptatt over ca. 5 s, får eleven «prøv igjen» i stedet for en velger. [forslag] Velg fila før kallet legges i køen, eller vis en dialog med «Velg fil …». [kode]
5. Etter hver lagring i webappen kommer nå et spørsmål (modalt), også ved Ctrl+S. [forslag] Et ikke-modalt varsel kan vurderes hvis lærerne synes det er i veien.
6. `e2e/layout-ux.test.mjs` og `e2e/sheet.test.mjs` har 11 feil i webmodus, likt på main (filene er ikke tilpasset webappen). Kjørt på grenen og på main 2026-12-14.
7. Ikke verifisert: en ekte nettleser med «spør hvor filer skal lagres» og en avbrutt nedlasting (testene lagrer alltid), Firefox og Safari (`pickFile` bruker `cancel`-hendelsen, som eldre Safari mangler).

## R2-STAT: Regneark, statistikk og sannsynlighet

| ID | Alvor | Funn | Merknad |
|---|---|---|---|
| L4-G-02 = L4-C-1 | viktig | Regresjon med ≈ viser store brøker og `2.718281828` | |
| L4-C-2 | viktig | Gradmodus viser `sin(12500000001*x/12500000000)`; verdien er riktig | |
| L4-C-3 = L4-G-04 | viktig | Fordelinger med variabler, i `Sum`, `Zip` og egne funksjoner, blir stående uregnet | |
| L4-C-8 | viktig | CSV med desimalkomma og uten overskrift deles i to kolonner uten varsel | |
| L4-G-01 | mindre | Histogrammet: toleransen for klassegrenser gir feil frekvens ved ekstreme spenn | GPT: blokker, Claude: mindre. Orkestratoren: mindre (konstruerte data) |
| L4-G-03 = L4-C-4, L4-C-5, C-6, C-7, C-9 | mindre | Se rapportene | C-6 er en regresjon fra R-STAT |

### Status etter grenen `t3/fix-r2-stat-findings` (2026-12-14)

Rettet, med test i `crates/skolecas-api/tests/beta_r2_stat.rs` der ikke annet står:
- **L4-C-1 = L4-G-02:** ≈ gir desimaltall og `e` når motoren har regnet svaret med desimaltall (regresjon på heltallsdata eller navngitt liste). Et tall alene vises som før.
- **L4-C-2:** gradmodus regner om til desimaltall etter at π/180 er strøket (`angles::decimal_in_degrees`): `0.5*sin(x)` gir `sin(x)*0.5`. `Derivert(0.5*sin(x))` gir `π*cos(x)*0.002777777778` (riktig, men π står igjen).
- **L4-C-3 = L4-G-04:** fordelinger regnes ut etter innsetting av variabler, også inne i `Sum`, `Zip`, egne funksjoner og sammensatte uttrykk. Rader med fordelinger vises med desimaltall.
- **L4-C-6:** feilmeldingen bruker kodene fra sannsynlighetspanelet (`prob.p`, `prob.sigmaPositive` …), og en liste som argument gir `cas.notList`. `prob.commandParameters` står igjen der panelet ikke har en egen kode.
- **L4-C-8:** CSV der hver linje er to tall med ett komma, gir meldingen `sheet.csvCommaColumns`. Filen leses fortsatt som to kolonner; den tolkes ikke om (test i `tests/sheet.rs`).
- **L4-G-01:** toleransen for klassegrenser er 64·ε·største |grense| (test i `skolecas-num`).
- **L4-C-4:** `R2(pk)` med en navngitt punktliste gir `fit.input`.
- **L4-C-5:** `Histogram` i CAS gir `histogram.forms` (også med navngitte lister), og faste grenser som ikke stiger eller negative frekvenser gir den nye `histogram.groupedValues`, også i algebrafeltet. Verdisjekken gjelder bare ny inntasting (`input_with`, `edit_input_with`): en fil lagret før med et slikt histogram (vist som «?») åpnes fortsatt. Bivirkning av at `cas.notList` nå regnes som en figurfeil i CAS: `Midtpunkt({1,2},(1,1))`, `Linje(…)` og `Mangekant({…})` gir geometriens `geo.arguments` i stedet for `cas.notList`, og `Tekst({1,2})` blir en tekstfigur, som `Tekst(5)`.
- **L4-C-7:** `$C:$C` og `$C:D` leses som hele kolonner (test i `skolecas-sheet/tests/values.rs`).
- **L4-C-9:** kalkulatoren leser `Ans` og `ANS` som `ans`, også med nummer (`Ans1`, `ANS2`) (test i `tests/calculator.rs`).

Ikke rettet:
- **L4-C-7:** `c:c` og `C2:C` gir fortsatt `#SYNTAKS`. Etter kopiering står en hel kolonne som `C$1:C$9999`, ikke `C:C`. Å skrive `X:X` tilbake endrer formelteksten som lagres i dokumentet, så det venter på brukerens valg.
- **L4-C-9:** `falsk` som synonym for `usann` i CAS.
- **L4-C-5:** CAS viser et vellykket histogram som `sted1 = sted1 := Histogram(…)` (navnet to ganger, og «sted»).
- Kalkulatoren regner ikke ut fordelinger inne i `Sum` o.l. (bare CAS-radene).
- `RegPoly` viser `1*x^2` i ≈, som i eksakt modus (fantes på main).

## R2-UI: Skrivebordsappen

| ID | Alvor | Funn |
|---|---|---|
| L1-C-04 | utelatt | Ved Storskjerm, eller 150 % på 1366 × 768, stables CAS og grafikk, og inntastingsfeltet havner under kanten. Brukerens valg 2026-12-13: «nei, ikke viktig» |
| L5-C-3 | viktig | `.skcas` er ikke knyttet til appen, så lærere kan ikke dobbeltklikke en elevfil |
| L1-C-05 | mindre | Zoomstripen dekker navnet på x-aksen ved 535 px høyde |

### Status R2-UI (grenen `t3/tauri-file-association`, 2026-12-14)

- **L5-C-3, rettet i koden.** `fileAssociations` for `skcas` står i `tauri.conf.json`, med en egen macOS-type `no.skolecas.document`. Skallet (`src-tauri/src/launch.rs`) tar fila fra startargumentet (Windows), fra `RunEvent::Opened` (macOS) og fra en ny kopi av appen gjennom `tauri-plugin-single-instance` (Windows; fjernet i R3 Q4 2026-12-14, så hver kopi får eget vindu). Grensesnittet åpner den med samme flyt som Fil > Åpne: eksamensregelen, spørsmålet om ulagrede endringer og `open` i motoren. Stien går ikke gjennom grensesnittet.
  - Agentens valg (forslag): dobbeltklikk mens appen kjører åpner fila i vinduet som er åpent.
  - Agentens valg (forslag): i Windows kan det bare kjøre én SkoleCAS om gangen. Starter læreren appen igjen, kommer vinduet som er åpent fram, så to besvarelser kan ikke stå i hvert sitt vindu. Dev-bygg og installert app deler låsen. Selvtest og e2e slår den av.
  - Agentens valg (forslag): ved oppstart venter fila til spørsmålet om sikkerhetskopien er besvart og innstillingene er lastet.
  - Agentens valg (forslag): flere filer på en gang åpner den første.
  - Agentens valg (forslag): en fil som avvises under eksamen, eller når læreren avbryter spørsmålet om lagring, blir liggende i skallet til neste dobbeltklikk.
  - Verifisert: enhetstester i `launch.rs`. Den ekte appen på macOS er startet tre ganger med en fil som argument (Windows-veien), og fila ble åpnet med innholdet hver gang. Windows-målet er sjekket med clippy.
  - Ikke verifisert: `RunEvent::Opened` (Finder) og pluginen for én kopi er ikke kjørt noe sted; der er bare koden lest. Ingen installasjonspakke (`cargo tauri build`) er bygget, så `Info.plist` og registreringen i Windows er ikke sett. Konfigurasjonen er bare lest av `cargo check`. Ekte dobbeltklikk i Utforsker og Finder krever en installert pakke, i Windows-VM-en og på en Mac.
- **L1-C-05, rettet.** Under 680 px høyde ligger zoomstripen vannrett langs bunnen. Sjekket på skjermbilder fra den ekte appen ved 1093 × 535 (2D, Regneark med graf og 3D) og 900 × 560 (smalt grafikkort).

## Rekkefølge (orkestratoren)

Det kan være maks tre worktrees samtidig. B18 (tierpotens) holder én til den er flettet. Først R2-CAS og R2-GEO, som har fem av seks blokkere. Så R2-WEB, når B18 er flettet. Deretter R2-STAT og R2-UI.
