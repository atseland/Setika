# Gjenstår: alt vi må gjøre eller ta stilling til

Én liste over åpne punkter, laget 2026-12-09 etter bestilling fra brukeren og skrevet på nytt 2026-12-16
(«rydd listen, skriv den på nytt»). Kildefilene beholdes og er sannhet for detaljene; denne filen peker dit
og kopierer ikke lange notater. Historikk om hva som er rettet når, står i git og i kildene.

## Slik holdes lista ved like
- Et punkt fjernes når det er **bygget og sjekket i koden**, i samme commit som bygger det. Git-historikken
  er arkivet; det er ingen «lukket»-seksjon. Rydd ellers lista ved behov (sist 2026-12-16).
- Nytt åpent punkt, ny feil eller nytt valg som venter på brukeren: legg det inn her i samme commit som
  det oppstår, med lenke til kilden.
- Oppdater kilden også (backlog-filen punktet kommer fra), men ikke kopier teksten hit.
- Kodene her (B1, V1, E1, S1, P1 …) gjelder bare denne filen. Kildens egen kode står i kolonnen «Kilde»
  (F4, A9, V5 …), fordi kildene bruker samme bokstaver om andre ting (V1 til V6 i `en-flate.md` er historiske).
  Flyttes et punkt til en annen seksjon, får det ny kode der og «(tidligere B27)».
- Merking: **[kode]** = sjekket i koden (fil der det går). **[kjørt]** = kjørt med `gap_runner` eller testen.
  **[docs]** = står i et dokument, ikke sjekket i koden. **[forslag]** = agentens forslag, ikke vedtatt av brukeren.
- Kun brukerens valg er «bestemt». Alt agentene har valgt eller foreslått, står som forslag eller under
  «Må tas stilling til».

## Bestemt av brukeren, ikke bygget (B)

| Kode | Punkt | Kilde | Status |
|---|---|---|---|
| B5 | Windows: kjør app-testene, filvelgeren og skaleringen (100, 125 og 150 %) i Windows 11-VM-en på hermes (`ui/e2e-app/windows/kjor.sh`), som agentene styrer (brukerens valg 2026-12-16). Det bare en fysisk maskin kan vise, står i P20. | Samtalen 2026-12-16, [windows-test.md](windows-test.md) | [kjørt] 2026-12-17 på 5c134df8: 43/44 ved 100, 125 og 150 % (1 bare Mac), filvelgerne, sikkerhetskopien og fil endret utenfra prøvd for hånd. Kjøres igjen i sluttserien på siste `main`. |
| B31 | Etter omdøpingen til Setika (brukerens valg 2026-12-16): (1) brukeren leser navnebyttet i `TRADEMARK.md` og `NOTICE` før notarisering. (4) Det gamle navnet står fortsatt i tekst i repoene `maskin` og `claude-code-harness`; `hooks/{push-lov,test-lov}.json` der peker med vilje på mappen `~/ATSeland/SkoleCAS` (beholdt etter brukerens valg, Q52). Identifikatoren `no.setika.desktop` og filtypen `no.setika.document` er godkjent av brukeren 2026-12-16 (tidligere V22). (1) og (4) gjøres senere (brukerens valg 2026-12-16). | Samtalen 2026-12-16 | [kode] Navn, crates, filendelsene `.setika` og `.setikaverktøy` (Q51) og repoet `atseland/Setika` er byttet. Kjøringer datert før 2026-12-16 (P5, `windows-test.md`, `linux-test.md`) gjaldt appen under det gamle navnet. |
| B32 | Webappen skal ligge på Hostinger (tidligere V3). Hostinger er satt opp og klar (brukerens opplysning 2026-12-16). Hosten må sende COOP, COEP og CSP som `ui/scripts/serve-web.mjs`. Utrulling krever brukerens ja. | Samtalen 2026-12-16 | Ikke rullet ut. |

## Må tas stilling til (V)

