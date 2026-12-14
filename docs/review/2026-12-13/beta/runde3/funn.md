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

**Status R3-APP (2026-12-14, grenen `t3/beta-r3-app-funn`, ikke pushet):**
- **T1-G-1 = T3-G-1, rettet [kode, kjørt]:** regnearket melder en endret celle til `onPendingEdits` (`ui/src/components/sheetEditing.ts`). Lagring, «Lagre endringene?», lukking og bytte sender derfor cellen og venter til den er utført, før fila lages. Står markøren i formellinjen, redigeres cellen videre der. Regnearket ber også skallet sjekke grensesnittet før lukking (`check_before_closing`), så et lagret dokument med en celle som ikke er sendt, ikke lukkes rett ut. Testen `sheet.test.mjs` «lagrer det som står i formellinjen uten Enter» var rød før rettingen i skrivebordsmodus og er grønn i både skrivebords- og webmodus.
- **T1-C-6, rettet [kode]:** etter «Gjenopprett» glemmer skallet fila fra dobbeltklikket (`forget_launched`), så det gjenopprettede dokumentet blir stående og «Lagre endringene?» ikke kommer. Valget følger forslaget i T1-claude.md, ikke eksemplet i briefen (å beholde sikkerhetskopien). Dobbeltklikker læreren fila igjen, er «Ikke lagre» et bevisst valg.
- **T1-C-1, bygget, ikke kjørt [kode]:** `.github/workflows/windows-installer.yml` (`workflow_dispatch`) lager NSIS-pakken i release, uten `e2e-webdriver`. Fremgangsmåten for VM-en står i `docs/windows-test.md`, «Installasjonspakken». Kommandoen `cargo tauri build --debug --no-bundle --ci -- --locked` er prøvd på macen.
- **T1-C-2, rettet [kode, kjørt]:** Lagre som, «Lagre som kopi» og PDF ber velgeren starte i dokumentets mappe (`FileChooser::save_path_in`, `set_directory` i `src-tauri/src/lib.rs`). Rust-testene viser at mappen sendes. At velgeren i Windows faktisk åpner der, er ikke prøvd.
- **Q4, bygget, ikke kjørt på Windows [kode]:** `tauri-plugin-single-instance` er fjernet, også fra lisenslisten. Et dobbeltklikk på en `.skcas` mens appen kjører, starter en ny kopi med eget vindu, som åpner fila fra startargumentet. macOS beholder `RunEvent::Opened` (fila går til appen som kjører). Sikkerhetskopiene kolliderer ikke: hver økt har sin egen fil og en lås i operativsystemet (`skolecas_doc::Autosave`, testen `two_live_sessions_keep_their_own_backups`). En kopi etter et krasj låses når en kopi av appen finner den (`orphans` i `crates/skolecas-doc/src/recovery.rs`), og den overtas før spørsmålet om gjenoppretting (`Backup::find`), så to kopier som starter samtidig, kan ikke begge tilby eller slette den. Nylige filer og oppsett deles, og den som skriver sist, vinner. Windows-koden er ikke kompilert på macen (byggeskriptet for Windows feiler der); den bygges først i `python-selftest.yml` eller `windows-installer.yml`.
- **T3-C-3, rettet [kode, kjørt]:** I webappen er første gruppe i Arkiv merket med «Nettleserversjon: ingen sikkerhetskopi, og filer og oppsett huskes ikke. Lagre (last ned) selv.» på nb, nn og en. Teksten må endres når B19 (File System Access) bygges.

