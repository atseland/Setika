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

Status i grenen `t3/fix-r2-cas-findings` [kode]: alle blokkere og viktige funn er rettet, med tester i `crates/skolecas-cas/tests/beta_r2.rs` og `crates/skolecas-api/tests/beta_r2_cas.rs`. Av de mindre er L2-G-6, L2-C-8 og L2-C-9 rettet. To av tre saker i L2-C-11 gir nå `n = 5`. Ikke rettet: L2-C-11 med negativt ledd (`-54`) og L2-C-12 (`Løys`). L2-C-7 er rettet i visningen av CAS-svaret (`skolecas-api/src/format.rs`), ikke i tallene motoren regner videre med. Restene står i E34 i `docs/gjenstar.md`.

Rettingsrunde 1 etter GPT-review av grenen [kode]: med grensen `2n` er det grensen som må være et helt tall (`AritmetiskLedd(3, 4, 2n) = 43` gir `n = 11/2`, også i `NLøs`). `Numerisk` merker svaret som avrundet med et eget nivå (`skolecas_cas::Approximation::Rounded`), som gir `≈` videre uten å runde av på nytt, så `Numerisk(1/3; 15)` beholder 15 sifre, også i numerisk modus. `Numerisk(3*10^12)` gir `3000000000000` som `Numerisk(10^12)`. `Numerisk(x + 1)` er ikke avrundet og får ikke `≈`. Testene: `counts_with_expression_bounds` og `numeric_keeps_what_was_asked`.

## R2-GEO: Geometri og grafikk (skolecas-geo)

| ID | Alvor | Funn | Merknad |
|---|---|---|---|
| L3-G-1 = L3-C-2 | blokker | Røring mellom graf og sirkel med desimalradius mister punktet eller forskyver det | begge: blokker |
| L3-C-3 | blokker | `Skjæring` av like grafer (`2^x`, `e^(x ln 2)`) gir 50 falske punkter | begge: blokker |
| L3-C-5 = L3-G-3 | viktig | `Mangekant(A,B,C,A)` meldes som at den krysser seg selv (regresjon fra R-GEO) | |
| L3-C-4 | viktig | Eksakt skjæring mellom graf og sirkel gjør draing treg (50–180 ms per omregning; regresjon fra R-GEO) | |
| L3-C-1 | viktig | Avrundingsstøy i avledede verdier (`y = 6.1·10^-17`) | |
| L3-C-7 | viktig | `Vinkel(linje, linje)` virker ikke i 2D | |
| L3-G-4 = L3-C-8 | mindre | Like grafer blir stående uregnet i CAS uten melding | Claude: mindre |
| L3-G-2 | mindre | Kryssjekken av mangekanter omgås med beregnede hjørner | Claude: mindre |
| L3-C-6 | mindre | Kryssende areal blir `?` uten forklaring i 2D | |

## R2-WEB: Webappen og filer

| ID | Alvor | Funn | Merknad |
|---|---|---|---|
| L1-G-1 = L5-G-1 = L1-C-03 = L5-C-2 | blokker | Ctrl+S i webappen regner dokumentet som lagret selv om nedlastingen ble avbrutt. Ny eller lukking forkaster arbeidet | begge: blokker |
| L5-G-2 = L1-G-3 | viktig | En celle som redigeres uten Enter, går tapt ved omlasting uten varsel | GPT: blokker, Claude: viktig |
| L1-C-02 | viktig | En filvelger som åpnes sent (over ca. 5 s), låser motorkøen for godt | |
| L1-C-01 = L5-C-1 | viktig | «Lagre som kopi …» foreslår samme filnavn som filen dialogen advarer mot (skrivebord) | |
| L5-G-4 | viktig | Webappen leser hele filen før størrelsesgrensen sjekkes | |
| L1-G-2 = L5-G-3 | mindre | Topptekst i PDF som ikke er sendt ennå (400 ms), varsles ikke ved lukking | Claude: mindre |
| L5-C-4, C-5, C-6, L1-C-06 | mindre | Lagring uten endring gir «Filen er endret»; UTF-16-CSV; tom gjenoppretting; Ctrl+N i nettleseren | |

## R2-STAT: Regneark, statistikk og sannsynlighet

| ID | Alvor | Funn | Merknad |
|---|---|---|---|
| L4-G-02 = L4-C-1 | viktig | Regresjon med ≈ viser store brøker og `2.718281828` | |
| L4-C-2 | viktig | Gradmodus viser `sin(12500000001*x/12500000000)`; verdien er riktig | |
| L4-C-3 = L4-G-04 | viktig | Fordelinger med variabler, i `Sum`, `Zip` og egne funksjoner, blir stående uregnet | |
| L4-C-8 | viktig | CSV med desimalkomma og uten overskrift deles i to kolonner uten varsel | |
| L4-G-01 | mindre | Histogrammet: toleransen for klassegrenser gir feil frekvens ved ekstreme spenn | GPT: blokker, Claude: mindre. Orkestratoren: mindre (konstruerte data) |
| L4-G-03 = L4-C-4, L4-C-5, C-6, C-7, C-9 | mindre | Se rapportene | C-6 er en regresjon fra R-STAT |

## R2-UI: Skrivebordsappen

| ID | Alvor | Funn |
|---|---|---|
| L1-C-04 | viktig | Ved Storskjerm, eller 150 % på 1366 × 768, stables CAS og grafikk, og inntastingsfeltet havner under kanten |
| L5-C-3 | viktig | `.skcas` er ikke knyttet til appen, så lærere kan ikke dobbeltklikke en elevfil |
| L1-C-05 | mindre | Zoomstripen dekker navnet på x-aksen ved 535 px høyde |

## Rekkefølge (orkestratoren)

Det kan være maks tre worktrees samtidig. B18 (tierpotens) holder én til den er flettet. Først R2-CAS og R2-GEO, som har fem av seks blokkere. Så R2-WEB, når B18 er flettet. Deretter R2-STAT og R2-UI.
