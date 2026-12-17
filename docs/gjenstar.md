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

## Fra brukerens testing (T)

Det brukeren reagerer på når hen tester appen selv (fra 2026-12-17). Agenten fører inn punktet med brukerens
ord så snart det er nevnt i chatten, og retter etter «Feil brukeren melder» i `CLAUDE.md`. Et punkt fjernes når
rettingen er sjekket der brukeren så feilen.

| Kode | Det brukeren reagerte på | Hvor (app, web, fil) | Status |
|---|---|---|---|
| T1 | «Jeg liker ikke fargepaletten i mørk modus. Den er anstrengende å se på.» Skal rettes med en gang. | Appen, mørkt tema (`ui/src/design/tokens.css`) | Rettet 2026-12-17: brukeren valgte O3 «Varm kull». Kurvefargene 3 til 6 i `ui/src/styles.css` er dempet tilsvarende (agentens valg). Sett i skjermbilder fra den ekte appen. Venter på brukerens dom i bruk. |
| T2 | Forslagsmenyen i CAS-inntastingen (kommandoer som `Toppunkt(`) er «for voldsom visuelt». Brukerens forslag: vis bare kommandoen på én linje, med en liten info-knapp som henter fram dokumentasjonen. Noteres, ikke rettet ennå. | Appen, CAS-inntasting (forslagsmenyen) | Åpen. |
| T3 | Når en CAS-rad finner et punkt på grafen (eksempel: `Toppunkt(f)` ≈ {(0.552, 0.038)}), skal punktet vises i grafikken automatisk. Nå står raden skjult (øyet er overstreket). | Appen, CAS-rad og 2D-grafikk | Åpen. |
| T4 | Merknaden under numeriske svar («Funnet ved numerisk søk, som kan overse punkter. Det kan finnes flere; sjekk med grafen.») kortes ned til «Numerisk løsning». | Appen, CAS-rad (merknad under svaret) | Åpen. |
| T5 | En referanse til en rad (`$2`) skal gi det eleven ser i raden: resultatet, ikke kommandoen. `$2` etter `Toppunkt(f)` viser nå `liste1 = Toppunkt(f)`, mens `$3` etter `f(x) = 0` viser løsningene. Hvis eksakte verdier skal brukes bak kulissene, skal det ikke synes i visningen (brukerens antakelse om hvorfor kommandoen refereres, ikke sjekket i koden). | Appen, CAS-rader med `$n` | Åpen. Årsaken er ikke undersøkt. |
| T6 | «≈» foran tilnærmede svar er forstyrrende. Brukerens idé: marker eksakt og tilnærmet på en annen måte, for eksempel med samme «≈»-knapp som står til høyre i raden ved eksakte svar, men med bakgrunnsfarge når svaret bare kan gis tilnærmet. Agentens merknad: knappen er en handling (vis tilnærmet), så en egen merkelapp for tilstanden kan være tydeligere. | Appen, CAS-rad (svarlinjen og knappen til høyre) | Åpen, ideen er ikke avgjort. |
| T7 | Større funksjon: klikk på en løsning eller verdi i et svar for å sette den inn ved markøren i inntastingsfeltet. I `≈ x = 0.101 ∨ x = 0.728` skal en kunne ta hele `x = 0.101`, bare `0.101`, eller hele svaret med begge løsningene. Brukerens idé: flere overlappende (nøstede) klikkbokser. | Appen, CAS-rad (svarlinjen) og inntastingsfeltet | Åpen, ønsket av brukeren. |
| T8 | Ny kommando `Høyreside(<rad>, <n>)` som henter ut høyresiden av løsning nummer n fra en rad, for eksempel `Høyreside($3, 1)`. | Kommandoregisteret (`crates/setika-expr/src/commands.rs`) | [kode] Finnes ikke i `COMMANDS` (heller ikke `Venstreside`). Ønsket av brukeren. |
| T9 | En rad med `f'(x)` lager en ny graf med navnet `g(x)`. Grafen skal hete `f'(x)` (eller `f'`), fordi omdøpingen forvirrer elevene. | Appen, CAS-rad og 2D-grafikk | Åpen. |
| T10 | Gangetegnet skal vises som `\cdot` (·), ikke `*`, i inntastingsfeltet (`A * B` vises nå med stjerne). Etter Enter vises `A * B` som `AB` uten tegn; når begge er vektorer, skal gangetegnet (·) vises, så skalarproduktet er tydelig. | Appen, CAS-inntasting og svarvisningen | Åpen. |
| T11 | Algebra-menyen i verktøylinja gir lite. «Eksakt =» og «Numerisk ≈» trengs ikke der, fordi CAS-radene har egne knapper for å bytte mellom eksakt og numerisk. | Appen, verktøylinja (Algebra-menyen) | Åpen. |
| T12 | Kommandoene som blir igjen i Algebra-menyen (Behold, Forenkle, Faktoriser, Utvid, Bytt) har alle samme ikon (±x). De trenger hvert sitt ikon. | Appen, verktøylinja (Algebra-menyen) | Åpen. |
| T13 | «Behold» (la inntastingen stå uregnet, `CasMode::Keep`) flyttes fra Algebra-menyen til knappen for eksakt/numerisk til høyre i CAS-raden, som et tredje valg med «✓» som symbol (brukerens valg 2026-12-17). Henger sammen med T6 (samme knapp). | Appen, CAS-rad (knappen til høyre) og Algebra-menyen | Åpen. |
| T14 | Verktøylinja får «Algebra», «Løs» og «Kalkulus» (i stedet for Algebra, Løs, Derivert, Integral). «Kalkulus» samler Grense, Derivert og Integral, og kategorien «Analyse» i Algebra-menyen forsvinner (brukerens valg 2026-12-17). | Appen, verktøylinja | Åpen. |
| T15 | Feil: et klikk på «Graf» i verktøylinja ødelegger grensesnittet. Det kommer et tomt felt mellom verktøylinja og arbeidsflaten (CAS og grafikk skyves ned), og Graf-menyen (Nullpunkt, Ekstremalpunkt …) havner bak CAS-panelet og blir kuttet. Sett i dev-appen (`cargo tauri dev`) 2026-12-17. | Appen, verktøylinja (Graf-menyen) | Åpen, ikke gjenskapt av agenten. |
| T16 | En knapp med nedtrekksmeny skal lukke menyen når en klikker på den igjen (veksle åpen/lukket). Gjelder alle slike knapper. | Appen, verktøylinja og andre knapper med nedtrekksmeny | Åpen. |
| T17 | Ikonknappene til høyre i verktøylinja (visningsknappene ved «Alle verktøy»: tabell, linje, liste, grafikk) viser ingen beskrivelse når musa holdes over dem. De trenger et verktøytips, og knapper som bare er ikon, bør ha det overalt, også ved tastaturfokus (agentens tillegg). | Appen, verktøylinja (høyre side) | Åpen. |
| T18 | «Besvarelse» og «Forhåndsvis PDF» er i praksis duplikater og skal bli én visning som heter «Besvarelse». Den ser ut som PDF-en blir, men er ikke en PDF: eleven redigerer direkte i den, slik som i dagens besvarelsesvisning (brukerens ønske 2026-12-17). Større endring. | Appen, oppgavelinja (Besvarelse, Arbeid, Forhåndsvis PDF) | Åpen. |
| T19 | Knappene for verditabell, steg for steg og regresjon (ikonene til høyre i verktøylinja) skal vise og skjule panelet sitt. Når panelet vises, har knappen bakgrunn (valgt tilstand); når det er skjult, ingen bakgrunn. | Appen, verktøylinja (verditabell-, steg for steg- og regresjonsknappen) | Åpen. |