**Rester etter R3-APP (ikke rettet, F2):**
- Webappen: etter svaret på «Ble filen lagret?» står markøren i formellinjen, men nye tegn kommer ikke fram før feltet klikkes igjen. Kjørt på grenen med en celle uten endring, der rettingen ikke gjør noe; at det er likt på `main`, er sluttet fra det, ikke kjørt der. Tegnene vises ikke, så ingenting går tapt i det skjulte.
- T1-C-6: kom dobbeltklikket fra en annen fil enn sikkerhetskopien, åpnes den ikke etter «Gjenopprett». Læreren må dobbeltklikke den på nytt.
- T1-C-6 på macOS: er appen alt i gang med gjenopprettet arbeid og læreren dobbeltklikker en fil i Finder, sletter «Ikke lagre» fortsatt både arbeidet og sikkerhetskopien. Rettingen dekker bare dobbeltklikket som startet appen. På Windows åpner dobbeltklikket nå en ny kopi (Q4), så det gjenopprettede arbeidet blir stående i sitt vindu (sluttet fra koden, ikke kjørt). Orkestratoren avgjør om macOS også skal dekkes.
- T1-C-6 er ikke kjørt noe sted: e2e-serveren er ikke appen, og `e2e:app` har ingen test for gjenoppretting. Trinn 2d i T1-claude.md prøver det i VM-en.
- Lukking: testen «lukking med en celle som ikke er sendt» i `sheet.test.mjs` sender lukkeforespørselen slik skallet gjør. Selve vinduslukkingen i appen er ikke prøvd.
- Q4: to kopier som startes nesten samtidig, er ikke prøvd på Windows. Heller ikke at et nytt vindu får fokus foran det gamle.

### R3-CAS: CAS-motoren (skolecas-cas, skolecas-expr)

| ID | Alvor | Funn |
|---|---|---|
| T2-C-1 | blokker | `g:=Deriver(f)` og så `Løs(g(x)=12)` ganger `g` med `x` i stedet for å kalle funksjonen, og svaret blir galt med status ok. Det samme skjer med `p:=RegEksp(…)` og `p(x)`. Fantes før runde 2. |
| T4-C-1 | blokker | `Løs(k*x^2+4x+k=0; x)` og så `Bytt($1; k=0)` gir `{}` i stedet for `x = 0`. Regresjon fra R2-CAS (L2-C-6). |
| T4-G-3 | viktig | Med `m:=12` virker ikke `Løs(Sum(k; k, 1, m*n)=300; n)` og `NLøs(…)`. Regresjon fra R2-CAS. |
| T2-C-5 | viktig | Ukjente eller feilstavede kommandoer (`Nullpunkter(f)`) skrives tilbake med `=` og status ok, uten melding. |
| T2-C-4 | viktig | En vektor laget med `Vektor((3,4))` kan ikke brukes i `u*v` eller `abs(u)`. |

**Status (grenen `t3/beta-r3-cas-fixes`, 2026-12-14):** alle fem er rettet, med tester i `crates/skolecas-api/tests/beta_r3_cas.rs`.
- T2-C-1: et navn definert uten parametre som holder noe annet enn et tall (`g := Deriver(f)`, `p := RegEksp(…)`, `f := x^2 + 1`), kalles i `g(…)`: bokstaven i uttrykket byttes med argumentet, valgt som i `Løs`. Om det er et kall, gjettes fra teksten og radene over, og gjetningen rettes med verdien: i svaret med det motoren regnet ut, og i objektet med verdien regnet ut i figuren. Et navn som holder et tall, er et produkt foran en parentes, som på main: `K := 5000`, `k := f'(1)`, `a := $1` og `s := Sum(…)` (`(s(2))^2` = 12100, `s(2)^2` = 220, `s(x + 1)` tegnes). Etter GPT-kontrollen (`R3-CAS-kontroll-gpt.md`) er F1 til F3 rettet: produktet med `$n` eller en kommando leses av parseren, ikke etterlignet i evaluatoren, og `Kost'(2)` slår opp `Kost`. To frie bokstaver uten `x` (`k := a b`, `k(2)`) gir `fn.notFunction`; på main ga det produktet (agentens valg). `Løs(g = 12)` løser fortsatt for `g`, som på main.
- T4-C-1: når `Bytt` setter inn en verdi der formelen fra `Løs` ikke gjelder (en `≠`-betingelse blir usann), og ingen gren er igjen, gir raden `cas.formulaNotValid` («Svaret gjelder bare når k ≠ 0 …»), ikke `{}`. Det gjelder bare når svaret ellers ville vært tomt. Også `Løs(x/(x-a) = 0; x)` med a = 0 gir nå koden, der `{}` var riktig. Testen i `beta_r1.rs` med a = 10¹² venter nå koden.
- T4-G-3: kjente verdier settes inn i grensene til `Sum` før sjekken av grensene, i `Løs`, `NLøs` og ellers.
- T2-C-5: et kall med form som en kommando (stor forbokstav, minst tre tegn) som verken er en kommando, en innebygd funksjon, et navn fra radene over eller figuren, eller navnet raden selv definerer, gir `cas.unknownCommand`. Sjekken ligger i CAS-radene, ikke i den delte evaluatoren, fordi svar satt inn med `$n` har interne kallnavn.
- T2-C-4: `Vektor((a, b))` regnes som vektoren `(a, b)` i skalarprodukt og `abs`. Fantes før runde 2: `vector.rs` og `skolecas-geo/src/symbolic/` er uendret siden e0e2b101.
- Rester (T2-C-1): en rad som kaller et navn uten parametre (`g(x)`, `2g(x)`, `h(x) := g(x) + 1`), gir riktig svar, men tegnes ikke: objektet leses fra teksten, og `g` har ingen parametre å sette inn. På main ble produktet tegnet, og det var galt. Mattefeltet (`locals_before`) har bare gjetningen fra teksten, så for `s := Sum(…)` kan det vise `s(2)` som kall der raden regner produktet (ikke prøvd).
- Rest (T2-C-5): sjekken gjelder ikke algebrafeltet.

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
- **Én SkoleCAS om gangen på Windows (R2-UI):** avgjort som Q4 (brukerens valg 2026-12-14). Flere kopier kan kjøre igjen, se «Status R3-APP».

