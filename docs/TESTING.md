# Testregime for Setika

**Status (oppdatert 2026-12-13):** delvis innført; resten er forslag. Gjeldende regler for testkjøring står i `CLAUDE.md` under «Tester», og de går foran dette dokumentet der de er uenige. Åpne punkter står også i [gjenstar.md](gjenstar.md) (B1, B5).

**Innført og sjekket i repoet 2026-12-09:**
- e2e-vakta i `.claude/hooks/agent-guard.sh`: hele suiten og `--på-nytt` krever `# godkjent-av-bruker`, og e2e startet direkte med `node` nektes. Sperren mot samme fil på samme kode (2026-12-08) er erstattet av køens lagrede resultat (2026-12-09).
- `cargo nextest run -p <crate>` og `cargo test --doc -p <crate>` for berørt crate (brukerens valg 2026-12-08, `CLAUDE.md`).
- T2: fem e2e-filer samtidig, og testserveren bygges én gang per kjøring (`ui/e2e/global-setup.mjs`, brukerens valg 2026-12-08). Full kjøring er ikke målt på nytt.
- Køen og det lagrede resultatet: `pnpm e2e`-skriptene går gjennom `maskin/bin/testkjor.py`; samme kode og kommando gir det lagrede resultatet (brukerens valg 2026-12-09).
- Trace ved feil i `ui/e2e/harness.mjs`, og `a11y` delt i `a11y` og `a11y-axe`.
- `pnpm -C ui e2e:app`: alle `ui/e2e-app/*.test.mjs` (røyktest, gjennomgang, PDF, oppgaver, aksenavn, vektorfunksjoner i 3D, vindusbytte, én kopi; 44 tester på Mac 2026-12-16: 42 i full kjøring, og de to for vektorfunksjoner i 3D kjørt for seg av orkestratoren, 2 av 2 bestått på commit 4700deb6 med pikselkontrollen av WebGL) mot den ekte Tauri-appen (WKWebView), med featuren `e2e-webdriver` (bare debug-bygg). Kjøres i tillegg til L4. `ui/e2e-app` kjøres også i en Windows 11-VM på hermes ([windows-test.md](windows-test.md)).
- `pnpm -C ui e2e:dev <filer>`: e2e mot utviklingsbygget (`build:dev`, `E2E_SOLID_DEV=1`), der Solid 2-diagnostikk som `STRICT_READ_UNTRACKED` blir konsollfeil og feiler testen (S11). Brukes når en endring rører reaktiviteten i UI-et.
- `pnpm -C ui e2e:ekte <nettleser>` (W25, 2026-12-15; `safari` eller `firefox`): webappen (`build:web`) i ekte Firefox (geckodriver) og ekte Safari (safaridriver) gjennom WebDriver og WebdriverIO. **Ikke i pre-push (G3).** Se «Ekte Safari og Firefox» under. Status: Firefox kjørt, 15 av 15 bestått (47 s); Safari er skrevet for, men ikke kjørt, fordi Safari kjørte på maskinen (se under).
- `pnpm -C ui a11y:voiceover` (W24, 2026-12-15): skjermlesertester som starter VoiceOver og leser det den sier med AppleScript, mot den ekte appen (egen liten modul, ingen Guidepup). **Ikke i pre-push (G3) ennå.** Se «Skjermleser (VoiceOver)» under. Status: kjørt mot VoiceOver på Mac mini-en 2026-12-15 (B29, E72). Første kjøring ga 7 av 8 (feltnavnet ble ikke hørt), andre kjøring 8 av 8 etter at testen flytter fokus ut før den leser navnet; årsaken er ikke verifisert, så den testen kan være ustabil.

**G3-hooken** aktiveres med `git config core.hooksPath .githooks`. Etter fmt, bygg, Clippy, nextest og dokumentasjonstestene kjører den `pnpm -C ui python:core`, `pnpm -C ui unit`, `pnpm -C ui smoke` og `pnpm -C ui e2e:app`. Røyktesten krever elleve beståtte elevflyter i hver nettleser, inkludert eksamen og tilgjengelighet. Se `ui/e2e/smoke.mjs`.

**Brukerens valg 2026-12-12** (svaret «Enig med alle anbefalingene dine» på V-listen, V4a, V4d, V4f og V4g). Lagret fasit, Vitest uten jsdom, testvalg fra endrede stier og røyktest i to nettlesere er innført. LP er lagt til i G3. Se [oppfølgingen av testgjennomgangen](review/2026-12-08/tester/README.md).

Forslaget er gjennomgått mot koden av to andre modeller samme dag (GPT-6.2 Astra og Gemini 4 Neon), og funnene er ført inn.

Dokumentet er skrevet for agenter som skal gå gjennom testene som finnes, og for agenter som skriver nye.

## Valg og hvem som tok dem

| Valg | Tatt av | Status |
|---|---|---|
| Full e2e kjøres bare når brukeren ber om det. Ingen nattlig kjøring. | brukeren | bestemt |
| Agentene kjører bare testene som er berørt av endringen. | brukeren | bestemt (`CLAUDE.md`) |
| Samme kode og kommando gir det lagrede resultatet fra køen; hele suiten og `--på-nytt` krever `# godkjent-av-bruker`. | brukeren (2026-12-08, endret 2026-12-09) | bestemt, bygget (`agent-guard.sh`, `testkjor.py`) |
| GIAC eller SymPy kan brukes som fasit for matematisk riktighet. GIAC er antatt raskest. | brukeren | bestemt |
| G3 (før push) håndheves med en hook. | brukeren | bestemt, bygget (`.githooks/pre-push`) |
| LU, to nettlesere og appen i G3 | brukeren | bygget, se `.githooks/pre-push` |
| Appen skal støtte Windows og macOS ved lansering (Q7). | brukeren | bestemt |
| Tester på Windows/WebView2 mangler og er et hull (H4). | brukeren | bestemt |
| Windows-appen testes i GitHub Actions hvis kjøringen kommer i gang med en gang, ellers finnes en annen løsning (Q8). | brukeren | bestemt, bygget: Actions bygger appen, VM-en på hermes kjører `ui/e2e-app` ([windows-test.md](windows-test.md)) |
| Røyktesten kjøres i Chromium og WebKit lokalt. | brukeren | bygget i `smoke.mjs` |
| Fasit lagres i repoet (V4a). SymPy som kilde er agentens valg. | brukeren | første sett i `integrals.tsv` |
| Måling av faktiske tider før regimet innføres. | brukeren | ikke nå. e2e-tid per fil er likevel målt utenom Python, se avsnitt 6. |
| T1: en tabell fra endrede stier til e2e-filer avgjør hva «berørt» betyr. | agenten foreslo, brukeren valgte 2026-12-12 (V4d) | bygget (`pnpm -C ui affected`) |
| T2: flere e2e-filer samtidig (forslaget var to; innført som fem, avsnitt 3). | agenten foreslo, brukeren valgte 2026-12-08 | innført; stabilitet under last målt bare én gang (Q9) |
| T3: én integrasjonstest-binær per crate. | agenten | forslag, måles først |
| LU med Vitest uten jsdom | brukeren | bygget |
| Lag, merkelapper, budsjetter og prosessen under. | agenten | forslag |