## Bestemt av brukeren, ikke bygget (B)

| Kode | Punkt | Kilde | Status |
|---|---|---|---|
| B31 | Etter omdøpingen til Setika (brukerens valg 2026-12-16): (1) brukeren leser navnebyttet i `TRADEMARK.md` og `NOTICE` før notarisering. (4) Det gamle navnet står fortsatt i tekst i repoene `maskin` og `claude-code-harness`; `hooks/{push-lov,test-lov}.json` der peker med vilje på mappen `~/ATSeland/SkoleCAS` (beholdt etter brukerens valg, Q52). Identifikatoren `no.setika.desktop` og filtypen `no.setika.document` er godkjent av brukeren 2026-12-16 (tidligere V22). (1) og (4) gjøres senere (brukerens valg 2026-12-16). | Samtalen 2026-12-16 | [kode] Navn, crates, filendelsene `.setika` og `.setikaverktøy` (Q51) og repoet `atseland/Setika` er byttet. Kjøringer datert før 2026-12-16 (P5, `windows-test.md`, `linux-test.md`) gjaldt appen under det gamle navnet. |

## Må tas stilling til (V)

| Kode | Punkt | Kilde | Status |
|---|---|---|---|

## Kjente feil elever eller lærere kan treffe (E)

Alle er ikke rettet. «Ikke gjenskapt» betyr lest i koden eller beskrevet, ikke sett i appen. Galt svar som ser riktig ut er merket slik.