## Til `docs/gjenstar.md` (mindre funn, ikke rettet etter T1)

- T1-C-3, T1-C-4, T1-C-5 og T1-C-7.
- T2-C-6 til T2-C-12.
- T3-C-4, T3-C-5 og T3-C-6.
- T4-C-3 til T4-C-6.

## B20

**Status (grenen `t3/include-probability-answers`, 2026-12-14):** bygget etter brukerens valg O3 (2026-12-14): posten i deloppgaven, filformat 3.5. Grafen og hypotesetestene er ikke med (brukerens valg).
- [kode] Knappen «Sett inn i besvarelsen» i sannsynlighetspanelet (`ProbabilityDistribution.tsx`) sender innstillingene som vises, til `probability_post`. Motoren legger en post nederst i 2D-loggen, altså i den siste deloppgaven, der en ny CAS-rad også havner (`Session::cas_add_post`). Posten følger ●/○, Slett og Angre som andre rader.
- [kode] Posten lagrer fordeling, parametre, intervall og grensene (`probability::Post`), i fila som feltet `probability` på CAS-raden (`skolecas-doc`, format 3.5). Inndatateksten skrives ut fra posten, og svaret regnes ut på nytt hver gang loggen regnes (`cas_rows::post_row`). Det lagrede svaret er ikke fasit. Filer i 3.4 og eldre åpnes uendret.
- [kode] Visning i loggen, besvarelsen og PDF-en: «Binomisk(20, 0.3): P(X ≥ 8)» og svaret `≈ 0.2277282026`. `=`/`≈` og antall sifre følger regelen for fordelingskommandoer i CAS (ti sifre). I loggen er posten ikke et felt, har merket «Sannsynlighet» og verken øye eller «Neste steg».
- [kode] `probability_save` beholder panelets siste tilstand som før.
- [kode] Rettet etter GPT-kontrollen (F1, [B20-kontroll-gpt.md](B20-kontroll-gpt.md)): `$n` til en post gir sannsynligheten med full presisjon, som fra fordelingskommandoen, og radene som viser til posten, regnes ut på nytt sammen med den (`cas_rows::pass`). F2 og F3 er ikke rettet.
- Avvik fra briefen: eksempelet «≈ 0,2277» får ikke komma eller fire sifre. Dokumentet har ingen innstilling for desimaltegn (CAS viser `.`), og CAS-regelen gir ti sifre.
- Tester: `probability_posts.rs` i skolecas-api (lagring, omregning, 3.4-fil uendret, ●/○, angre, glider, slettet parameter), utvidet `every_row_choice_survives_the_tag` og e2e i `besvarelse.test.mjs` (to poster i to deloppgaver, besvarelsen, PDF-forhåndsvisningen, lagre og åpne).