| Kode | Punkt | Kilde | Status |
|---|---|---|---|

## Kjente feil elever eller lærere kan treffe (E)

Alle er ikke rettet. «Ikke gjenskapt» betyr lest i koden eller beskrevet, ikke sett i appen. Galt svar som ser riktig ut er merket slik.

| Kode | Feil | Kilde | Status |
|---|---|---|---|
| E10 | Rest etter sporet `draing` (flettet 2026-12-17): det eleven ser per bilde under draing i den store fila (5 000 objekter). Motoren er rettet: en hel runde (endring, `ui_snapshot`, tegneliste) tar 28–31 ms median, mot 75–129 ms på main (målt med begge annenhver gang, se `kjoring/logg.md`). Men tegnelista sendes hel (672 kB) hvert steg, og UI bruker ca. 135 ms skripttid per steg, så det synlige steget i `e2e:ytelse` er 231 / 358 ms (median / p95). I vanlige filer er draing 18,5 ms og glider 16,7 ms. Mål (stedfortrederen): under ca. 50 ms per steg i `e2e:ytelse` i den store fila, med en differensialtest der den trinnvise tegnelista er lik den fulle. | [Ytelse](ytelse.md) | [kjørt] sporet `draing`. Stedfortrederen 2026-12-17: E10 lukkes ikke på motortallet. Sporet `draing` tar tegnelista (ca. 2 timer). |
| E116 | `a11y_speech` med 9 500 uttrykk tar 22–28 s i motoren etter åpning og slipp i den store fila; én av tre `stor`-runder i `e2e:ytelse` feilet fordi UI ikke ble ledig innen 30 s. Om den blokkerer UI-tråden, er ikke sjekket. | Sporet `draing` (kjøringen 2026-12-16), trolig også på `main` | [kjørt] av sporet på grenen, ikke målt på main. Sjekkes av `draing` sammen med E10. |
| E109 | `pnpm -C ui affected` har ingen regel for `crates/setika-api/src/dto.rs`, så en DTO-endring peker ikke ut e2e-filene som bruker feltet. | Sporet `rest2` (kjøringen 2026-12-16), utelatt | [kode] sporets rapport. Mindre funn (verktøy). |
| E110 | Punkt på implisitte kurver (`graph/implicit.rs`): (1) et berøringspunkt nærmere x-aksen enn første søkesteg (0,025) finnes ikke av `PunktPå(k, x)` (`x^4 + (y - 0.01)^2 = 1`, `PunktPå(k, 1)` gir «Fant ikke»); (2) en kurvebit som ligger helt mellom to prøvepunkter, finnes ikke; (3) et punkt på en implisitt kurve kan ikke animeres. Meldingen sier «fant ikke», ikke at punktet mangler. | Sporet `vektor` og kontrollen av grenen (kjøringen 2026-12-16), kanttilfelle | [kjørt] (1) gap_runner (PL 2026-12-17); (2) og (3) [kode] sporets rapport. |
| E112 | Kjeglesnitt i flyttall: en ellipse med brennpunkt `Midtpunkt(…)` mot berøringslinja gir ingen punkter uten utsnitt, og nær asymptoten til en hyperbel er posisjonen dårlig betinget (67 579,73 mot eksakt 67 579,76). | Sporet `vektor` (kjøringen 2026-12-16), fantes på `main` | [kode] sporets rapport. |
| E114 | **Prioritert, galt svar som ser riktig ut.** I gradmodus tolkes `PunktPå(c, 30)` på en sirkel som 30 radianer, ikke 30°, og punktet havner synlig feil uten varsel (også `Sirkel((1, 1), 2)`). Rettingen er større enn en liten retting og tar flere steder: (1) tolkningen i `setika-geo` (`command.rs` `assemble`, `PointOnObject`, og `inline.rs` for en kurve skrevet rett inn) må lese tallet i grader når bæreren har vinkelparameter (sirkel, kjeglesnitt) og `State::degrees` er på, uten gradtegn; (2) skrivingen tilbake i raden ved draing (`cas/rows/point_rows.rs`, E111) og fra verktøyet (`object_rows.rs` `round_parameter`) må skrive grader og avrunde i grader; (3) modusbytte: stedfortrederens forslag 2026-12-17 (ikke eierens valg) er at et tall uten enhet følger gjeldende vinkelmodus, som `sin(30)` gjør, og at draing og verktøyet skriver med enhet i gradmodus (`PunktPå(c, 30°)`), så et modusbytte ikke flytter punkter eleven har plassert. Linjer, grafer og linjestykker har ikke vinkelparameter og står. | Sporet `smaa` (kjøringen 2026-12-16), fantes på `main` | [kjørt] gap_runner med `degrees: true` (PL 2026-12-17): `PunktPå(c, 30)` gir (0,309, −1,976), `PunktPå(c, 90)` gir (−0,896, 1,788). Stedfortrederen 2026-12-17: tas før sluttserien hvis den er liten, ellers står den prioritert her. PL: den er større (tre steder og et modusvalg). |
| E115 | Et punkt skrevet `R = (5, 5)` skrives om til `R := (6, 6)` når det dras (likhetstegnet blir definisjon). | Sporet `smaa` (kjøringen 2026-12-16), fantes på `main` | [kode] sporets rapport. |