## 1. Prinsipp

1. Hver risiko testes på det laveste laget som kan fange den, og bare der. Er samme oppførsel testet på to lag, skal grunnen stå i testen.
2. Samme kode testes én gang. Utdata sendes til en fil og leses derfra.
3. Testingen blir raskere ved å flytte og velge tester, aldri ved å svekke dem. Reglene som hindrer det står i avsnitt 4.

Bakgrunn: full e2e ble kjørt 130–160 ganger på to døgn, ofte to til fire ganger på samme kode. Problemet var gjentatte kjøringer, ikke først og fremst at suiten er treg.

## 2. Lag

| Lag | Hører hjemme | Hører ikke hjemme | Budsjett (forslag) |
|---|---|---|---|
| L1 Rust-enhet | rene funksjoner, parser, feilkoder, lagrede filer, tidsavbrudd | I/O, UI | ms per test |
| L2 Fasit og egenskaper | matematisk riktighet mot GIAC/SymPy | koblingen til UI | sekunder per crate |
| L3 Kontrakt | DTO-er, generert TS, kommandoregister, i18n-koder | logikk | sekunder |
| LP Python uten UI | kjøring, sandkasse, pakker, filer i Python-delen | visning i UI | sekunder |
| LU UI-logikk uten nettleser | rene funksjoner i `ui/src` (tekst- og formelbehandling, tilstand) | layout, KaTeX-gjengivelse, canvas, fokus | sekunder i alt |
| L4 e2e | brukerflyt og kobling, ett eksempel per flyt | matematisk riktighet utover ett eksempel | hele suiten under 5 min |

### L1 Rust-enhet
- **Parser:** `parse(print(x)) == x`, desimalkomma og implisitt multiplikasjon. En fuzz-test sjekker at parseren aldri krasjer.
- **Lagrede filer:** et dokument lagret av dagens app skal åpnes og gi samme innhold (rundtur). Det finnes ingen eldre filer som skal kunne åpnes før appen er signert for Mac (CLAUDE.md); en fil med nyere hovedversjon eller eldre enn 3.x avvises med en melding.
- **Heng:** tunge eller patologiske uttrykk gir svar eller en tidsavbruddsfeil innen fast tid.
- **Feilkoder:** `msg!`-sjekken som finnes i dag.

### L2 Fasit og egenskaper
- **Fasittabeller:** input og forventet svar per kommando. Hver kommando i `COMMANDS` har minst én rad, og en test feiler hvis den mangler.
- **Tabell framfor mange testfunksjoner:** ett nytt tilfelle er én ny rad, ikke en ny `#[test]` eller en ny e2e-test. `crates/setika-cas/tests/corpus/` er et slikt sett i dag og kan bygges ut.
- **Sammenligning med GIAC/SymPy:** svaret skal være matematisk likt, ikke ha lik tekst. Det betyr at differansen forenkles til 0, eller at verdiene er like i tilfeldige punkter. GeoGebra bruker GIAC, så vi sammenligner aldri hvordan svaret skrives (clean room).
- **Egenskapstester:** regler som gjelder for alle input. En løsning satt inn i likningen gjør den sann, den deriverte av et integral gir uttrykket tilbake, og like uttrykk har samme verdi i tilfeldige punkter.
- **Avvik fra fasiten:** når vi og fasiten er uenige, føres tilfellet i en liste over kjente avvik med begrunnelse. Det skal ikke slettes stille.
- **Q4.** Regenerer med `uv run crates/setika-cas/tests/data/integrals.py`. SymPy er versjonsfestet i skriptet. `arc_length.rs` leser bare TSV-filen og sjekker matematisk likhet ved ulik skrivemåte.

### L3 Kontrakt
- I en gate kjøres `cargo test -p setika-api --test contract` uten `UPDATE_TS`. Da feiler testen når `ui/src/generated/` ikke stemmer med Rust. Med `UPDATE_TS=1` skrives filene på nytt uten sammenligning, så den varianten er bare for å oppdatere dem.
- Kommandoregisteret og feilkodene på nb, nn og en skal være komplette.

### LP Python uten UI
Brukerens valg er å kjøre LP før push av main. Etter `pnpm -C ui pyodide` eller UI-bygget
kjører `pnpm -C ui python:core` faste testprogrammer med lokal Pyodide, NumPy og SciPy i Node.
Hjelpeeksemplene fordeles av `needsBrowser` i `python-examples.mjs`. Eksempler med inndata eller grafikk kjøres i nettleseren.
Testene dekker navnerom, modulbytte, filer, avbrudd, feilmeldinger og skilpaddegeometri.
En egen prosess tester `lockDown` med en simulert worker. Nettleserens faktiske sperrer og
visningen testes fortsatt i nettleseren og appen. Kjør bare testkode i Node.

### LU UI-logikk uten nettleser
- `pnpm -C ui unit` kjører kølogikk, språk, Python-hjelp og delte UI-regler fra `ui/unit/` med Vitest i Node.
- **Hvorfor `node --test` ikke rekker:** Node leser ikke `.tsx`, og heller ikke `.ts`-filer som importerer andre filer uten filendelse (`from "../api"`), slik koden i `ui/src` gjør. `backend/queue.ts` virker fordi den ikke importerer noe lokalt. Kontrollert 2026-12-08 på `graphics/pointer.ts` og `components/common/Formula.tsx`.
- Bruk Vitest til ren logikk. Oppførsel som avhenger av en nettleser prøves i L4.

