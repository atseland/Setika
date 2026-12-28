# Testregime for Setika

**Status:** delvis innført; resten er forslag. Når tester kjøres og hvem som må si ja, står i `AGENTS.md` under «Tester» og går foran dette dokumentet der de er uenige; her står hvordan. Åpne punkter er [issues](https://github.com/atseland/Setika/issues).

**Innført:**
- e2e-vakta i `.claude/hooks/agent-guard.sh`: hele suiten og `--på-nytt` krever `# godkjent-av-bruker`, og e2e startet direkte med `node` nektes.
- `cargo nextest run -p <crate>` og `cargo test --doc -p <crate>` for berørt crate (brukerens valg 2026-12-08).
- T2: fem e2e-filer samtidig, og testserveren bygges én gang per kjøring (`ui/e2e/global-setup.mjs`, brukerens valg 2026-12-08).
- Køen og det lagrede resultatet: `pnpm e2e`-skriptene går gjennom `maskin/bin/testkjor.py`; samme kode og kommando gir det lagrede resultatet (brukerens valg 2026-12-09).
- Trace ved feil i `ui/e2e/harness.mjs`, og `a11y` delt i `a11y` og `a11y-axe`.
- `pnpm -C ui e2e:app`: alle `ui/e2e-app/*.test.mjs` mot den ekte Tauri-appen (WKWebView), med featuren `e2e-webdriver` (bare debug-bygg). Kjøres i tillegg til L4. `ui/e2e-app` kjøres også på Linux ([linux-test.md](linux-test.md)) og i en Windows 11-VM ([windows-test.md](windows-test.md)), begge på hermes. Hver app-prosess får en ny, tom datamappe; `SETIKA_E2E_REUSE_DATA` (bare med `e2e-webdriver`) lar neste prosess bruke mappa en tidligere prosess laget i testens egen `SETIKA_E2E_TEMP_DATA`-mappe, så `gjenoppretting.test.mjs` kan prøve gjenopprettingen etter et krasj.
- `pnpm -C ui e2e:dev <filer>`: e2e mot utviklingsbygget, se «Dev-bygg og prod-bygg» under.
- `pnpm -C ui e2e:ekte <nettleser>` (`safari` eller `firefox`): webappen (`build:web`) i ekte Firefox (geckodriver) og ekte Safari (safaridriver) gjennom WebDriver og WebdriverIO. **Ikke i pre-push (G3).** Safari er kjørt på macen (2026-12-25): 18 av 23 består; de fire testene som åpner en fil, henger i safaridriver, og lagringstesten som feilet, er rettet (b050d1d9). Se «Ekte Safari og Firefox» under.
- `pnpm -C ui a11y:voiceover`: skjermlesertester som starter VoiceOver og leser det den sier med AppleScript, mot den ekte appen (egen liten modul, ingen Guidepup). **Ikke i pre-push (G3) ennå.** Se «Skjermleser (VoiceOver)» under.

V-kodene i tabellen under viser til [oppfølgingen av testgjennomgangen](https://github.com/atseland/Setika/blob/e60195824393c612020bab6903b85bbc5fa56c4f/docs/review/2026-12-08/tester/README.md).

Dokumentet er skrevet for agenter som skal gå gjennom testene som finnes, og for agenter som skriver nye.

## Valg og hvem som tok dem

| Valg | Tatt av | Status |
|---|---|---|
| Full e2e kjøres bare når brukeren ber om det. Ingen nattlig kjøring. | brukeren | bestemt |
| Agentene kjører bare testene som er berørt av endringen. | brukeren | bestemt (`CLAUDE.md`) |
| Samme kode og kommando gir det lagrede resultatet fra køen; hele suiten og `--på-nytt` krever `# godkjent-av-bruker`. | brukeren (2026-12-08, endret 2026-12-09) | bestemt, bygget (`agent-guard.sh`, `testkjor.py`) |
| SymPy og egenskapstester er fasit for matematisk riktighet. Vi sammenligner ikke lenger med Giac (GeoGebras motor). | brukeren (2026-12-19, D349) | bestemt |
| G3 (før push) håndheves med en hook. | brukeren | bestemt, bygget (`.githooks/pre-push`) |
| LU, to nettlesere og appen i G3 | brukeren | bygget, se `.githooks/pre-push` |
| Appen skal støtte Windows og macOS ved lansering (Q7). | brukeren | bestemt |
| Tester på Windows/WebView2 mangler og er et hull (H4). | brukeren | bestemt |
| Windows-appen testes i GitHub Actions hvis kjøringen kommer i gang med en gang, ellers finnes en annen løsning (Q8). | brukeren | bestemt, bygget: Actions bygger appen, VM-en på hermes kjører `ui/e2e-app` ([windows-test.md](windows-test.md)) |
| Røyktesten kjøres i Chromium og WebKit lokalt. | brukeren | bygget i `smoke.mjs` |
| Fasit lagres i repoet (V4a). SymPy som kilde er agentens valg. | brukeren | første sett i `integrals.tsv` |
| Måling av faktiske tider før regimet innføres. | brukeren | ikke nå |
| T1: en tabell fra endrede stier til e2e-filer avgjør hva «berørt» betyr. | agenten foreslo, brukeren valgte 2026-12-12 (V4d) | bygget (`pnpm -C ui affected`) |
| T2: flere e2e-filer samtidig (forslaget var to; innført som fem, avsnitt 2 under L4). | agenten foreslo, brukeren valgte 2026-12-08 | innført |
| T3: én integrasjonstest-binær per crate. | agenten | bygget for `setika-api`; for de andre et forslag (avsnitt 5) |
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
| L2 Fasit og egenskaper | matematisk riktighet mot SymPy og egenskaper | koblingen til UI | sekunder per crate |
| L3 Kontrakt | DTO-er, generert TS, kommandoregister, i18n-koder | logikk | sekunder |
| LP Python uten UI | kjøring, sandkasse, pakker, filer i Python-delen | visning i UI | sekunder |
| LU UI-logikk uten nettleser | rene funksjoner i `ui/src` (tekst- og formelbehandling, tilstand) | layout, KaTeX-gjengivelse, canvas, fokus | sekunder i alt |
| L4 e2e | brukerflyt og kobling, ett eksempel per flyt | matematisk riktighet utover ett eksempel | hele suiten under 5 min |

### L1 Rust-enhet
- **Parser:** `parse(print(x)) == x`, punktum som desimaltegn (komma mellom to sifre gir en feilmelding, `crates/setika-expr/src/decimal_comma.rs`) og implisitt multiplikasjon. En fuzz-test sjekker at parseren aldri krasjer.
- **Lagrede filer:** et dokument lagret av dagens app skal åpnes og gi samme innhold (rundtur). Eldre filer skal ikke kunne åpnes (ingen bakoverkompatibilitet, `CLAUDE.md`): en fil med nyere hovedversjon eller eldre versjon, også en eldre underversjon, avvises med en melding (`crates/setika-doc/src/file.rs`).
- **Heng:** tunge eller patologiske uttrykk gir svar eller en tidsavbruddsfeil innen fast tid.
- **Feilkoder:** `msg!`-sjekken som finnes i dag.

### L2 Fasit og egenskaper
- **Fasittabeller:** input og forventet svar per kommando. Hver kommando i `COMMANDS` har minst én rad, og en test feiler hvis den mangler.
- **Tabell framfor mange testfunksjoner:** ett nytt tilfelle er én ny rad, ikke en ny `#[test]` eller en ny e2e-test. `crates/setika-cas/tests/corpus/` er et slikt sett i dag og kan bygges ut.
- **Sammenligning med SymPy:** svaret skal være matematisk likt, ikke ha lik tekst. Det betyr at differansen forenkles til 0, eller at verdiene er like i tilfeldige punkter.
- **Egenskapstester:** regler som gjelder for alle input. En løsning satt inn i likningen gjør den sann, den deriverte av et integral gir uttrykket tilbake, og like uttrykk har samme verdi i tilfeldige punkter.
- **Avvik fra fasiten:** når vi og fasiten er uenige, føres tilfellet i en liste over kjente avvik med begrunnelse. Det skal ikke slettes stille.
- **Lagret fasit (Q4, V4a):** regenerer med `uv run crates/setika-cas/tests/data/integrals.py`. SymPy er versjonsfestet i skriptet. `arc_length.rs` leser bare TSV-filen og sjekker matematisk likhet ved ulik skrivemåte.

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
- **Slik er den bygget i dag:** testfilene ligger i `ui/e2e/`. Playwright brukes som bibliotek under `node --test`. De fleste filene starter sin egen testserver på en ledig port, sin egen arbeidsmappe og sin egen nettleser, og hver test får en ny nettleserkontekst (`ui/e2e/harness.mjs`). Python-filene gjenbruker til dels konteksten (`python-harness.mjs`). Oppsettet venter på tilstand, ikke på tid. Unntak som skal rettes: faste ventinger i `python-ui`, `python-members`, `python-view`, `python-sandbox` og `python-packages` (opptil 4 s), og én pause på 50 ms i `a11y`.
- **Røyktest (bygget, `pnpm -C ui smoke`):** `ui/e2e/smoke.mjs` kjører én navngitt test per område (cas, numbers, cas-tools, space, sheet, probability, python-runtime, settings, files, shell, a11y) i Chromium og så i WebKit. En test som mangler, er omdøpt eller hoppes over, gir feil.
- **Faste e2e-tester som alltid er med i røyktesten:**
  - eksamensmodus: på i appen (D351). `smoke` sjekker menyvalget i `shell.test.mjs` («menyvalget for eksamensmodus finnes» i appen, «… finnes ikke i webappen» i webmodus). `EXAM_SKIP` (`e2e/exam-off.mjs`) hopper over appens eksamenstester i webmodus; webappens eksamensprofil prøves i `web-profil.test.mjs`.
  - a11y-sjekkene for skjermene som endres
  - En røyktest som hoppes over, regnes som feilet. Røykkjøringen skal vise at hver obligatorisk test faktisk besto.
- **T2, flere filer samtidig (brukerens valg 2026-12-08):** `pnpm e2e`, `e2e:files`, `e2e:dev` og `e2e:web` kjører fem filer samtidig (`--test-concurrency=5` i `ui/package.json`). Røyktesten, `ui/e2e/shard.mjs` og `ui/e2e/webkit.mjs` tar tallet fra `CONCURRENCY` i `ui/e2e/global-setup.mjs` (`E2E_CONCURRENCY`, standard 5); røyktesten i WebKit kjører to om gangen, og `webkit.mjs` og stresstesten én om gangen. Serverne har egen port og arbeidsmappe. Taket er den lengste fila. Én kjøring med parallelle filer teller som én e2e-kjøring (brukerens valg). Testserveren bygges én gang per kjøring (`ui/e2e/global-setup.mjs` setter `E2E_SERVER_BIN`).
  - **Trace ved feil (oppgave godkjent av brukeren; standard på er agentens valg etter måling):** `harness.mjs` tar opp hver test med Playwrights tracing (skjermbilder og DOM-øyeblikksbilder) og lagrer opptaket bare når testen feiler, i `ui/e2e-traces/<fil>-<testnavn>.zip` (ikke i git). Stien skrives i testutdataene (`trace: …`). Åpne det med `pnpm -C ui exec playwright-core show-trace <zip>`. `E2E_TRACE=0` slår det av.
  - Ikke kontrollert: om to kalde bygg kan ødelegge hverandres Pyodide-cache (`ui/scripts/fetch-pyodide.mjs`).
- **Plattform (H4):** appen skal støtte Windows og macOS. e2e starter motoren bak en testserver og kjører grensesnittet i en hodeløs nettleser, ikke i Tauri. Standard er Chromium, samme motor som WebView2 på Windows. `E2E_BROWSER=webkit` gir WebKit, nærmest WKWebView på macOS (`ui/e2e/harness.mjs`). Begge kan kjøres lokalt på macen.
  - Røyktesten kjøres i både Chromium og WebKit (`smoke.mjs`, brukerens valg V4g 2026-12-12).
  - Felle i WebKit (#134): `innerText` er tom for innhold som er klippet bort, som PDF-kopien `.delivery-print` med høyde 0 på skjermen; `textContent` virker. Et stoppet modulkall (`route.abort`) gir ingen melding i konsollen i WebKit, så en test teller de stoppede kallene i stedet for å lete etter meldingen. Mer fra #172 og #177: Playwrights `fill` på et tomt MathLive-felt gir ingen tekst i WebKit (tastetrykk og `insertText` gir den), så CAS-tekst settes med `casEnter`/`casSet`; `page.reload` venter på `load`, som WebKit holder tilbake mens en dynamisk import holdes, så en test som holder en import, venter på `domcontentloaded`; pekeren kommer i hele piksler, og origo i grafikken ligger på en halv piksel, så et klikk kan havne `CLICK_ERROR` fra målet (Chromium på hele piksler gir det samme).
  - **Det dette ikke dekker:** selve Windows-appen, altså Tauri-skallet, WebView2-isolering (COOP/COEP), filstier og dialoger, skrifter og skalering, og Python i appen. `python-selftest.yml` bygger Windows-appen og kjører Python-selvtesten på `windows-latest` (startes for hånd), og `ui/e2e-app` kjøres mot appen i en Windows 11-VM på hermes ([windows-test.md](windows-test.md)). Filvelgeren og skjermskalering er prøvd i VM-en. En fysisk Windows-PC står i [#33](https://github.com/atseland/Setika/issues/33).

## 3. Gates

| Gate | Når | Innhold | Håndheving |
|---|---|---|---|
| G1 | commit | `cargo fmt --all`, `cargo check` | forslag: hook |
| G2 | agenten melder ferdig | `cargo nextest run` og `cargo test --doc` for berørt crate, clippy, kontrakt, `pnpm -C ui build`, berørte e2e-filer | agentens ansvar. Samme kode gir det lagrede resultatet fra køen (`testkjor.py`). |
| G3 | før push av `main` | stegene i `.githooks/pre-push` | hooken (brukerens valg), se under |
| Full | når brukeren ber om det | alle e2e-filer | `agent-guard.sh` krever `# godkjent-av-bruker` |

**G3-hooken (`.githooks/pre-push`):** stegene, vilkårene og hvordan den slås på, står i kommentaren øverst i hooken. I tillegg: `core.hooksPath` settes per klon, ikke globalt, fordi det slår av hooks i `.git/hooks`. Lagret e2e-resultat gjelder også en lagret feil, så e2e kjøres bare om igjen med ny kode eller `--på-nytt` (brukerens ord). En commit som har bestått, merkes med `<git-common-dir>/pre-push/ok-<sha>` og hoppes over neste gang (agentens valg); loggene ligger i samme mappe. Ved feil skrives halen av loggen (cargo, pnpm) eller hele køsammendraget (e2e) og stien. Kode 75 betyr at køen er full, ikke en testfeil. Nødutgang: `git push --no-verify`, bare når brukeren sier det.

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
E2e kjører prod-bygget. Der er Solid sine utviklersjekker fjernet, så feil som Solid 2 kaster bare i dev (skriving til et signal under opprydding, skriving i beregningsdelen av en effekt, `onCleanup` på feil sted) blir usynlige for testene.
- `pnpm -C ui e2e:dev <filer>` bygger dev-bygget (`build:dev`, til `ui/dist-dev`) og kjører filene mot det med `E2E_SOLID_DEV=1`. Harness regner `pageerror` og `console.error` som feil, og i dev-bygget også Solid sine diagnoser i `console.warn` (som `[STRICT_READ_UNTRACKED] …`, se `SOLID_DEV` i `ui/e2e/harness.mjs`).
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

### Når gjennomgangen kjøres
Gjennomgangen er ikke kjørt; første steg (måling) er utsatt av brukeren (tabellen øverst). Planen for
rekkefølge og oversikt per område ligger i git (commit `f3608af9` og eldre). Merkelappene over gjelder
likevel når en test fjernes eller flyttes (avsnitt 4).

### Rust: testbinærer (T3)
- `setika-api` har én testbinær `it`: hver testfil er en modul i `crates/setika-api/tests/it/`, med delte hjelpere i `common.rs`; `contract` er egen binær, fordi kommandoen i `CLAUDE.md` peker på den. Kjør én fil: `cargo nextest run -p setika-api -E 'test(/^vectors::/)'`.
- De andre cratene har én binær per fil i `tests/`. Én binær per crate også der er agentens forslag; en måling av byggetiden for `setika-api` viste ingen sikker gevinst.

## 6. Tid

Måling er utsatt av brukeren (tabellen øverst). Omtrentlig e2e-tid per fil står i `SECONDS` i `ui/e2e/shard.mjs`, som bare brukes til å fordele filene i biter og trenger bare å stemme omtrent.

## 7. Kjente hull

| Hull | Alvor | Dekkes av |
|---|---|---|
| H1 Python uten UI (innført) | kritisk | LP |
| H2 Eksamensmodus og eksamensprofil: `shell` i `smoke` og `web-profil` er faste gater | kritisk | røyktesten (innført) |
| H4 Den ekte Windows-appen: `ui/e2e-app` kjøres i VM-en på hermes; en fysisk PC mangler | kritisk (brukeren) | delvis dekket, se L4 og [#33](https://github.com/atseland/Setika/issues/33) |
| H5 Heng og ytelse | middels | L1 |
| H6 Visuell gjengivelse (MathML, grafer) testes av ingen lag | middels | skjermbildeliste ved release (forslag) |
| H7 Universell utforming: én axe-test i `smoke`; `a11y-axe` kjøres bare som berørt fil | middels | røyktesten (delvis) |
| H8 Mye UI-logikk testes bare gjennom nettleseren | middels | LU (innført, `ui/unit/`) |
| H9 Stier uten egen regel i `ui/e2e/affected-rules.mjs` utløser bare røyktest | middels | T1 |

## 9. Verktøy som er vurdert (2026-12-08)

Vurdert av agenten etter et forslag fra ChatGPT og et søk på nett. Ingenting her er bestemt av brukeren.

| Verktøy | Vurdering | Hvorfor |
|---|---|---|
| Vitest uten jsdom | bygget | `pnpm -C ui unit` |
| Tabell fra sti til e2e-filer | bygget | `pnpm -C ui affected` |
| Én testbinær per crate | bygget for `setika-api`, ellers forslag (T3) | Cargos egne tester ble ca. 3 ganger raskere å bygge slik (matklad, «Delete Cargo Integration Tests») |
| `cargo-nextest` | i bruk (brukerens valg 2026-12-08) | kjører tester parallelt, men kutter ikke bygge- og lenketid. Kjører ikke doctester, så `cargo test --doc` kjøres i tillegg. Installert med `mise`. |
| Overgang til `@playwright/test` | nei | alle filene i `ui/e2e/` må skrives om, og dagens oppsett har allerede én nettleser per fil og ny kontekst per test |
| Gjenbruk av en kjørende utviklingsserver i e2e | nei | testene trenger Rust-testserveren, og en gjenbrukt server kan komme fra feil worktree |
| `vitest --changed`, Playwright `--only-changed` | nei for e2e | følger importer eller endrede testfiler, og e2e-filene importerer ikke kildekoden |
| `cargo-difftests` | nei | krever nightly og er lite brukt |
| Full e2e fra en hook ved slutten av hver økt | nei | strider mot brukerens valg om at full e2e bare kjøres på forespørsel |

## Skjermleser (VoiceOver)

`pnpm -C ui a11y:voiceover` starter den ekte appen (samme bygg som `e2e:app`, med `E2E_APP_FOCUS=1` så vinduet er vanlig og fremst), starter VoiceOver og sjekker **teksten** VoiceOver sier (`last phrase` i VoiceOver sin AppleScript-ordbok), ikke stemmen. WebDriver gjør handlingene (fokus, utfylling, tastetrykk som JS-hendelser i webvisningen, ikke ekte tastetrykk fra operativsystemet); VoiceOver reagerer og leser. Flytene: navnet på CAS-feltet (uten SSML-merker), tastaturhjelpen, et svar, en brøk, et omtrentlig svar, piltaster mellom rader (inntasting og svar), tittelen på Innstillinger og fokus tilbake med Escape, en feilmelding, løsningene av `Løs(x^2 = 4)`, tilbudet om glidere, en avhengig rad, angre og «Sjekk i stedet», samme rad lest igjen med piltastene, et hint under en rad, et deloppgavemerke og fullføringslisten («åpne en deloppgave» er tolket som å komme til `a)`-raden i CAS; agentens tolkning). Filene ligger i `ui/e2e-app/skjermleser/`: `voiceover.mjs` (starter, leser, stopper VoiceOver), `laas.mjs` (lås), `prosess.mjs` (PID-er), `tilstand.mjs` (det som endres midlertidig), `rydd.mjs`, `forhandssjekk.mjs`, `start.sh`, `kjor.sh`, `voiceover.test.mjs`.

Agentens valg (W24 og rettingsrunden), ikke brukerens, bortsett fra det orkestratoren bestemte i rettingsrunden (ingen Guidepup-montering av innstillinger, lås, PID-stopp): filene i en undermappe, så `e2e:app`, pre-push og Windows-skriptet ikke plukker dem; `--uten-gjenbruk`, fordi resultatet avhenger av maskinens tilganger og ikke bare av koden; modulen leser «last phrase» med faste mellomrom (150 ms) i stedet for å la VoiceOver-biblioteket gjøre det.

- **Krever opplåst Mac.** VoiceOver snakker høyt og tar tastaturet mens testen går (rundt 70 s, målt 2026-12-28). Ikke bruk Macen samtidig. Skriptet går gjennom køen og kjører én fil om gangen.
- **Rører ikke brukerens oppsett, bortsett fra én nøkkel som settes tilbake.** Ingen skriving i `~/Library/Group Containers`, ingen `killall`, ingen nedlasting. VoiceOver på macOS 27 avslutter oppstartsprosessen etter ca. 10 sekunder og viser «VoiceOver Quickstart» i stedet, hvis `doNotShowSplashScreen` i `com.apple.VoiceOverTraining` ikke er satt (målt 2026-12-15). Testen setter den derfor mens den kjører, har notert den gamle verdien i `<git-common-dir>/testkjor/voiceover.pid` først, og `rydd.mjs` setter den tilbake (sletter nøkkelen hvis den ikke fantes), også etter et krasj.
- **Lås (F4).** `start.sh` tar `<git-common-dir>/testkjor/voiceover.lock` (`mkdir`, eier-PID i fila) før forhåndssjekken og slipper den etter ryddingen. En lås med død eier tas over. Testen nekter å starte VoiceOver uten låsen. To worktrees kan derfor ikke styre VoiceOver samtidig.
- **Bare vår egen VoiceOver stoppes, på PID.** Testen noterer PID og starttidspunkt; `rydd.mjs` og stoppen sjekker at prosessen fortsatt er `VoiceOver.app` for denne brukeren med samme starttidspunkt før noe sendes til den (først `tell application "VoiceOver" to quit`, så SIGTERM, så SIGKILL). Kjører VoiceOver allerede (brukerens egen), nekter forhåndssjekken å starte, og ingenting røres. Hjelpeprosessene `scrod` og `BrailleTranslationService` styres av macOS og røres ikke.
- **Loggen tømmes før hver handling (F5).** Testen tømmer loggen rett før hvert tastetrykk og hver fokusendring. Sier VoiceOver nøyaktig den samme setningen én gang til etter tømmingen, ser testen ingen endring og feiler (heller enn å passere på gammel tekst). Lesingen er polling, så to setninger tett etter hverandre kan i teorien gå tapt. Feltnavnet har manglet i loggen én gang mens VoiceOver fortsatt leste velkomsten; årsaken er ikke avklart, så den testen kan være ustabil.
- **Forhåndssjekken** (`forhandssjekk.mjs`) kjører før bygget: macOS, Tilgjengelighet for programmet som kjører testen, og at VoiceOver ikke allerede kjører. Den starter ikke VoiceOver.
- **Tilganger for programmet som kjører testen** (T3 Code, terminalen eller `claude`; forhåndssjekken skriver stien):
  1. VoiceOver-verktøyet → Generelt → «Tillat at VoiceOver styres med AppleScript». Selve AppleScript-kallet ble ikke avvist med feil 2026-12-15 (kallet ga «-1728», ingen setning ennå), så dette ser ut til å være på, men det er ikke sjekket i VoiceOver-verktøyet.
  2. Systeminnstillinger → Personvern og sikkerhet → Tilgjengelighet (er på for T3 Code (Beta)).
  3. Automatisering: første kall viser «“T3 Code (Beta)” vil styre “VoiceOver”». Trykk **Tillat** (målt 2026-12-15: uten svar blir kallet stående, og testen feiler etter ca. 90 sekunder med en melding om det). Senere kommer samme spørsmål for «System Events» (testen setter appen fremst). Kan også slås på under Personvern og sikkerhet → Automatisering. SIP skal ikke slås av. Full diskilgang trengs ikke.
  4. Viser VoiceOver en velkomstskjerm selv om nøkkelen er satt, huk av «Ikke vis dette igjen» der.
- **NVDA** er åpent ([#22](https://github.com/atseland/Setika/issues/22)). `voiceover.mjs` er VoiceOver-spesifikk; en NVDA-modul trenger samme grensesnitt (`startVoiceOver()` → `{ pid, clear(), heard(), log(), itemText(), stop() }`).
- Teksten som sjekkes er appens egen (`Rad N: …`, feltnavn, feilmeldinger), ikke rollenavnene skjermleseren legger til, for de følger systemspråket.

## Ekte Safari og Firefox

`pnpm -C ui e2e:ekte <nettleser> [fil …]` (`<nettleser>` er `safari` eller `firefox`) kjører webappen (`pnpm build:web`, servert av `ui/scripts/serve-web.mjs` som `smoke:web`) i den ekte nettleseren på denne maskinen, ikke i Playwright sine bygg av WebKit og Firefox (W25, P4). Uten filnavn kjøres alle testfilene i `ui/e2e-ekte/`, etter hverandre. Skriptet går gjennom køen (`testkjor.sh`) med `--uten-gjenbruk`: resultatet avhenger av nettleserne på maskinen, ikke bare av koden. **Ikke i pre-push (G3).** Vakta (`.claude/hooks/agent-guard.sh`) godtar skriptet med `safari` eller `firefox` som første argument og filnavn uten globmønster.

- **Hvorfor WebdriverIO og nye tester (agentens valg, W25):** Playwright snakker ikke WebDriver, og dens Firefox og WebKit er egne bygg, ikke Firefox.app og Safari.app. `ui/e2e` bruker Playwright overalt (`t.page`, lokatorer, `route`, trace), så de kan ikke kjøres mot safaridriver eller geckodriver uten at hele Playwright-API-et skrives om. WebdriverIO brukes allerede av `ui/e2e-app` og styrer begge driverne. De elleve flytene fra `ui/e2e/smoke.mjs` er derfor skrevet på nytt i kortform med samme verktøy, tall og forventninger: `flyter.test.mjs` har ti (cas, numbers, cas-tools, space, sheet, probability, python-runtime, settings, shell, a11y), og `filer.test.mjs` har fem tester for den ellevte (files: lagre og åpne). Eleven gjør alt med ekte inndata (tastetrykk i mattefeltet, CodeMirror og regnearket, klikk, drag av fyllhåndtaket, klikk i grafikken); motoren leses gjennom `window.__setikaRpc`, som i `ui/e2e/harness.mjs`.
- **Oppsett som må være på:** `geckodriver` (installert med `mise use -g github:mozilla/geckodriver`, står i `~/ATSeland/maskin/mise/config.toml`), Firefox i `/Applications`, og for Safari `safaridriver --enable` (én gang, med administratorpassord; uten den får testen ingen økt, sett 2026-12-23) og Utvikler → «Tillat fjernstyring fra Apple Events» (Safari → Innstillinger → Avansert → «Vis funksjoner for nettutviklere» gir Utvikler-menyen). Macen må være låst opp.
- **Firefox** kjører headless med en tom midlertidig profil og laster ned til en mappe i arbeidsmappen. `E2E_EKTE_VIS=1` gir et synlig vindu. Brukerens egne Firefox-vinduer røres ikke (geckodriver starter en egen instans).
- **Safari tillater bare én automatisert økt om gangen** på maskinen, så filene kjøres etter hverandre med én økt per fil (`--test-concurrency=1`); start aldri to Safari-kjøringer samtidig. I tillegg kan safaridriver bare styre en Safari den selv starter: kjører Safari allerede (brukerens egen), avviser Safari økten (`Safari was not launched for automation` i systemloggen, og safaridriver gir opp etter 30 s). Testen sjekker det først og stopper med en klar melding. **Avslutt Safari (Cmd-Q) før du kjører Safari-testene**; testen avslutter ikke Safari for deg. Safari laster ned til `~/Downloads` og lar seg ikke styre; testen gir hver nedlasting et navn med et prefiks bare den økten bruker (`setika-ekte-<tilfeldig>-`, satt på `<a download>` før klikket), leser bare filer med prefikset og sletter bare dem (`.setika`) etterpå. Annet i mappa røres ikke, og en testfil uten nedlastinger (`flyter.test.mjs`) rydder ingenting. `kjor.mjs` tar bare testfiler i `ui/e2e-ekte/`; `node e2e-ekte/kjor.mjs` direkte nektes av `agent-guard.sh` som de gamle løperne.
- **Fillagring og åpning uten File System Access** (Firefox og Safari mangler API-et): Ctrl+S gir nedlasting og «Ble filen lagret?» (Ja gjør dokumentet lagret, Esc beholder «Ikke lagret»), og filen leses fra nedlastingsmappa. Åpning går gjennom `<input type=file>` som appen lager: testen gjør `click()` på filfeltet til en no-op (nettleserens egen filvelger er native og kan ikke styres), gjør feltet synlig og setter filen på det med WebDriver. Også en fil appen avviser, gir meldingen. I Safari henger det å sette filen (`element/value` på filfeltet svarer aldri, 2026-12-25), så de fire testene som åpner en fil, feiler der. Åpning gjennom Safaris egen filvelger er prøvd for hånd og virker (2026-12-28).
- **Ikke prøvd:** nettleserens egne dialoger (lagringspanelet, filvelgeren i Firefox, Safaris spørsmål om å tillate nedlastinger fra localhost og Firefox sitt nedlastingspanel), PDF fra utskriftsdialogen, mørkt tema og høy kontrast i axe (WebDriver kan ikke sette `prefers-color-scheme` eller `prefers-contrast`; axe kjøres i standardtema), og konsollfeil under oppstart (klassisk WebDriver har ingen konsoll; feil samles fra siden er lastet).
- **Filer:** `harness.mjs` (starter webserver, driver og økt; `rpc`, `idle`, `until`, `reset`), `hjelp.mjs` (elementer på rolle og navn, mattefeltet, axe), `flyter.test.mjs`, `filer.test.mjs`, `lagring.test.mjs` (lagring per fane: omlasting, ny fane, lukket fane, full kvote), `import.test.mjs` (CSV inn i regnearket, `.py` inn og ut), `kjor.mjs` (velger nettleser og filer). En menyvalg som åpner filvelgeren, regnes som opptatt til en fil er gitt, så `idle()` kalles ikke etter klikket (`openPicker` i `import.test.mjs`).