## Senere (S)

| Kode | Punkt | Kilde | Hvem sa det |
|---|---|---|---|
| S1 | Prøv lineær matematikk og «Kopier som tekst» med fysisk leselist før lansering. Bryteren og kopieringen er testet i `cas-rows.test.mjs`. | F20a | brukerens valg |
| S2 | macOS App Store (sandkasse, sertifikater). | F23b | brukerens valg, senere release |
| S16 | Struktur- og vedlikeholdsklager fra seks agenter (K1 til K10). Gjenstår: K7, K9 og resten av K8 (`Command` mot `CasOp` er en oversettelse, ikke en kopi); K3: svartypen per kommando i `ui/src/generated/commands.ts` er skrevet for hånd og sjekkes ikke mot hva handleren svarer; K6: likningsskrivingen i `conic.rs` er visning og blir i api. 3D-syntaksen i space og geo er bare en delvis kopi med ulike regler; bare småhjelpere kan deles. | [klager](review/2026-12-14/klager/README.md) | Forslag fra agentene; brukeren ba om gjennomgangen. |
| S17 | Innstilling for å feste CAS-feltet til venstre eller høyre side (idé fra brukeren etter VoiceOver-kjøringen 2026-12-15). Q39: noteres, bygges ikke nå. | VoiceOver-kjøringen | brukerens valg |
| S18 | Histogram med grenser Excel ikke kan vise (negative eller desimaltall) eksporteres som et bilde fra en egen tegner (`render/raster.rs` `histogram`), ved siden av `SheetChart.tsx`. Endringer i diagrammet må gjøres begge steder, og bildet har enklere regler for tallene. Forslag: la grensesnittet lage bildet fra samme SVG, eller la motoren tegne SVG-en for skjerm, PDF og bilde. | W45 | agentens forslag |
| S19 | Webappen: nylige filer og sikkerhetskopi på disk (tidligere V23). Lagring per fane er bygget. | Samtalen 2026-12-16 | Brukerens valg 2026-12-16: bygges etter betaen. |

## Uprøvd (P)

Gjenstående kontroller og målinger.