- Komponenttester i et simulert nettlesermiljø (jsdom med Solid Testing Library) og Vitests nettlesermodus tas bare inn når et konkret behov er vist. jsdom viser ikke layout, KaTeX-gjengivelse eller canvas, så slike sjekker blir i L4.

### L4 e2e
- Én test per brukerflyt. Den viser at motor og UI henger sammen, ikke at matematikken er riktig.
- **Slik er den bygget i dag:** 55 testfiler i `ui/e2e/` (2026-12-13). Playwright brukes som bibliotek under `node --test`. De fleste filene starter sin egen testserver på en ledig port, sin egen arbeidsmappe og sin egen nettleser, og hver test får en ny nettleserkontekst (`ui/e2e/harness.mjs`). Python-filene gjenbruker til dels konteksten (`python-harness.mjs`). Oppsettet venter på tilstand, ikke på tid. Unntak som skal rettes: faste ventinger i `python-ui`, `python-members`, `python-view`, `python-sandbox` og `python-packages` (opptil 4 s), og én pause på 50 ms i `a11y`.
- **Røyktest (bygget, `pnpm -C ui smoke`):** `ui/e2e/smoke.mjs` kjører én navngitt test per område (cas, numbers, cas-tools, space, sheet, probability, python-runtime, settings, files, shell, a11y) i Chromium og så i WebKit. En test som mangler, er omdøpt eller hoppes over, gir feil. 62 s målt 2026-12-13.
- **Faste e2e-tester som alltid er med i røyktesten:**
  - eksamensmodus: så lenge den er avskrudd (brukerens valg 2026-12-07, `EXAM_MODE_ENABLED` i `crates/setika-api/src/contract.rs`), brukes testen i `shell.test.mjs` som sjekker at menyvalget er borte og at motoren avviser start. Testen av aktiv eksamen i `settings.test.mjs` hoppes over nå og teller ikke. Når modusen slås på, byttes den inn igjen.
  - a11y-sjekkene for skjermene som endres
  - En røyktest som hoppes over, regnes som feilet. Røykkjøringen skal vise at hver obligatorisk test faktisk besto.
- **T2, flere filer samtidig (innført 2026-12-08, brukerens valg):** `pnpm e2e` og `pnpm e2e:files <filer>` kjører fem filer samtidig (`--test-concurrency=5`; `E2E_CONCURRENCY` overstyrer i `shard.mjs`, CI bruker 2; WebKit og stress går fortsatt én om gangen). Før: én om gangen. Serverne har egen port og arbeidsmappe. Målt på 10 filer (82 tester): 452 s én om gangen, 177 s med 3 samtidig, 114 s med 5 samtidig, alle bestått, og tiden per fil var uendret. Taket er den lengste fila. Én kjøring med parallelle filer teller som én e2e-kjøring (brukerens valg, `CLAUDE.md`). Testserveren bygges én gang per kjøring (`ui/e2e/global-setup.mjs` setter `E2E_SERVER_BIN`). Stabilitet under last er bare prøvd én gang per nivå.
  - **Trace ved feil (2026-12-08, oppgave godkjent av brukeren; standard på er agentens valg etter målingen):** `harness.mjs` tar opp hver test med Playwrights tracing (skjermbilder og DOM-øyeblikksbilder) og lagrer opptaket bare når testen feiler, i `ui/e2e-traces/<fil>-<testnavn>.zip` (ikke i git). Stien skrives i testutdataene (`trace: …`). Åpne det med `pnpm -C ui exec playwright-core show-trace <zip>`. `E2E_TRACE=0` slår det av. Ekstra tid: se «Målt 2026-12-08» i avsnitt 6.
  - **Fra review 2026-12-08:** skjermbildene i `/tmp` og byggingen av testserveren per fil er rettet (sjekket 2026-12-10: `cas.test.mjs` skriver ikke til `/tmp`, serveren bygges i `global-setup.mjs`). Ikke kontrollert: om to kalde bygg kan ødelegge hverandres Pyodide-cache (`ui/scripts/fetch-pyodide.mjs`).
- **Plattform (H4):** appen skal støtte Windows og macOS. e2e starter motoren bak en testserver og kjører grensesnittet i en hodeløs nettleser, ikke i Tauri. Standard er Chromium, samme motor som WebView2 på Windows. `E2E_BROWSER=webkit` gir WebKit, nærmest WKWebView på macOS (`ui/e2e/harness.mjs`). Begge kan kjøres lokalt på macen.
  - Røyktesten kjøres i både Chromium og WebKit (`smoke.mjs`, brukerens valg V4g 2026-12-12).
  - **Det dette ikke dekker:** selve Windows-appen, altså Tauri-skallet, WebView2-isolering (COOP/COEP), filstier og dialoger, skrifter og skalering, og Python i appen. `python-selftest.yml` bygger Windows-appen og kjører Python-selvtesten på `windows-latest` (startes for hånd), og `ui/e2e-app` kjøres mot appen i en Windows 11-VM på hermes ([windows-test.md](windows-test.md)). Åpne-dialogen og stor tekst er prøvd i VM-en. Fysisk PC med Windows-skjermskalering gjenstår (B5 i [gjenstar.md](gjenstar.md)).
  - **Alternativ hvis Actions er for tregt:** en Windows 11 ARM-VM på macen, eventuelt som self-hosted runner. Raskere å starte, men trenger 4–8 GB av macens 24 GB og må vedlikeholdes.

## 3. Gates

| Gate | Når | Innhold | Håndheving |
|---|---|---|---|
| G1 | commit | `cargo fmt --all`, `cargo check` | forslag: hook |
| G2 | agenten melder ferdig | `cargo nextest run` og `cargo test --doc` for berørt crate, clippy, kontrakt, `pnpm -C ui build`, berørte e2e-filer | agentens ansvar. Samme kode gir det lagrede resultatet fra køen (`testkjor.py`). |
| G3 | før push av `main` | alle Rust-tester (L1–L3), LP, LU og røyktesten; i hooken også fmt, clippy og `pnpm -C ui build` | `.githooks/pre-push` (brukerens valg), se under |
| Full | når brukeren ber om det | alle e2e-filer | `agent-guard.sh` krever `# godkjent-av-bruker` |