| Kode | Feil | Kilde | Status |
|---|---|---|---|
| E10 | Rest etter sporet `draing` (flettet 2026-12-17, del 1 c250c8d8 og del 2 3241cc01). Gjelder hvert bilde under draing i den store fila (5 000 objekter). Med motoren og CAS-radene rettet tar «flytte punkt» i `e2e:ytelse` 105 / 116 ms (median / p95), mot 203 / 348 ms før. Målet var under ca. 50 ms. I vanlige filer tar draing ca. 19 ms og glideren ca. 17 ms. Dette står igjen per steg: (1) motoren ca. 31 ms i serie, der `ui_snapshot` tar 24 ms; (2) canvas tegner alle 5 000 objekter på nytt, ca. 18 ms; (3) Solid oppdaterer radene, og `marks` i `ui/src/shared/a11y.ts` bygges for alle objekter hvert steg. Den trinnvise tegnelista ble bygd (ced446c7, cbe669dd) og tilbakeført. Den ga ingen synlig gevinst (104 → 103 ms, selv om lista krympet fra 659 til 3,3 kB per steg), og i små filer kom flere steg ett bilde for sent (18 mot 4 av 88). Forslag fra sporet: lagdelt eller trinnvis canvas, `marks` per objekt, `ui_snapshot` under 24 ms. Hva 672 kB per steg koster over Tauri-kanalen i den ekte appen, er ikke målt. | [Ytelse](ytelse.md) | [kjørt] sporet `draing`, tall i `docs/ytelse.md` og `kjoring/spor/draing.md`. Stedfortrederen godtok 2026-12-17 resten for langkjøringen. Begrunnelsen: det opprinnelige målet var under 100 ms, vanlige filer ligger på ca. 19 ms, og resten er arkitekturarbeid. |
| E109 | `pnpm -C ui affected` har ingen regel for `crates/setika-api/src/dto.rs`, så en DTO-endring peker ikke ut e2e-filene som bruker feltet. | Sporet `rest2` (kjøringen 2026-12-16), utelatt | [kode] sporets rapport. Mindre funn (verktøy). |
| E110 | Punkt på implisitte kurver (`graph/implicit.rs`): (1) et berøringspunkt nærmere x-aksen enn første søkesteg (0,025) finnes ikke av `PunktPå(k, x)` (`x^4 + (y - 0.01)^2 = 1`, `PunktPå(k, 1)` gir «Fant ikke»); (2) en kurvebit som ligger helt mellom to prøvepunkter, finnes ikke; (3) et punkt på en implisitt kurve kan ikke animeres. Meldingen sier «fant ikke», ikke at punktet mangler. | Sporet `vektor` og kontrollen av grenen (kjøringen 2026-12-16), kanttilfelle | [kjørt] (1) gap_runner (PL 2026-12-17); (2) og (3) [kode] sporets rapport. |
| E112 | Kjeglesnitt i flyttall: en ellipse med brennpunkt `Midtpunkt(…)` mot berøringslinja gir ingen punkter uten utsnitt, og nær asymptoten til en hyperbel er posisjonen dårlig betinget (67 579,73 mot eksakt 67 579,76). | Sporet `vektor` (kjøringen 2026-12-16), fantes på `main` | [kode] sporets rapport. |
| E117 | Et punkt dratt med `PunktIAvstand(P, r, v)` skriver ikke raden om, fordi `PointRow` ikke dekker definisjonen. Raden viser da den gamle vinkelen mens punktet står et annet sted. | Sporet `grader` (kjøringen 2026-12-16), fantes på `main` i begge vinkelenhetene | [kode] sporets rapport. |
| E118 | I radianmodus viser definisjonen av et punkt i Egenskaper og konstruksjonsprotokollen vinkelen som et langt gradtall. For eksempel blir `A := PunktPå(c, 0.5)` vist som `PunktPå(c, 28.64788975654116°)`. Verdien er riktig, men eleven kjenner ikke igjen det hen skrev. CAS-raden beholder elevens tekst. Kontrollen foreslår at visningen bruker raden når den fortsatt beskriver objektet (`object.rs` ved `definition_expr`, `props.rs`). | Kontrollen av sporet `grader` (kjøringen 2026-12-16), regresjon fra E114-rettingen | [kode] kontrollen ved kodelesing, ikke sett i appen. PL 2026-12-17 prøvde stedfortrederens vei 2 (12 gjeldende siffer i `angle_literal`) og forkastet den: samme tekst lagres i fila, så lagring og åpning ble ikke lenger eksakt (`conics::tangents_points_on_curves_and_transformations` feilet). Rettingen må derfor ligge i visningen alene, på tre steder: `object.rs` ved `definition_expr` (Egenskaper), protokollen (`flow.rs`) og opplesningen (`a11y.rs`). I tillegg må `props.rs` sammenligne mot den viste teksten, ellers kan lagring i Egenskaper definere punktet på nytt med avrundet vinkel og skrive om elevens rad. Det er mer enn en liten retting. |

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