| Kode | Punkt | Kilde | Status |
|---|---|---|---|
| P1 | VoiceOver er prøvd 2026-12-15 (8 av 8 i `pnpm -C ui a11y:voiceover`, [TESTING.md](TESTING.md)). Åpent: sjekklisten i `universell-utforming.md` («Sjekkliste for VoiceOver») er ikke krysset av (rotor, grafikk, regneark, sannsynlighet, dialoger, språk, kontrast krever manuell VoiceOver); navnet på en rad og hva VoiceOver leser først må sjekkes; NVDA i Windows-VM-en er neste steg; JAWS er ikke planlagt. | [universell-utforming.md](universell-utforming.md), [python-ui-forslag.md](python-ui-forslag.md) | [kode] Alle punktene i sjekklisten er `[ ]`. |
| P3 | Bildebudsjett ved tung tegning og gliderslipp. | [Ytelse](ytelse.md) | Første tegning 35 ms i median. Siste slipp i scenario g 161 ms i median med parallelle midtpunkter. Minne for 100 angresteg med 9 000 endrede celler gikk fra 143 til 104 MiB. |
| P4 | Webappen: Safari (ikke kjørt, se under), nettleserens egne dialoger i Firefox og Safari (lagringspanel, filvelger, nedlastingstillatelse), Chromiums ekte lagrings- og åpne-dialoger og spørsmålet om skrivetillatelse etter Åpne (B19 er prøvd med velgere i minnet), ny motor etter en ekte panic (omstarten er prøvd med en simulert `crashed`), Python-kode som var på vei da motoren stoppet (svarutkast flyttes og er prøvd; Python-koden er ikke fulgt opp; er kopien eldre enn siste fanebytte, kan et utkast erstatte et svar i feil oppgave, se `webapp.md`, kjent begrensning, orkestratorens valg), import av CSV, egne verktøy og Python-filer, GIF- og verktøyeksport, PDF-en nettleserens utskriftsdialog lager, og lastetid for 12 MB wasm over nett. | «Virker ikke» og «Målinger» i [webapp.md](webapp.md) | Chromium lokalt er kjørt (`smoke:web`, `e2e:web`). Ekte Firefox 162 er kjørt 2026-12-15 (W25): `e2e:ekte firefox` 15 av 15. Ekte Safari er **ikke** kjørt: brukerens egen Safari kjørte allerede, og safaridriver kan bare styre en Safari den selv starter. Avslutt Safari (Cmd-Q) og kjør `pnpm -C ui e2e:ekte safari`; Safari-spesifikke detaljer (Ctrl+S, Safaris spørsmål om nedlasting) er ikke prøvd. Kanttilfeller i `ui/e2e-ekte/harness.mjs`, ikke rettet (W25): (E1) `stop()` venter forgjeves på en driver som er drept med signal (`exitCode` er `null`, `signalCode` er satt), så serveren og arbeidsmappen ryddes ikke; (E2) SIGTERM rett til testprosessen avslutter ikke økten før driveren tvangsstoppes, så Firefox kan bli stående, og en driver som er startet men ikke klar, er ikke registrert for stopp; (E3) vakta fanger `node …/e2e-ekte/kjor.mjs`, men ikke `node kjor.mjs` kjørt fra `ui/e2e-ekte/` (`agent-guard.sh`). |
| P5 | `.setika` og installasjonen, det som ikke er prøvd: installasjon som bruker uten administratorrettigheter (VM-brukeren `elev` er administrator, i strid med trinn 4 i `windows-test.md`); SmartScreen og interaktiv installasjon og avinstallering; dobbeltklikk med musa i Utforsker og Finder; at appen som kjører, kommer foran Utforsker på Windows (én kopi, Q22); et installert og signert Mac-bygg i Programmer. Avinstallering etterlater WebView2-data i `AppData\Local\no.setika.desktop`. Ikke sett: koordinatfeltet sammen med den vannrette zoomstripen i et smalt grafikkort. | R2-UI i [beta runde 2](review/2026-12-13/beta/runde2/funn.md) | [kjørt] 2026-12-14 på main 9da75732: NSIS-pakken installert stille i VM-en med tilknytning i HKCU, `.setika` åpnet gjennom skallet, og stille avinstallering fjernet tilknytningen. På Mac åpnet en debug-`.app` fila med `open`, både kaldt og i appen som kjørte, og spurte «Lagre endringene?» først. |
| P13 | Diagrammene (B30 Q46, Q47 og Q49): ikke prøvd i Mac-appen (WKWebView), og XLSX-diagrammene er ikke åpnet i Excel. | [besvarelse.md](besvarelse.md) «Diagrammer og Excel» | [kode] Dekket av Rust-tester og `ui/e2e/sheet.test.mjs` i Chromium. |
| P14 | Webappen i Safe Exam Browser er ikke prøvd i SEB (macOS og iOS; Windows-SEB er en annen motor), heller ikke nedlasting og filvelger med de anbefalte innstillingene, hosting over https med COOP og COEP, eller hva SEB gjør når WebKit-prosessen krasjer. Krasjer eller avsluttes SEB, får eleven ikke tilbake arbeidet (følger av at andres kopier ikke tilbys, H8). PDF-en av sidebilder (Q54) er heller ikke prøvd i SEB, i den gamle WebView-en, med minnet lerretet får på iPad eller med 3D-figur i besvarelsen. | «Safe Exam Browser» i [webapp.md](webapp.md) | [kode] Lest i SEB-kilden og dekket av `e2e/web.test.mjs` og `web-lagring.test.mjs` med `window.SafeExamBrowser` satt. [kjørt] WKWebView-prøven `ui/e2e-ekte/wkwebview/seb.sh`. |
| P15 | Lagring per fane i webappen er ikke prøvd i (tidligere V1): Safari, Firefox, ekte nettleserstenging, Safaris 7-dagersregel og ekte full kvote; at en lukket fane som åpnes igjen ikke melder `reload`; at en fane nettleseren har lagt bort for å spare minne (Memory Saver, iPad) ikke får `pagehide` (får den det, og siden verken er omlasting eller `wasDiscarded`, slettes arbeidet). | «Lagring per fane» i [webapp.md](webapp.md) | [kode] Prøvd i Chromium og WebKit (`e2e/web-lagring.test.mjs`). |
| P16 | Tiden grafikken og regnearket bruker når binomisk og hypergeometrisk regnes eksakt per punkt (`DistributionCommand::evaluate`, innenfor `EXACT_WORK`), er ikke målt. | Kjøringen 2026-12-16, sporet `stat` (R9) | [kode] |
| P17 | «Endret på disk» og sikkerhetskopiene er ikke prøvd mot OneDrive (krever en ekte konto). | E26 (4), stedfortrederen 2026-12-17 | [kode] |
| P18 | Ikke sett i den ekte appen: gjenopprettingsdialogen med flere kopier og «Lagre og gjenopprett» (E26 (1), bare e2e), «Definisjonsmengde …», kommandotreffene i «Alle verktøy» og Kalkulatorens tomme tilstand (bare Chromium); et fullt regneark med over 2000 synlige celler er ikke målt mot `HUGE_FAN_OUT`. | Sporet `ui` | Uprøvd. |
| P19 | Tiden `Løs` bruker i webappen (wasm) når eksakt vei og søk hver har opptil 4 s: målt bare nativt (release: 0 av 368 vanlige rader brukte opp budsjettet; debug: 3). | E58 (6), godtatt på målingen av stedfortrederen 2026-12-17 | Uprøvd. |
| P20 | Windows på en fysisk maskin: berøring og penn, flere skjermer med ulik skalering, flytting av vinduet mellom skjermer, høy DPI på ekte skjermer og en ekte OneDrive-mappe (se også P17). VM-en har én virtuell skjerm og mus. | B5, kjøringen 2026-12-17 | Uprøvd. |

## Utsatt til SEB er på plass

**P2 og eksamensdelen av B9.** Brukerens beslutning 2026-12-12 gjelder både vindushåndtering og PDF-eksport i eksamensmodus. Når SEB er på plass, gjenstår testing i appen på hver plattform. Simulert eksport og avbrudd er testet i `crates/setika-api/tests/it/delivery.rs`. Se [eksamensmodus.md](eksamensmodus.md).