**G3-hooken (`.githooks/pre-push`):** slås på per klon med `git config core.hooksPath .githooks` (ikke globalt; det slår av hooks i `.git/hooks`, der det bare ligger eksempelfiler). Den sjekker bare push til `main`; andre grener slipper gjennom. Commiten som pushes må være `HEAD`, og sporede filer må være uendret, fordi hooken tester arbeidstreet (agentens valg). Stegene, billigst først: `cargo fmt --all --check`, `pnpm -C ui build` (Biome, oxlint, tsc), clippy med `-D warnings`, `cargo nextest run --workspace` (kontrakten med, uten `UPDATE_TS`), `cargo test --doc --workspace`, `pnpm -C ui python:core`, `pnpm -C ui unit`, `pnpm -C ui smoke` og `pnpm -C ui e2e:app`. e2e går gjennom køen og gir lagret resultat på samme kode, også en lagret feil: den kjøres bare om igjen med ny kode eller `--på-nytt` (brukerens ord). En commit som har bestått, hoppes over (`<git-common-dir>/pre-push/ok-<sha>`, agentens valg); loggene ligger i samme mappe. Ved feil skrives halen av loggen (cargo, pnpm) eller hele køsammendraget (e2e) og stien. Kode 75 betyr at køen er full, ikke en testfeil. Målt 2026-12-11 med varm cargo-target i en worktree: 85–151 s uten lagrede testresultater, 42 s med køens lagrede e2e-resultat. Nødutgang: `git push --no-verify`, bare når brukeren sier det.

**Endring i en delt crate eller i `ui/src/generated/`** (`setika-expr`, `setika-api` o.l.): «berørte e2e» kan ikke bety alle filene. Da kjøres L1–L3, røyktesten og i tillegg e2e-filene som bruker akkurat det som ble endret. Eksempler: en endret kommandosignatur i registeret utløser `autocomplete`, og en endret konstant i `generated/` utløser filene som tester den. Røyktesten alene er ikke nok, for den dekker ett eksempel per område. Full e2e bare på forespørsel.

**Bare CSS, tekst eller dokumentasjon:** G1 og `pnpm -C ui build`. Ingen e2e. Dette er det eneste unntaket fra G2.

### Hva «berørt» betyr (T1)
`pnpm -C ui affected` sammenligner med felles utgangspunkt på main og tar med nye filer. Oppgi eventuelt stier fra reporoten som argumenter. Skriptet skriver ut kommandoene som passer.
- Stitabellen ligger i `ui/e2e/affected-rules.mjs`; `ui/unit/affected-rules.test.mjs` feiler hvis en `ui/e2e/*.test.mjs` ikke står i noen regel (unntak: `web`, som `WEB_ONLY` dekker) eller en regel peker på en fil som ikke finnes, og en Python-sti uten spesifikk regel gir alle `python-*`-filene.

- Delte filer (kommandoregisteret, `ui/src/generated/`, felles typer, `harness.mjs`) utløser røyktesten og filene som bruker det endrede, ikke hele listen.
- En endret sti som ikke står i tabellen, utløser røyktesten, og skriptet sier fra at tabellen mangler en rad. En ukjent sti skal aldri bety «ingen tester».
- Den som legger til en e2e-fil eller en ny mappe, legger til raden i samme commit.

### Slik kjøres en test
- `pnpm e2e`-skriptene går gjennom `maskin/bin/testkjor.py`: kø for hele maskinen (maks to), bare et sammendrag med feilene i utdataene, og hele loggen i `.git/testkjor/<kode>/`. Samme kode og kommando gir det lagrede resultatet uten ny kjøring (brukerens valg 2026-12-09). `node --test` direkte nektes av vakta.
- Filene nevnes med navn. Globmønstre, mappen `e2e/` og `node --test` uten filnavn regnes som hele suiten og nektes av sperren.
- Feiler én test: rett feilen, kjør den testen alene (`--test-name-pattern`), og kjør deretter filen én gang.
- En test som feiler og så består uten at koden er endret, er ustabil. Den kjøres ikke om igjen til den blir grønn. Den gjenskapes med `pnpm -C ui e2e:stress --file <område> --runs 5` og stopper flettingen til den er rettet (se `CLAUDE.md`). Uten `--file` kjører stresstesten alle filene 20 ganger og krever brukerens ja.
- En avbrutt kjøring lagres ikke, så neste forsøk kjører. En ny kjøring på samme kode (`--på-nytt` til slutt) krever brukerens ja; en ustabil test gjenskapes med stresskommandoen.
- Agenten melder kommandoen og resultatlinjen (antall bestått og feilet) for hver gate. «Alle tester består» uten utdata regnes ikke som bevis.
- Rust: `cargo nextest run -p <crate>` og `cargo test --doc -p <crate>` for den berørte craten, med testnavn som filter mens feilen rettes. Hele workspacet hører til G3.

### Når full e2e er på sin plass
Brukeren ber om det, eller orkestratoren kjører den ved milepæler: før en stor gren (som et rammeverksbytte) flettes, og etter siste merge i en bølge som rører mye av grensesnittet (brukerens valg 2026-12-11, se `CLAUDE.md`). Agentene i worktrees kjører den aldri.

### Kjøre motoren og grensesnittet for hånd
For feilsøking og måling utenom testene.
- Testserveren: `cargo build -p setika-api --example e2e_server`, så `target/debug/examples/e2e_server --dist ui/dist --work <tom mappe>`. Den skriver `listening http://127.0.0.1:<port>` på stdout og velger selv en ledig port.
- **Serveren avslutter når standard inn lukkes.** Startet i bakgrunnen med `&` dør den med en gang. Hold stdin åpen med `tail -f /dev/null | <server> … &`, og drep både serveren og `tail` på PID etterpå. `< /dev/zero` får serveren til å gå på full CPU.
- Kommandoene er JSON over HTTP, de samme som `t.rpc` i `ui/e2e/harness.mjs` sender.
- `ui/e2e/harness.mjs` bruker `E2E_SERVER_BIN` (en ferdig bygd server, for eksempel en release-bygd til måling) og `E2E_DIST` (et annet bygg enn `ui/dist`).

