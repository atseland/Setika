# Runde 3: felles liste og triage (T5)

Reviewet commit: a80c35b1. Rapportene er `T1`–`T4` fra GPT og Claude i denne mappen. Triagen er gjort av orkestratoren 2026-12-14 etter T1, T2, T3 og T5 i `../README.md`.

Reglene som gjelder:
- Bare blokkere og viktige funn i vanlig bruk rettes.
- Kanttilfeller rettes bare når følgen er datatap, en ødelagt fil eller et sikkerhetshull.
- Mindre funn går rett til `docs/gjenstar.md`.

Det ble ikke kjørt noen egen krysskontroll i denne runden. Der begge modellene fant det samme, står begge ID-ene.

## Rettes

### R3-APP: skrivebordsappen, regnearket og webappen (ui/, src-tauri/, .github/)

| ID | Alvor | Funn |
|---|---|---|
| T1-G-1 = T3-G-1 | blokker | Teksten i formellinjen sendes ikke inn ved Ctrl+S, ved lukking eller før nedlastingen i webappen. Den lagrede filen mangler da den siste redigeringen. Fantes før, men bekreftelsen fra R2-WEB sender inn først etter at filen er laget. |
| T1-C-6 | blokker (kanttilfelle, datatap) | Etter et krasj velger læreren Gjenopprett og dobbeltklikker deretter en fil. Svarer læreren «Ikke lagre», er det gjenopprettede arbeidet borte. Regresjon fra R2-UI. |
| T1-C-1 | blokker for T3 | Repoet kan ikke lage en installasjonspakke for Windows. Uten den kan installasjon og dobbeltklikk ikke prøves. |
| T1-C-2 | viktig | Lagre som, PDF og «Lagre som kopi» starter ikke i dokumentets mappe. Dobbeltklikk gjør dette vanligere. Retter også E36 (3). |
| T3-C-3 | viktig | Webappen sier ingen steder at den mangler sikkerhetskopi, nylige filer og husket oppsett. Dette er den minste dempingen av V1 og V2. |

### R3-CAS: CAS-motoren (skolecas-cas, skolecas-expr)

| ID | Alvor | Funn |
|---|---|---|
| T2-C-1 | blokker | `g:=Deriver(f)` og så `Løs(g(x)=12)` ganger `g` med `x` i stedet for å kalle funksjonen, og svaret blir galt med status ok. Det samme skjer med `p:=RegEksp(…)` og `p(x)`. Fantes før runde 2. |
| T4-C-1 | blokker | `Løs(k*x^2+4x+k=0; x)` og så `Bytt($1; k=0)` gir `{}` i stedet for `x = 0`. Regresjon fra R2-CAS (L2-C-6). |
| T4-G-3 | viktig | Med `m:=12` virker ikke `Løs(Sum(k; k, 1, m*n)=300; n)` og `NLøs(…)`. Regresjon fra R2-CAS. |
| T2-C-5 | viktig | Ukjente eller feilstavede kommandoer (`Nullpunkter(f)`) skrives tilbake med `=` og status ok, uten melding. |
| T2-C-4 | viktig | En vektor laget med `Vektor((3,4))` kan ikke brukes i `u*v` eller `abs(u)`. |

### R3-STATGEO: sannsynlighet og geometri i API-laget (skolecas-api/probability.rs, skolecas-geo)

| ID | Alvor | Funn |
|---|---|---|
| T2-G-1 = T4-G-1 | blokker | En fordeling inne i `Sum` eller med variabler rundes til 10 sifre før den regnes videre. `1-Binomisk(n,0.25,19,true)` blir `0`, og to like summer sammenlignes som ulike. Regresjon fra R2-STAT. |
| T4-G-2 | blokker | Fordelinger med en vinkelfunksjon av en variabel omregnes til grader to ganger i gradmodus. Regresjon fra R2-STAT. |
| T4-C-2 | blokker | `Vinkel` mellom to linjestykker eller stråler gir den spisse vinkelen også når vinkelen i hjørnet er stump. Regresjon fra R2-GEO (L3-C-7). |
| T2-C-2 | viktig | Med vinkelenheten Standard står `Vinkel(B,A,C)` i CAS som `≈ 0.98` uten enhet, mens figuren viser 56.31°. |