### Dev-bygg og prod-bygg
E2e kjører prod-bygget. Der er Solid sine utviklersjekker fjernet, så feil som Solid 2 kaster bare i dev (skriving til et signal under opprydding, skriving i beregningsdelen av en effekt, `onCleanup` på feil sted) blir usynlige for testene. Tre av feilene i Solid 2-byttet ble bare funnet slik (`docs/review/2026-12-11/solid2-grunnlag/fase2.md`).
- Dev-bygg: `NODE_ENV=development pnpm -C ui exec vite build --mode development --minify false --outDir <mappe>`, så e2e-filene mot det med `E2E_DIST=<mappe>`. Harness regner `pageerror` og `console.error` som feil, så Solid sine dev-feil feiler testen; `console.warn` (for eksempel `STRICT_READ_UNTRACKED`, som er brukt med vilje flere steder) gjør det ikke.
- Kjør dette når en endring rører reaktiviteten (effekter, opprydding, `flush()`, stores).

## 4. Regler for nye tester

- En feilretting får en regresjonstest på laveste lag som kan fange feilen.
- e2e bare for nye flyter i UI.
- Ingen venting på tid (`sleep`, faste timeouts). Vent på tilstand.
- Tilfeldige data får fast seed, og seeden skrives ut når testen feiler.
- En test som ikke kan gjenskapes stopper flettingen (se `CLAUDE.md`).

### Regler som hindrer at testingen blir slapp
- **Flytt før du sletter.** En e2e-test med merkelappen FLYTT NED får erstatningen på det lavere laget i samme commit. Commit-meldingen navngir den gamle og den nye testen, og erstatningen skal feile på samme feil. Først da slettes e2e-testen. Sjekker e2e-testen også noe i grensesnittet, f.eks. at svaret vises på riktig rad, blir den delen igjen i e2e.
- **Ingen fjerning uten merkelapp.** En test fjernes bare med merkelappen SLETT, SLÅ SAMMEN eller FLYTT NED fra gjennomgangen. SLETT og SLÅ SAMMEN godkjennes av brukeren (avsnitt 5).
- **En forventet verdi endres ikke for å få grønt.** Når en test feiler, er utgangspunktet at koden er feil. Endres fasiten, står grunnen i commit-meldingen: hva som var galt med den gamle verdien, og hvordan den nye er kontrollert.
- **Ingen masseoppdatering av fasit.** Miljøvariabler og kommandoer som skriver alle forventede verdier på nytt brukes bare for genererte filer (`UPDATE_TS=1` for kontrakten). Matematiske fasitsvar oppdateres rad for rad.
- **Tidsgrenser senkes ikke for fart.** e2e-ventetiden på 30 s står, fordi en kortere grense gir ustabile tester på en travel maskin.
- **Færre kjøringer gir ikke færre sjekker.** G2 og G3 gjelder uansett hvor liten en kodeendring virker. Det eneste unntaket er endringer bare i CSS, tekst eller dokumentasjon (avsnitt 3). Det som spares, er gjentak og tester utenfor det endringen berører.
- **Reglene her kontrolleres i dag bare av review.** Minste mekaniske sjekk (forslag, ikke bygget): et skript som før push lister fjernede testnavn, endrede fasitrader og senkede tidsgrenser i diffen, så de må begrunnes. Om en ny fasit er riktig, krever fortsatt faglig kontroll.

## 5. Gjennomgang av eksisterende tester

### Merkelapper
Hver test får nøyaktig én:
- **BEHOLD:** riktig lag, ingen duplikat, innenfor budsjettet.
- **FLYTT NED:** hører hjemme på et lavere lag, f.eks. en e2e-test som sjekker et matematisk svar og bør bli en L2-rad, eller en som sjekker ren UI-logikk og bør bli en LU-test.
- **SLÅ SAMMEN:** flere tester dekker det samme.
- **SLETT:** tester detaljer i implementasjonen, funksjoner som er borte, eller noe som ikke kan gå galt.
- **RETT:** ustabil, treg eller avhengig av rekkefølge.

### Oversikt per område
`reader` lager én tabell per område i `docs/review/tester-<område>.md`:

| Fil | Test | Lag | Beskytter mot | Tid | Duplikat av | Merkelapp | Begrunnelse |
|---|---|---|---|---|---|---|---|

Funn merkes [kode] eller [docs].

### Rekkefølge
1. Mål hvor tiden går. e2e-tid per fil finnes for alt utenom Python (avsnitt 6). Det som mangler er Python-filene, kald bygging i ny worktree og `cargo test` per crate. Utsatt av brukeren.
2. `reader` lager oversikten for ett område. De tyngste e2e-filene først (tabellen i avsnitt 6), fordi de gir mest tid tilbake.
3. Brukeren godkjenner SLETT og SLÅ SAMMEN for området.
4. `implementer` gjør endringene i en worktree og kjører G2.
5. Neste område. Python og CAS tidlig, fordi de trolig har flest e2e-tester som hører hjemme på et lavere lag (antakelse).

### Rust: færre testbinærer (T3, forslag)
- **Bygget for `setika-api` (2026-12-14, K5):** de 69 testfilene ligger som moduler i `crates/setika-api/tests/it/` (én binær `it`; `contract` er egen binær). Delte hjelpere ligger i `tests/it/common.rs`, uten `allow(dead_code)`. Kjør én fil: `cargo nextest run -p setika-api -E 'test(/^vectors::/)'`. De andre cratene er ikke gjort.
- Det finnes ca. 1350 Rust-tester: 950 under `crates/*/tests/` og 404 i `src/`. Testene under `tests/` ligger i 117 filer pluss `contract/main.rs`, altså 118 programmer som lenkes hver for seg, og `cargo test` kjører dem etter hverandre. `setika-api` har 40 slike filer, `setika-geo` 33 og `setika-cas` 25.
- Forslag: én binær per crate (`tests/it/main.rs` med én modul per dagens fil). Testene og filtreringen på navn er som før: `cargo test -p setika-api --test it cas_tool_rows`.
- `contract` blir stående som egen binær, fordi kommandoen i `CLAUDE.md` peker på den. `fuzz` i `setika-cas` og `perf` i `setika-space` beholdes også, eller `.github/workflows/slow-tests.yml` oppdateres.
- CAS-testene deler modulene `common`, `corpus`, `oracle` og `school` og bruker `crate::oracle`. De flyttes til testroten, så stiene fortsatt stemmer. Ingen crate bruker `harness = false`, egne `[[test]]`-oppføringer eller `CARGO_BIN_EXE` (review 2026-12-08).
- Mål først med én kjøring av `cargo test -p setika-api --timings` hvor mye av tiden som er lenking. Er det lite, droppes forslaget.

## 6. Tid

### Målt: e2e per fil
Chromium på macen, 2026-12-06, fra tabellen i `ui/e2e/shard.mjs`. Tabellen dekker de 28 filene utenom Python og summerer til 973 s, ca. 16 min når filene kjøres én om gangen. De 15 `python-*`-filene står ikke i tabellen og er ikke målt, så en full kjøring tar lengre enn dette.

| Fil | Sekunder |
|---|---|
| `a11y` | 177 |
| `layout-ux` | 88 |
| `space` | 77 |
| `document-state` | 68 |
| `sheet` | 59 |
| `app` | 47 |
| `geometry-dynamics`, `conics` | 46 hver |
| `lists-vectors` | 44 |
| `settings`, `pupil-ux` | 41 hver |
| `cas` | 39 |
| resten av de målte (16 filer) | under 40 hver |
| `python-*` (15 filer) | ikke målt |

`a11y` alene er 18 % av den målte tiden og bør gjennomgås først, sammen med Python-filene når de er målt.

### Målt 2026-12-08
- e2e per fil har endret seg siden tabellen over: `cas` 101 s (var 39), `a11y` 227 s, `layout-ux` 131 s, `document-state` 87–115 s, `space` 76 s, `sheet` 71 s. De fire Python-filene `python-runtime`, `-sandbox`, `-ui` og `-members` tok 31 s til sammen.
- `pnpm e2e:files` med de 8 tregeste filene vi kjørte (`a11y`, `layout-ux`, `settings`, `document-state` og fire `python-*`, 163 tester): 233 s, mot ca. 564 s én om gangen. Serveren ble bygget én gang. Taket er `a11y` (229 s).
- Tregeste e2e-tester: «tastatur, skjermleser og visning» 114 s, «axe, light» og «axe, dark» 56 s hver (alle i `a11y`), «topplinje uten overlapp» 44 s (`layout-ux`).
- `a11y` delt i to: `a11y` (tastatur, skjermleser, visning) 116 s og `a11y-axe` (axe i lyst og mørkt tema) 116 s, kjørt samtidig med `ytelse` og `python-runtime` og med trace på. Før: 229 s i én fil. Taket for `e2e:files` er nå `layout-ux` (131 s).
- Trace ved feil, `geometry-dynamics` alene, én kjøring hver: 49,5 s med trace, 49,7 s uten (`E2E_TRACE=0`). Forskjellen er innenfor støy, så trace står på som standard. En lagret trace var 0,7–2,6 MB.
- Rust, hele workspacet, bygget på forhånd: `cargo test` 185 s, `cargo nextest run` 76 s (1368 tester) pluss `cargo test --doc` 3 s (5 doc-tester, som nextest ikke kjører). Nextest-tiden er nesten bare én test: `session::tests::deep_chains_do_not_hang` (75 s, debug-bygg; etter at kalltaket stopper utregningen 0,06 s, med tidsgrense 2 s). Nest tregest: `unified symbolic_linear_systems…` 29 s, `adversarial formulas` 23 s.

### Anslag per scenario (gjetning, ikke målt)

| Scenario | Gates | Anslag |
|---|---|---|
| Bare CSS, tekst eller docs | G1 og ui-build | under 1 min |
| UI-logikk | G2 og 1–2 e2e-filer | 2–4 min |
| Én motor-crate | G2 og 1–2 e2e-filer | 4–8 min |
| Delt crate | G2 med L1–L3 og røyktest | 6–10 min |
| Push av `main` | G3 | 4–7 min (målt 2026-12-11 før LP, LU og `smoke` kom med: 1,5–2,5 min; ikke målt på nytt) |
| Full e2e | | over 16 min i dag (16 min målt uten Python), målet er 5 |

Veien til 5 min er T2 (to filer samtidig) og FLYTT NED i gjennomgangen. Ingen av dem er målt.

Kald bygging i en ny worktree kommer i tillegg og er trolig det som koster mest. En delt build-cache (`CARGO_TARGET_DIR` eller sccache) bør vurderes sammen med målingen.

## 7. Kjente hull

| Hull | Alvor | Dekkes av |
|---|---|---|
| H1 Python uten UI (innført) | kritisk | LP |
| H2 Eksamensmodus (avskrudd): `shell` i `smoke` er fast gate | kritisk | røyktesten (innført) |
| H3 Gamle lagrede filer testes ikke systematisk | kritisk | L1 |
| H4 Den ekte Windows-appen: `ui/e2e-app` kjøres i VM-en på hermes; filvelger, skalering og ekte PC mangler | kritisk (brukeren) | delvis dekket, se L4 og B5 i gjenstar.md |
| H5 Heng og ytelse | middels | L1 |
| H6 Visuell gjengivelse (MathML, grafer) testes av ingen lag | middels | skjermbildeliste ved release (forslag) |
| H7 Universell utforming: én axe-test i `smoke`; `a11y-axe` kjøres bare som berørt fil | middels | røyktesten (delvis) |
| H8 Mye UI-logikk testes bare gjennom nettleseren; `ui/unit/` har fire filer | middels | LU (innført) |
| H9 Stier uten egen regel i affected.mjs utløser bare røyktest | middels | T1 |

## 8. Åpne spørsmål

- **Q4.** Brukeren valgte lagrede fasiter.
- **Q8:** Besvart 2026-12-10: Actions bygger Windows-appen, og testene kjøres i VM-en på hermes ([windows-test.md](windows-test.md)).
- **Q9.** Fem samtidige filer beholdes. Åtte berørte filer ga 95 bestått, to hoppet over og ingen feil 2026-12-12.
- **Q10.** På Mac tok bygg i `cargo test -p setika-api --timings` 5,26 s med varm hurtigbuffer. En separat bygging av `regression_view` med lenkerstatistikk tok 0,33 s totalt. Dette viser ingen sikker gevinst for T3. Testfilene beholdes separat.

## 9. Verktøy som er vurdert (2026-12-08)

Vurdert av agenten etter et forslag fra ChatGPT og et søk på nett. Ingenting her er bestemt av brukeren.