**Status (grenen `t3/r3-statgeo-rettinger`, 2026-12-14):** alle fire er rettet, med tester i `crates/skolecas-api/tests/beta_r3_statgeo.rs` og `crates/skolecas-geo/tests/lists_vectors.rs`.
- T2-G-1 = T4-G-1: en fordeling regnes videre med alle sifrene flyttallet har, og visningen har ti. Et avrundet svar har `≈`, også `Binomisk(20,0.25,4,sann)` alene. `$1==$2` gir `≈ true`; `≈` kommer av regelen for rader som bygger på avrundede svar (L2-C-4). Svarene er ikke like i hvert bit (`$1-$2` gir `-1.6*10^-15`); `==` mellom desimaltall har en toleranse fra før, som også gjør `0.41484150253==0.41484150254` sann. Fasiten i `cas_rows_golden.json` er skrevet på nytt: bare `=` til `≈` på fordelingsrader.
- T4-G-2: i gradmodus skrives uttrykket i grader før det regnes ut. Det gjelder også raden med bare tall, der `Normal(asin(0.5),5,30,true)` ga ≈ 0 fordi `asin` ble regnet om to ganger. Det fantes på main.
- T4-C-2: regelen for 0° til 90° gjelder bare når en linje er med (`Linje` mot `Linje`, et linjestykke, en stråle eller en vektor). To linjestykker eller stråler uten en linje, og et linjestykke eller en stråle mot en vektor, avvises med `expect.angle`, som før L3-C-7 (agentens valg).
- T2-C-2: en vinkelrad i Standard viser gradene til vinkelen i figuren. Radene under regner fortsatt med radianene. Testen i `cas_names.rs`, som ventet radianer i Standard, er endret.
- Rester: i 3D gir `Vinkel` mellom to linjestykker fortsatt den spisse vinkelen (`space/measure.rs`, `Straight` mot `Straight`). Det er ikke rettet her. En rett vinkel i Standard står som `≈ 90°`, mens gradmodus viser `→ 90°`.

## Til brukeren (produktvalg, ikke rettet)

- **V1 (webappen husker ingenting, T3-C-1):** krasjer nettleseren eller kaster den ut fanen, er arbeidet siden siste nedlasting borte. Det er datatap, men V1 er et åpent valg for brukeren. T3-C-3 rettes som demping.
- **V2 (filnavn i webappen, T3-C-2):** Chrome og Edge spør ikke om navn med standardoppsettet. Nettleseren legger til «(1)», og læreren åpner den gamle filen dagen etter.
- **T2-C-3:** ingenting fra sannsynlighetspanelet kommer med i besvarelsen eller PDF-en.
- **Én SkoleCAS om gangen på Windows (R2-UI):** to besvarelser kan ikke stå i hvert sitt vindu.

## Til `docs/gjenstar.md` (mindre funn, ikke rettet etter T1)

- T1-C-3, T1-C-4, T1-C-5 og T1-C-7.
- T2-C-6 til T2-C-12.
- T3-C-4, T3-C-5 og T3-C-6.
- T4-C-3 til T4-C-6.

## B20

**Status (grenen `t3/include-probability-answers`, 2026-12-14):** ikke bygget. Venter på valg fra brukeren, fordi veien som følger mønsteret for vedlegg krever en endring i filformatet.
- [kode] Besvarelsen får innhold utenom CAS-radene bare som vedlegg per oppgave: `Task::attach_sheet` og `Task::attach_python` (filformat 3.3) gjennom `answer_view` til `delivered` (`delivery.rs`) og blokkene i `DeliveryPages.tsx`.
- [kode] Panelet lagrer én tilstand per oppgave (`Task::probability`). Et vedlegg viser derfor bare den siste utregningen, og det hører ikke til en deloppgave.
- [kode] Grafen i panelet tegnes på canvas i grensesnittet (`ProbabilityChart.tsx`). Figurene i PDF-en er SVG fra motoren, så grafen er ikke en enkel kopi av mønsteret.
- O1 (agentens forslag): vedlegget «Sannsynlighet» ved siden av Regneark og Python. Motoren regner ut panelets innstillinger på nytt når besvarelsen lages, så alle tre intervalltypene kommer med. Det krever det nye feltet `attachProbability` i oppgaven (filformat 3.5).
- O2: «Sett inn i CAS» i panelet for alle tre intervalltypene. Det krever ingen formatendring, gir flere utregninger og hører til deloppgaven. PDF-en viser da kommandoen (`1 - Binomisk(20, 0.3, 7, sann)`), ikke `P(X ≥ 8)`.