| Verktøy | Vurdering | Hvorfor |
|---|---|---|
| Vitest uten jsdom | bygget | `pnpm -C ui unit` |
| Tabell fra sti til e2e-filer | bygget | `pnpm -C ui affected` |
| Én testbinær per crate | foreslått etter måling (T3) | Cargos egne tester ble ca. 3 ganger raskere å bygge slik (matklad, «Delete Cargo Integration Tests») |
| `cargo-nextest` | i bruk (brukerens valg 2026-12-08) | kjører tester parallelt, men kutter ikke bygge- og lenketid. Kjører ikke doctester, så `cargo test --doc` kjøres i tillegg. Installert med `mise`. |
| Overgang til `@playwright/test` | nei | 55 filer må skrives om, og dagens oppsett har allerede én nettleser per fil og ny kontekst per test |
| Gjenbruk av en kjørende utviklingsserver i e2e | nei | testene trenger Rust-testserveren, og en gjenbrukt server kan komme fra feil worktree |
| `vitest --changed`, Playwright `--only-changed` | nei for e2e | følger importer eller endrede testfiler, og e2e-filene importerer ikke kildekoden |
| `cargo-difftests` | nei | krever nightly og er lite brukt |
| Full e2e fra en hook ved slutten av hver økt | nei | strider mot brukerens valg om at full e2e bare kjøres på forespørsel |

## Skjermleser (VoiceOver)

`pnpm -C ui a11y:voiceover` starter den ekte appen (samme bygg som `e2e:app`, med `E2E_APP_FOCUS=1` så vinduet er vanlig og fremst), starter VoiceOver og sjekker **teksten** VoiceOver sier (`last phrase` i VoiceOver sin AppleScript-ordbok), ikke stemmen. WebDriver gjør handlingene (fokus, utfylling, tastetrykk som JS-hendelser i webvisningen, ikke ekte tastetrykk fra operativsystemet); VoiceOver reagerer og leser. Flytene: navnet på CAS-feltet, et svar, en brøk, et omtrentlig svar, piltaster mellom rader (inntasting og svar), et hint under en rad, en feilmelding og et deloppgavemerke («åpne en deloppgave» er tolket som å komme til `a)`-raden i CAS; agentens tolkning). Filene ligger i `ui/e2e-app/skjermleser/`: `voiceover.mjs` (starter, leser, stopper VoiceOver), `laas.mjs` (lås), `prosess.mjs` (PID-er), `tilstand.mjs` (det som endres midlertidig), `rydd.mjs`, `forhandssjekk.mjs`, `start.sh`, `kjor.sh`, `voiceover.test.mjs`.

Agentens valg (W24 og rettingsrunden), ikke brukerens, bortsett fra det orkestratoren bestemte i rettingsrunden (ingen Guidepup-montering av innstillinger, lås, PID-stopp): filene i en undermappe, så `e2e:app`, pre-push og Windows-skriptet ikke plukker dem; `--uten-gjenbruk`, fordi resultatet avhenger av maskinens tilganger og ikke bare av koden; modulen leser «last phrase» med faste mellomrom (150 ms) i stedet for å la VoiceOver-biblioteket gjøre det.

- **Krever opplåst Mac.** VoiceOver snakker høyt og tar tastaturet mens testen går (kjøretiden er ikke målt). Ikke bruk Macen samtidig. Skriptet går gjennom køen og kjører én fil om gangen.
- **Rører ikke brukerens oppsett, bortsett fra én nøkkel som settes tilbake.** Ingen skriving i `~/Library/Group Containers`, ingen `killall`, ingen nedlasting. VoiceOver på macOS 27 avslutter oppstartsprosessen etter ca. 10 sekunder og viser «VoiceOver Quickstart» i stedet, hvis `doNotShowSplashScreen` i `com.apple.VoiceOverTraining` ikke er satt (målt 2026-12-15). Testen setter den derfor mens den kjører, har notert den gamle verdien i `<git-common-dir>/testkjor/voiceover.pid` først, og `rydd.mjs` setter den tilbake (sletter nøkkelen hvis den ikke fantes), også etter et krasj.
- **Lås (F4).** `start.sh` tar `<git-common-dir>/testkjor/voiceover.lock` (`mkdir`, eier-PID i fila) før forhåndssjekken og slipper den etter ryddingen. En lås med død eier tas over. Testen nekter å starte VoiceOver uten låsen. To worktrees kan derfor ikke styre VoiceOver samtidig.
- **Bare vår egen VoiceOver stoppes, på PID.** Testen noterer PID og starttidspunkt; `rydd.mjs` og stoppen sjekker at prosessen fortsatt er `VoiceOver.app` for denne brukeren med samme starttidspunkt før noe sendes til den (først `tell application "VoiceOver" to quit`, så SIGTERM, så SIGKILL). Kjører VoiceOver allerede (brukerens egen), nekter forhåndssjekken å starte, og ingenting røres. Hjelpeprosessene `scrod` og `BrailleTranslationService` styres av macOS og røres ikke.
- **Loggen tømmes før hver handling (F5).** Testen tømmer loggen rett før hvert tastetrykk og hver fokusendring. Sier VoiceOver nøyaktig den samme setningen én gang til etter tømmingen, ser testen ingen endring og feiler (heller enn å passere på gammel tekst). Lesingen er polling, så to setninger tett etter hverandre kan i teorien gå tapt. I kjøringen 2026-12-15 manglet feltnavnet i loggen mens VoiceOver fortsatt leste velkomsten; om setningen gikk tapt, eller aldri ble sagt, er ikke avklart.
- **Forhåndssjekken** (`forhandssjekk.mjs`) kjører før bygget: macOS, Tilgjengelighet for programmet som kjører testen, og at VoiceOver ikke allerede kjører. Den starter ikke VoiceOver.
- **Tilganger for programmet som kjører testen** (T3 Code, terminalen eller `claude`; forhåndssjekken skriver stien):
  1. VoiceOver-verktøyet → Generelt → «Tillat at VoiceOver styres med AppleScript». Selve AppleScript-kallet ble ikke avvist med feil 2026-12-15 (kallet ga «-1728», ingen setning ennå), så dette ser ut til å være på, men det er ikke sjekket i VoiceOver-verktøyet.
  2. Systeminnstillinger → Personvern og sikkerhet → Tilgjengelighet (er på for T3 Code (Beta)).
  3. Automatisering: første kall viser «“T3 Code (Beta)” vil styre “VoiceOver”». Trykk **Tillat** (målt 2026-12-15: uten svar blir kallet stående, og testen feiler etter ca. 90 sekunder med en melding om det). Senere kommer samme spørsmål for «System Events» (testen setter appen fremst). Kan også slås på under Personvern og sikkerhet → Automatisering. SIP skal ikke slås av. Full diskilgang trengs ikke.
  4. Viser VoiceOver en velkomstskjerm selv om nøkkelen er satt, huk av «Ikke vis dette igjen» der.
- **NVDA (neste steg):** `voiceover.mjs` er VoiceOver-spesifikk. NVDA i Windows-VM-en trenger en egen modul med samme grensesnitt (`startVoiceOver()` → `{ pid, clear(), heard(), log(), itemText(), stop() }`), en egen kjørelinje i `windows/kjor.sh` og at VM-en kjører testene innlogget. Ikke gjort.
- Teksten som sjekkes er appens egen (`Rad N: …`, feltnavn, feilmeldinger), ikke rollenavnene skjermleseren legger til, for de følger systemspråket.

## Ekte Safari og Firefox

`pnpm -C ui e2e:ekte <nettleser> [fil …]` (`<nettleser>` er `safari` eller `firefox`) kjører webappen (`pnpm build:web`, servert av `ui/scripts/serve-web.mjs` som `smoke:web`) i den ekte nettleseren på denne maskinen, ikke i Playwright sine bygg av WebKit og Firefox (W25, P4). Uten filnavn kjøres begge filene i `ui/e2e-ekte/`, etter hverandre. Skriptet går gjennom køen (`testkjor.sh`) med `--uten-gjenbruk`: resultatet avhenger av nettleserne på maskinen, ikke bare av koden. **Ikke i pre-push (G3).** Vakta (`.claude/hooks/agent-guard.sh`) godtar skriptet med `safari` eller `firefox` som første argument og filnavn uten globmønster.

- **Hvorfor WebdriverIO og nye tester (agentens valg, W25):** Playwright snakker ikke WebDriver, og dens Firefox og WebKit er egne bygg, ikke Firefox.app og Safari.app. `ui/e2e` bruker Playwright overalt (`t.page`, lokatorer, `route`, trace), så de kan ikke kjøres mot safaridriver eller geckodriver uten at hele Playwright-API-et skrives om. WebdriverIO brukes allerede av `ui/e2e-app` og styrer begge driverne. De elleve flytene fra `ui/e2e/smoke.mjs` er derfor skrevet på nytt i kortform med samme verktøy, tall og forventninger: `flyter.test.mjs` har ti (cas, numbers, cas-tools, space, sheet, probability, python-runtime, settings, shell, a11y), og `filer.test.mjs` har fem tester for den ellevte (files: lagre og åpne). Eleven gjør alt med ekte inndata (tastetrykk i mattefeltet, CodeMirror og regnearket, klikk, drag av fyllhåndtaket, klikk i grafikken); motoren leses gjennom `window.__setikaRpc`, som i `ui/e2e/harness.mjs`.
- **Oppsett som må være på:** `geckodriver` (installert med `mise use -g github:mozilla/geckodriver`, står i `~/ATSeland/maskin/mise/config.toml`), Firefox i `/Applications`, og for Safari `safaridriver --enable` (én gang, med administratorpassord) og Utvikler → «Tillat fjernstyring fra Apple Events» (Safari → Innstillinger → Avansert → «Vis funksjoner for nettutviklere» gir Utvikler-menyen). Macen må være låst opp.
- **Firefox** kjører headless med en tom midlertidig profil og laster ned til en mappe i arbeidsmappen. `E2E_EKTE_VIS=1` gir et synlig vindu. Brukerens egne Firefox-vinduer røres ikke (geckodriver starter en egen instans).
- **Safari tillater bare én automatisert økt om gangen** på maskinen, så filene kjøres etter hverandre med én økt per fil (`--test-concurrency=1`); start aldri to Safari-kjøringer samtidig. I tillegg kan safaridriver bare styre en Safari den selv starter: kjører Safari allerede (brukerens egen), avviser Safari økten (`Safari was not launched for automation` i systemloggen, og safaridriver gir opp etter 30 s). Testen sjekker det først og stopper med en klar melding. **Avslutt Safari (Cmd-Q) før du kjører Safari-testene**; testen avslutter ikke Safari for deg. Safari laster ned til `~/Downloads` og lar seg ikke styre; testen gir hver nedlasting et navn med et prefiks bare den økten bruker (`setika-ekte-<tilfeldig>-`, satt på `<a download>` før klikket), leser bare filer med prefikset og sletter bare dem (`.setika`) etterpå. Annet i mappa røres ikke, og en testfil uten nedlastinger (`flyter.test.mjs`) rydder ingenting. `kjor.mjs` tar bare testfiler i `ui/e2e-ekte/`; `node e2e-ekte/kjor.mjs` direkte nektes av `agent-guard.sh` som de gamle løperne.
- **Fillagring og åpning uten File System Access** (Firefox og Safari mangler API-et): Ctrl+S gir nedlasting og «Ble filen lagret?» (Ja gjør dokumentet lagret, Esc beholder «Ikke lagret»), og filen leses fra nedlastingsmappa. Åpning går gjennom `<input type=file>` som appen lager: testen gjør `click()` på filfeltet til en no-op (nettleserens egen filvelger er native og kan ikke styres), gjør feltet synlig og setter filen på det med WebDriver. Også en fil appen avviser, gir meldingen.
- **Ikke prøvd:** nettleserens egne dialoger (lagringspanelet, filvelgeren, Safaris spørsmål om å tillate nedlastinger fra localhost og Firefox sitt nedlastingspanel), PDF fra utskriftsdialogen, mørkt tema og høy kontrast i axe (WebDriver kan ikke sette `prefers-color-scheme` eller `prefers-contrast`; axe kjøres i standardtema), og konsollfeil under oppstart (klassisk WebDriver har ingen konsoll; feil samles fra siden er lastet).
- **Filer:** `harness.mjs` (starter webserver, driver og økt; `rpc`, `idle`, `until`, `reset`), `hjelp.mjs` (elementer på rolle og navn, mattefeltet, axe), `flyter.test.mjs`, `filer.test.mjs`, `kjor.mjs` (velger nettleser og filer).
