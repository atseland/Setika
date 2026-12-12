# Gjenstår: alt vi må gjøre eller ta stilling til

Én liste over åpne punkter, laget 2026-12-09 etter bestilling fra brukeren. Kildefilene beholdes og er
sannhet for detaljene; denne filen peker dit og kopierer ikke lange notater.

## Slik holdes lista ved like
- Et punkt fjernes når det er **bygget og sjekket i koden**, i samme commit som bygger det. Flytt det til
  «Lukket ved rydding» nederst med commit eller filbevis, og fjern det neste gang lista ryddes.
- Nytt åpent punkt, ny feil eller nytt valg som venter på brukeren: legg det inn her i samme commit som
  det oppstår, med lenke til kilden.
- Oppdater kilden også (backlog-filen punktet kommer fra), men ikke kopier teksten hit.
- Kodene her (B1, V1, E1, S1, P1 …) gjelder bare denne filen. Kildens egen kode står i kolonnen «Kilde»
  (F4, A9, V5 …), fordi kildene bruker samme bokstaver om andre ting (V1–V6 i `en-flate.md` er historiske).
- Merking: **[kode]** = sjekket i koden 2026-12-09 (fil og linje oppgitt der det går). **[docs]** = står i
  et dokument, ikke sjekket i koden. **[forslag]** = agentens forslag, ikke vedtatt av brukeren.
- Kun brukerens valg er «bestemt». Alt agentene har valgt eller foreslått, står som forslag eller under
  «Må tas stilling til».

## Bestemt av brukeren, ikke bygget (B)

| Kode | Punkt | Kilde | Status |
|---|---|---|---|
| B1 | Tekst som er skrevet inn bevares ved vindusbytte (alt-tab): rest. Bygget og målt i WKWebView på macOS (`0eb1da3`, `ui/src/windowFocus.ts`). Ikke målt i WebView2 på Windows eller WebKitGTK på Linux; løsningen antar at aktivt element er uendret ved `blur` når vinduet mister fokus. Ulagret tekst overlever ikke fanebytte i appen (bevisst, eleven har klikket). | F3 i [laererinnspill-backlog.md](review/2026-12-08/laererinnspill-backlog.md) | [kode] macOS ferdig; Windows kan måles i VM-en på hermes, men for hånd: under en WebDriver-økt emulerer WebView2 fokus (se P5). |
| B5 | Verifisere Windows-bygget: kjør `python-selftest.yml` på Windows og test for hånd på en ekte PC (UI, filvelger, skalering). | F23a i samme fil; H4 og Q8 i [TESTING.md](TESTING.md) | [kode] Selvtesten er kjørt tre ganger på `windows-latest` 2026-12-09 (23 sjekker; to grønne, én med feil, se E24). Workflowen lagrer nå debug-appen som artefakten `skolecas-app-windows-debug` (grenen `windows-bygg`). Prøvd for hånd i Windows 11-VM-en på hermes: appen starter, CAS regner, ≟ vises, 3D tegnes. `ui/e2e-app` er grønn i VM-en 2026-12-10, to løyper på rad (WebView2, WebGL 2 uten GPU), og B9-testene `oppgaver` og `pdf` likeså. Oppsett og drift: [windows-test.md](windows-test.md). Gjenstår: filvelger, skalering, ekte PC og B1. |
| B9 | Rester etter oppgaver, besvarelse og PDF. | [besvarelse.md](besvarelse.md) | [kode] Faneflytting, grafutsnitt, samlet figurgrense, kø for lange logger og opprydding av frie punkter er rettet. WebGL og PDF-eksport er testet i Mac-appen. 3D per deloppgave og valgfrie vedlegg for regneark og Python per oppgave er testet i eksportert PDF på Mac. Eksport og avbrudd i eksamensmodus er testet med simulert utskrift og logg i `tests/delivery.rs`. Gjenstår eksport i selve appen i eksamensmodus (avslått) og særskilt kontroll av U3/U4/U7/U11 fra fase 4 i appen. Kjente begrensninger: (1) den første PDF-utskriften i en økt i WKWebView blir blank, årsak ukjent; `export_pdf` sjekker sider og skrift og skriver ut på nytt. (2) På macOS leser pdftotext og pdfjs variablene i CAS-radene feil (`A` som `!`, `x` som `$`); PDF-en ser riktig ut, men søk og kopiering av matten gir feil tegn. Quartz bygger inn to utsnitt av STIX Two Math, og bare det ene har ToUnicode. Ikke rettet. |

## Må tas stilling til (V)

Ingen åpne avklaringer fra runden 2026-12-12.

## Kjente feil elever eller lærere kan treffe (E)

Alle er ikke rettet. Størrelse S/M fra kilden. «Ikke gjenskapt» betyr lest i koden eller beskrevet, ikke sett i appen.

| Kode | Feil | Kilde | Status |
|---|---|---|---|
| E10 | F16: kubikkveksten i `cas_rows` og grafpunktene i `draw_list` er rettet (ny CAS-rad 3,9 MB → 295 kB, bytte til CAS-fila 14,6 MB → 267 kB sammen med rettingen av doble hentinger). Igjen: (a) den store fila sendte 3,7 MB øyeblikksbilde per drasteg der under 1 kB er endret (rettet med K1/K2: 2 kB; flytte punkt 254 → 227 ms, men motoren bygger fortsatt alle listene for å sammenligne, og transporten på ca. 129 ms følger ikke bytene, se «Objekter og rader som endringer»), og `cas_rows` tok 135 ms rett etter en endring (rettet: radene som ikke kan være endret, spilles av, nå 47 ms; ny CAS-rad og nytt objekt regner fortsatt alt, ca. 250 ms i den store fila, og ca. 24 ms er fast arbeid per rad også ved avspilling, se «Rader etter en endring»); (b) dra i 100 objekter var 33 ms per steg; nå ett bilde (17 ms) i Chromium («Dra-steget i hovedtråden»), ikke målt i WKWebView og WebView2; (c) `sync_where` vokser med kvadratet av radene den berører (ikke målt). K1 og K2 er bygget; K3 (stilene som tabell i `draw_list`) krever endring i kontrakten. | [ytelse.md](ytelse.md) («Datamengden mellom motor og grensesnitt (11. desember 2026)», flaskehals 4) | [målt] 2026-12-11. K3 er [forslag]. |
| E13 | Eldre dokument med over 10 000 objekter uten CAS-rader kan ikke lagres (`file.tooManyRows`). Brukeren har sagt at ingen gamle filer finnes. | F14 | [docs] Ikke rettet; trolig uten konsekvens. |
| E19 | Objekter uten rad i eldre filer får rader nederst, så CAS-rader over dem ser dem som frie symboler. | en-flate-backlog.md | [docs] Følge av Q10 R-b. |
| E20a | Svært smale topper, røtter uten fortegnsskifte og andre grenser enn lineære og rasjonale andregradsgrenser. | [Numeriske begrensninger](../crates/skolecas-cas/LIMITATIONS.md) | [kode] `numeric_leftovers.rs` dekker nå også `ln(x^2-1)+27+x=0` like over 1. |
| E20b | Faktorer av grad fire og høyere uten rasjonale røtter og store kandidatmengder. | [Begrensninger](../crates/skolecas-cas/LIMITATIONS.md) | [kode] Eksempelet med to tredjegradsfaktorer er rettet og testet i `numeric_leftovers.rs`. |
| E23 | Windows-bygget får Python-pakkene ukompilert (tregere import): `pyodide py-compile` (pyodide-build 0.39.4) krasjer på Windows med `WinError 32` når den sletter et hjul den selv har åpent. Før `a369e07` ble settet halvt kompilert, og contourpy ble nektet lastet («Failed to fetch», feil sjekksum). Nå kompileres en kopi, og feiler det, brukes originalen. Mulig retting: lag Pyodide-settet på Linux/macOS og bruk det i Windows-bygget (det er det samme wasm). | Selvtestkjøring 48348386865 | [kode] Feilen i pyodide-build er sett i loggen, ikke meldt oppstrøms. |
| E22 | Eksporterte animasjoner, SVG og PNG har ingen tekstlig beskrivelse; egne verktøyfeil finnes bare på bokmål; plassering av gliderfelt og tekstobjekter i grafikken bare med peker; fylling mot høyre i regnearket krever peker. | [universell-utforming.md:97](universell-utforming.md) | [docs] Kjente mangler. |


## Senere (S)

| Kode | Punkt | Kilde | Hvem sa det |
|---|---|---|---|
| S1 | Lineær tekst og «kopier som tekst» for leselist (str. L). Ikke i første release; må prøves med ekte bruker. | F20a | brukerens valg |
| S2 | macOS App Store (sandkasse, sertifikater). | F23b | brukerens valg, senere release |
| S3 | Avbryt tung beregning; mulig liten spinner etter 1 s. | F21 | brukerens «kanskje» |
| S4 | Flytte og lukke paneler. Trolig løst av annen layout enn GeoGebra. | F6 | brukerens «kanskje» |
| S5 | Skjæring kurve–kurve og kurve–flate i 3D (XL). | F25b | [forslag]: ikke prioritert |
| S6 | Kommandoer og funksjoner fra [gap-analyse.md](gap-analyse.md) avsnitt 4: `Zip`, `Kryssprodukt`, `Re`/`Im`/`Konjugert`/`Arg` og kompleks visning, polynomdivisjon med rest, histogram og boksplott som kommandoer, `ZoomInn`/`ZoomUt`/`Vinduoppsett`, PDF-eksport av grafikken (besvarelsen har PDF, B9), trig-ulikheter uten intervall, dokking av paneler. [kode]: ingen av kommandonavnene står i `commands.rs`. | gap-analyse.md | [forslag] |
| S7 | Pandas i Python. | [python-kjoring.md:12](python-kjoring.md) | utsatt (agent) |
| S8 | Videre utbygging av testregimet: flytte tester ned, fasitfiler, Vitest. Se V4. | TESTING.md | [forslag] |
| S12 | Ekstra kall ved bytte som fantes på main (Codex-review av `t3/dedupe-view-load-requests`): (F3) bytte fra 3D til en CAS-oppgave med et annet lagret utsnitt ber om én `draw_list` med det gamle kameraet før det lagrede (`ui/src/graphics/content.ts`); (F5) bytte mens Steg for steg viser et valgt steg gir et ekstra `ui_snapshot` fra oppryddingen i `ProtocolPanel` (`change(protocolApi.show(null))`). Bare ytelse, ikke feil innhold. | Codex 2026-12-11 | orkestratorens forslag |
| S14 | Objekt-id-er over 2^53 (mulig fra en importert 3D-fil, `record.rs`) blir like tall i JS. Fantes på main for valg og kommandoer; med K1 kan i tillegg et nytt objekt i en endringsliste erstatte et annet i `ui/src/listChanges.ts`. Løses med id-er som tekst på tråden eller en grense ved import. Også: etter bytte fram og tilbake uten henting imellom sender motoren `changes`, ikke `all` (innholdet er riktig). | Codex 2026-12-11, K1 F1/F2 | orkestratorens forslag |
| S13 | Lint trinn 2, etter ytelsesbølgen. **ui-delen er bygget** på grenen `t3/ui-solid2-lint-cleanup` (ikke flettet ennå): alle typebevisste regler, `solid/reactivity` (23 begrunnede unntak, 19 navn i `customReactiveFunctions`: orkestratorens forslag), `no-non-null-assertion` (3 unntak) og lint av `ui/e2e*` og `ui/scripts` (node:test-kallene unntatt fra `no-floating-promises`) er `error`; feil brukeren ser, går gjennom `reasonText`. F1/F4-rester står i kartleggingen. Merk: S11 (a) strider mot Solids råd om ikke å bruke `untrack` for å stille advarselen. **Rust-delen er bygget** på grenen `t3/enable-rust-clippy-lints` (ikke flettet ennå): `nonminimal_bool`, `cast_lossless`, `manual_midpoint`, `float_cmp`, `redundant_clone` og rustc `unused_qualifications` i rot-`Cargo.toml`; `unwrap_used`/`expect_used` som `#![warn]` i hver `lib.rs`/`main.rs` (hjelpekoden under `tests/`/`examples/` har treff i 94 filer; mekanismen er implementererens forslag) med `clippy.toml` som slipper dem i tester. F7 rettet (se kartleggingen). Svakhet: `#[expect(clippy::expect_used)]` står på hele store funksjoner (`run`, `python_to_graphics`, `stats_to_graphics`, `Memo::get`), så en ny `expect` i dem slipper gjennom; snevres inn til blokker eller hjelpefunksjoner ved neste berøring [forslag]. Lexeren er ryddet (`allow` på `mod lexer;` fjernet; `split_word` uten `expect`, `scan_word` har `#[expect]` fordi begge kallerne sjekker bokstaven). Gjenstår i Rust: `src-tauri/build.rs` dekkes ikke av unwrap-lintene. Ikke slått på (orkestratorens valg): casts (`cast_possible_truncation`, `cast_sign_loss`, `cast_possible_wrap`, `cast_precision_loss`, `as_conversions`), `needless_pass_by_value`, `match_same_arms`, hele `pedantic`: mye støy, liten gevinst. | [lint-kartlegging.md](review/2026-12-11/lint-kartlegging.md) L4, F1–F7 | brukerens valg (to trinn, 2026-12-11) |
| S9 | Bygges ikke: egen konvertering til matematikkpunktskrift bygges ikke (brukerens valg, F20b). Leselist-programvaren konverterer selv. | F20b | brukerens valg: bygges ikke |
| S11 | Solid 2, dev-konsollen: (a) lesinger som er usporet med vilje (`STRICT_READ_UNTRACKED`) kan pakkes i `untrack()`; (b) fokushåndterere som skriver signaler og ikke er merket `ownedWrite` (CalculatorPanel, MathKeyboard, Toasts, CommandHelpDialog, `focusin` i `keyboard.ts` og CompletionLayer) kaster i dev hvis en opprydding gir dem fokus; (c) `HUGE_FAN_OUT` i SheetPanel (3000–5000 celler leser samme memo), til ytelsesarbeidet. Bare dev, prod er uberørt. | [fase2.md](review/2026-12-11/solid2-grunnlag/fase2.md) | [forslag] fra agenten i fase 2 |

| S15 | Manuelle mengdeoperasjoner (`selection.ts:14`, `GraphicsView.tsx:85`, `SettingsPrint.tsx:57`) kan bli Set-metoder med ES2025-lib, hvis WKWebView og WebView2 har dem. | F5 i [lint-kartlegging.md:57](review/2026-12-11/lint-kartlegging.md) | [forslag]; støtten i webvisningene er ikke sjekket |

## Uprøvd (P)

Ting som er bygget, men aldri prøvd der de brukes.

| Kode | Punkt | Kilde | Status |
|---|---|---|---|
| P1 | VoiceOver (WKWebView), NVDA og JAWS er ikke prøvd. Sjekklisten i `universell-utforming.md` (linje 141–163) har ingen avkrysning. Navnet på en rad og hva VoiceOver leser først må sjekkes. | [universell-utforming.md](universell-utforming.md), [python-ui-forslag.md](python-ui-forslag.md) | [kode] Alle punktene er `[ ]`. |
| P2 | Eksamensmodus er avskrudd med vilje (`EXAM_MODE_ENABLED = false`, `crates/skolecas-api/src/contract.rs:10`). Vindushåndteringen (fullskjerm, lukking, minimering, «Avslutt» fra Dock, fokus rundt filvelgere) er enhetstestet, men ikke prøvd; prøv på hver plattform før den slås på. | [eksamensmodus.md:112](eksamensmodus.md) | [kode] Bekreftet at modusen er av. |
| P3 | Ytelse over budsjett: p95 20–26 ms under høy last i scenario e; slipp koster opptil 87 ms; første tegning av tunge implisitte kurver; angrelogg med tusenvis av endrede objekter. `objects` følger nå med i `ui_snapshot` (ca. 0,73 kB per objekt). | [ytelse.md](ytelse.md) («Det som gjenstår») | [målt] 2026-12-11: scenario e kan ikke kjøres (`Ekstremalpunkt` gir `cas.usage`, se ytelse.md); resten ikke målt på nytt. |
| P11 | Små doble kall som er igjen etter rettingen av flaskehals 4: oppstart henter `ui_snapshot` to ganger (begge små), og bytte til en CAS-fil henter `a11y_view` to ganger (kilden ikke sporet). | [ytelse.md](ytelse.md) («Retting av doble hentinger») | [målt] 2026-12-11. Ikke rettet. |
| P4 | Ting fra gjennomgangen som ingen har prøvd for hånd: «Lag glidere» som setter rader over, «Gå til rad n», slettemeldingen med angre, 3D med CAS-panelet, størrelsen på mønstermerket ved øyet. | en-flate-backlog.md («Ikke sett i appen») | [docs] Sett bare i skjermbilder fra `gjennomgang.test.mjs`. |
| P5 | Windows-appen (se B5) og macOS i den ekte appen utover `pnpm -C ui e2e:app`-røyktesten. | TESTING.md H4 | [kode] Røyktesten finnes (`ui/e2e-app/smoke.test.mjs`). På Windows er selvtesten, en kort prøve for hånd og `ui/e2e-app` kjørt i VM-en (B5). `vindusbytte.test.mjs` sier ikke noe om B1 i WebView2: testene sender focus/blur selv, og WebDriver-pluginen slår på fokusemulering i WebView2, så et ekte vindusbytte gir ingen focus/blur under en økt (pluginens README). |
| P8 | Escape lukker dialoger på Windows? I `ui/e2e-app/smoke.test.mjs` («Om SkoleCAS») lukkes ikke dialogen av Escape fra WebDriver i WebView2. Diagnosen: fokus er på lukkeknappen i dialogen, `keydown Escape` kommer fram til dokumentet, men `cancel` kommer aldri. I WKWebView og Chromium lukker den samme testen dialogen. Det er ikke avklart om et ekte tastetrykk lukker den. Prøv for hånd i VM-en (RDP): åpne «Om SkoleCAS», trykk Escape. Virker det ikke, trenger `Dialog.tsx` egen Escape-håndtering. | Windows-kjøring 2026-12-11 | [kode] Testen er rød på Windows. Etter lint-bølgen (`4cda5428`, run 48783776939) er P8 fortsatt den eneste røde av 24 (også ved omkjøring). Det var ingen nye feil. |
| P7 | Ikke undersøkt: om siste CAS-rad kan scrolles opp på tavla, og om en hjelpeboks dekker svaret. | laererinnspill-backlog.md («Allerede løst») | [docs] |

| P12 | Hvilke filtyper eksamenssystemet (EPS) tar imot for besvarelsen. Udirs liste for gruppeopplasting har pdf, docx og ggb. | [besvarelse.md:220](besvarelse.md) | [docs] Ikke sjekket. |

## Lukket ved rydding (2026-12-12) + tidligere rettelser

Bygget og sjekket. Fjernes neste gang lista ryddes. (Punktene fra ryddingen 2026-12-09 er fjernet; de står i git-historikken.)

| Punkt | Bevis |
|---|---|
| E20c | Brukerens valg O1 og O2. Matrise ganger punkt eller vektor følger endringer i 2D og 3D. `Element(A; rad,kolonne)` teller fra 1. Testet i `cas_matrix_series.rs` og `cas.test.mjs`. O3 (hele figurer) er et valgfritt fremtidig tillegg. |
| B16 | [Gjennomgang](review/2026-12-08/tester/README.md). Styrket tester og erstattet faste pauser. Flyttet 60 Python-eksempler og matematiske kontroller i grafikk og 3D til lavere testlag. Agentens begrunnelse for å beholde tester av brukerhandlinger står i gjennomgangen. |
| B12 | `pnpm -C ui python:core` kjører 66 tester uten UI. Lagt til i `.githooks/pre-push` etter brukerens valg. |
| B15 | MathLive i CAS er bygget og testet i `mattefelt.test.mjs`, `cas.test.mjs` og Mac-appen (`smoke.test.mjs`). Brukerens valg er bevart i [arkitekturen](ARCHITECTURE.md#latex-inngangen-cas-feltet-i-mathlive-b15). |
| E20d | Alle åtte eksempler gir eksakte antideriverte. `numeric_leftovers.rs` sammenligner den numeriske deriverte med integranden. |
| E20e | `Rekke(r^k; k,0,∞)` gir symbolsk sum med konvergensvilkår i `cas_matrix_series.rs` og `cas.test.mjs`. |
| B17 | «Forkast utkast» gjenoppretter godkjente punkter etter avvisning. Oppgavebytte er testet i `regresjon.test.mjs`. |
| B2 | Brukerens valg. Aksenavn lagres i 3D og kan angres. Dokumentets navn kan endres under eksamen. Testet i `space.test.mjs` og `session/tests/settings.rs`. |
| B13 | Brukerens valg. `smoke.mjs` krever elleve beståtte elevflyter i hver av Chromium og WebKit før push. |
| V1 | Brukerens valg. Forklaringer, ukjent Q, formel, rullemerke, fokus og forslag er sjekket i `CasRow`, `Clip`, `SettingsProperties`, `cas_tool_rows.rs` og `ytelse.test.mjs`. Merknaden om definisjoner utgår. |
| V2 | Brukerens valg. Radmerking, feil ved senere definisjon, innsetting ved markøren og dialogene beholdes. Punkt får form og farge. `cas_tool_rows.rs` tester `LinjestykkeMedLengde(A, 3)` fra verktøy og tastatur. |
| V3 | Brukerens valg. Godkjenning av testgjennomgangen. Se B16. |
| V4 | Brukerens valg. Vitest, lagret SymPy-fasit, fem samtidige testfiler, testvalg fra stier og to nettlesere. Se `TESTING.md`. Ingen samling av alle testbinærer uten målt gevinst. |
| V6 | Brukerens valg. Fra regneark og markerte punkter til regresjon. Direkte minste kvadrater er valgfritt. Testet i `regresjon.test.mjs`, `sheet.test.mjs` og `regression_view.rs`. |
| V7 | Brukerens valg. `Skjæring(kurve, plan)` søker numerisk i parameterintervallet, ellers i [−10, 10]. Se `space_rows.rs` og `space.rs`. |
| V8 | Brukerens valg. Desimalregelen i kalkulatoren med eksakt verdi for videre regning. Se `calculator.rs`. |
| V9 | Brukerens valg. Eksakt buelengde ved fullstendig kvadrat og utelatelse av terrassepunkter er dekket i `arc_length.rs` og `extreme_points.rs`. |
| V11 | Brukerens valg. Dokumentvalg angres i rekkefølge med objektendringer. Standardvalg holdes utenfor. Se `document_choices_follow_edits_in_history`. |
| V13 | Brukerens valg. Om viser lisensopplysninger for pakkene i Mac- og Windows-byggene. Oppdater listen med `python3 ui/scripts/licenses.py` etter endringer i avhengigheter. |
| V17 | Brukerens valg. Bruker knappene fra designsystemet og samme varsel i app og forhåndsvisning. Gjenbrukte regler fra Utforsk ligger i `input-menu.css`. |
| V18 | Brukerens valg. Semikolon, parametre og symbolske grenser. Se `semicolon.rs` og `piecewise_commands.rs`. |
| V5: Senere valg av parameterverdi | Brukeren regner dette som løst med `Bytt(f; a=2)`. Automatisk visning ved endring av en annen rad er ikke bygget. |
| E9: Redigering til eget verktøy | [kode] `eval_custom_at` setter utdata på radens plass. M14 i `en_flate_review.rs` tester flere resultater, referanser og Angre. Egne verktøy er fortsatt av i grensesnittet. |
| E24: Stopp under pakkeinnlasting | [kode] Python-workeren kobler av avbruddssignalet utenfor elevkoden. `python-packages.test.mjs` bremser scipy, stopper en løkke og sjekker nye importer. Opprinnelig hendelse på Windows er ikke gjenskapt der. |
| E28: Mellomrom i produkter | [kode] Redigerbar LaTeX bevarer skillet i `a b` før navnet `ab` finnes. Testet i `latex_input.rs` og `to-flater.test.mjs`. |
| E29: Samtidige handlinger | [kode] F2, F3, F6, F11 og F12 er dekket med forsinkede svar og hentefeil i `to-flater.test.mjs`. Se [to-flater-backlog.md](review/2026-12-10/to-flater-backlog.md). |
| E2: Rettet graf | [kode] Direkte retting fra `a*x` til `2*x` viser grafen automatisk. En bevisst skjult graf forblir skjult. Begge virket allerede. Se `cas_consistency.rs`. V5 er avklart med Bytt. |
| E7: Glidernavn gjennom flere ledd | [kode] `with_parameters` lar g og h arve glidernavnet i visningen. `cas_consistency.rs` sjekker også tallverdien av h(2) etter flytting. |
| E12: Tolkning og utkast | [kode] `cas_consistency.rs` tester punktalias og parenteser rundt ==. `cas.test.mjs` holder igjen svaret fra «Sjekk i stedet» mens eleven skriver. |
| E14: Måling ved navnekollisjon | [kode] `measured_from` henter figurens parameter. Testet i `cas_consistency.rs` og `exact_measure.rs`. |
| E15: Funksjon definert under | [kode] Virket allerede. `cas_consistency.rs` tester f(2) over og under definisjonen, også etter redigering. |
| E16: Vis skjult funksjon igjen | [kode] `set_shown` beholder koblingen til funksjonen når en annen graf bruker den. Testet i `cas_consistency.rs` og i Mac-appen med `gjennomgang.test.mjs`. |
| E17: Sirkelreferanser | [kode] `cas_consistency.rs` tester at # kopierer likningen og at Løs med $ følger endringer i sirkelen. |
| E30: Skjæringspunkter | [kode] `Groups::of` fordeler punkter likt ved visning og sletting. `cas_points` registrerer numeriske målinger. `cas_consistency.rs` og `cas_names.rs` sjekker også lagring og Markdown etter panorering. |
| B3 Faktorisering | Brukerens valg. `Faktoriser` deler andregradsfaktorer med reelle røtter, `CFaktoriser` tar også komplekse. Testet i `cas_consistency.rs`. |
| B4 Numerisk reserve | Brukerens valg. `Løs` merker numeriske svar med ≈ og forklaring. Eksakt verdi følger videre ved avrundet visning. Testet i `cas_consistency.rs` og `calculator.rs`. |
| B7 Delt integral | [kode] `symbolic/piecewise.rs` skjøter primitive funksjoner med én konstant per sammenhengende intervall. Sprang gir forklaring. |
| V8 Lokale ekstremalpunkter | Brukerens valg. Ender utelates lokalt. `Maks` og `Min` sammenligner oppnådde verdier og grenser for avgrensede intervaller. Testet i `extreme_points.rs` og `piecewise_graph.rs`. |
| E20 Numeriske eksempler | [kode] Testet 59, 60, 61 og 100 perioder med og uten lineært ledd, avvisning ved for mange topper og røtter ved en åpen kant og en pol i `numeric_leftovers.rs`. Tidligere rettelser dekker flate spisser, avrunding i If, ceil og floor og vinkler i CAS. |
| E1: Eulers tall | [kode] `latex.rs` bruker `\mathrm{e}` for konstanten og `exp`. Testet i `table.rs` og `school.rs`. |
| E3: Klikkbart forslag ved desimalkomma | [kode] `InputError.tsx` retter tallet i CAS og Kalkulator og regner på nytt. Testet i `numbers.test.mjs` og Mac-appen. |
| E4: Gradmodus ved eksakt måling | [kode] `measured_from` i `cas_rows.rs` gjør innsatte koordinater om til radianer. I `school.rs` gir avstanden fra `(cos(60), 0)` til origo 1/2. |
| E5: Konstant derivert | [kode] `cas_rows.rs` tilbyr øyet i 2D. Mac-testen i `gjennomgang.test.mjs` viser grafen til `Deriver(2x + 3)`. |
| E8: Elevens strekvalg | [kode] `a11y.ts` beholder streken fra tegningen. `solidLine` skiller heltrukken fra automatisk. `a11y.test.mjs` sjekker prikket og heltrukken graf. |
| E18: Likningssett fra Markdown | [kode] `skolecas-doc/src/export.rs` gir ett sett med klammer. `school.rs` limer resultatet tilbake i CAS. |
| P9: Mønstre i 2D | [kode] A5 i `gjennomgang.test.mjs` og skjermbilder fra Mac-appen viser at B skifter fra firkant til prikk uten ny innlasting. |
| P10: Fokus ved Home | [kode] `ProtocolPanel.tsx` beholder tabellradene ved oppdatering. `cas-tools.test.mjs` kontrollerer fokus etter Home og End. |
| V14: Versjonsnumre | [kode] `app_versions_match_workspace` i `tests/contract/main.rs` sammenligner Tauri og UI med Cargo-versjonen. |
| V10: «Punkter» | Brukerens valg O3. [kode] `cas.newPoints` i de tre språkkatalogene, `cas_tool_rows.rs` og `besvarelse-pdf.test.mjs`. |
| B14: Felles verktøyhode i 2D og 3D | [kode] `e6c67fff`, visuelt kontrollert i Mac-appen på UI-grenen. `cas.test.mjs` bruker det nye hodet ved sirkelkonstruksjon. |
| E6: Opplesing av ≈ og ∨ | [kode] `speech.rs` og `approximate_answers_are_spoken` i `school.rs` dekker enkeltstående svar og alternativer på nb, nn og en. |
| E11: Angremelding og strekmerke | [kode] `layout-ux.css` og A3 i `gjennomgang.test.mjs` holder sendeknappen fri. «Alle verktøy» står øverst. `PatternBadge.tsx` beholder strektykkelsen. F5 lot seg ikke gjenskape i 3D med `z = 5` eller `z = x^2 + y^2`. |
| E21: Python og varig lagring | [kode] `sandbox.ts` sperrer også `navigator.storageBuckets`. Kontrollert i `python-sandbox.test.mjs` uten eksamensmodus. |
| E25: Valgt punkt i skjermleserteksten | [kode] `GraphicsView.tsx` følger koordinatene. `a11y.test.mjs` sjekker teksten etter tastaturflytting. |
| E31: Komma i statistikk og summering | Brukerens valg O1. [kode] `decimal_comma.rs` og `DecimalSuggestion.tsx`. Mellomrom og retting testet i `numbers.test.mjs`, summen også i `gjennomgang.test.mjs`. |
| E32: Kontaktfeil i statistikkdialogen | [kode] `SheetStatsDialog.tsx` viser feil for begge visninger. `sheet.test.mjs` simulerer brudd og gjenoppretting. |
| S10: Midlertidige pakkeunntak | [kode] Fjernet fra `ui/pnpm-workspace.yaml`. Alle fem versjonene ble publisert 10. desember. pnpm godkjente låsefilen uten unntak. |
| P6: 3D-bilde | [kode] [Nytt bilde med CAS-logg](screenshots/3d.png) fra `space-screenshot.mjs`. |
| E26: typebevisste lint-funn i `ui/` (F8) | [kode] `345a0e3f`. «[object Object]» kunne ikke nås med dagens kontrakt (motorens avvisninger er `EngineFailure`/`EngineCrashed` med `toString`); `reasonText` i `transport.ts` gjør det umulig også for ukjente former. Ni async-handlere går gjennom `.catch(fail)` eller fanger selv. Ett hull kunne nås: «Lagre» av en turtle-tegning når `canvas.toBlob` gir `null` (`turtleScene.ts:120`); avvisningen ble borte og leses nå opp. Python-figurer har en ferdig `Blob` og kan ikke feile der. Kopiering viste «Kopiering feilet» også før; nå også ved et synkront kast fra tegningen (forsvar). De andre sju fanget allerede selv (forsvar). De tre switchene hadde bevisst `default`; nå eksplisitte tilfeller. Reglene er `error`. E2e: to nye tester i `besvarelse.test.mjs` (for langt svar, avvisning uten kjent form); 9 berørte filer, 125 tester, 124 bestått og 1 hoppet over (eksamensmodus). At den andre testen ville vist «[object Object]» før, er utledet fra `send()`/`engineError`, ikke kjørt mot gammel kode. |
| E27: lexeren og byteindekser (F6) | [kode] `9a0d24e9`. Ingen panikk: alle indekser flyttes med `len_utf8`, et `starts_with`-treff eller over et ASCII-tegn (`.`, `"`, `_`, `{`), og `Known` bruker `str::get`. `lexer/unicode_tests.rs` låser det: alle par og tripler av 33 biter (æøå, ²³⁻ⁿ₁, gresk, emoji, kombinerende tegn) og 6000 lengre strenger mot `lex` og `parse_with`, med to kontekster; hvert spenn må ligge på tegngrense. Testen fanger en innsatt feil (`start + 2` i `string`). |
| B6: G3-hook før push av `main` (brukerens valg) | [kode] `.githooks/pre-push`, slås på med `git config core.hooksPath .githooks`. Prøvd mot en lokal bare-remote: grønne kjøringer på 92 og 151 s uten lagrede testresultater og 42 s med køens lagrede e2e-resultat (0 s på samme commit som har bestått); en uformatert linje stoppet pushen ved `cargo fmt` etter 1 s; push til annen gren, endret arbeidstre og pushet sha ulik `HEAD` oppførte seg som ventet. LP og røyktesten per område finnes ikke ennå (B12, B13). |
| B11: lint trinn 1 (brukerens valg 2026-12-11) | [kode] Flettet til main i `a1234acb`: `ui/.oxlintrc.json` (oxlint 1.97, `eslint-plugin-solid` 0.20.1 v2, `oxlint-tsgolint`; alle regler `error`), `pnpm -C ui lint` i `build`, tsconfig-flagg, `rust-version = "1.100"` og åtte clippy-lints i rot-`Cargo.toml`. Clippy `-D warnings`, nextest, `pnpm build`, 16 e2e-filer (246/246) og `e2e:app` (24/24) grønne. Utsatt til S13: `solid/reactivity`, typebevisste med treff, `nonminimal_bool`, lint av `ui/e2e*` og `ui/scripts`. |
| B10: Biome som formatter for `ui/` (brukerens valg 2026-12-11) | [kode] `ui/biome.json` (bare formatter, TS/JS, linjebredde 100, `src/generated` utenfor), `pnpm -C ui format`, og `pnpm -C ui build` kjører `biome format .` etter `check-design`. Hele `ui/` formatert i én commit etter Solid 2-flettingen; 8 e2e-filer (112/113) og `e2e:app` (24/24) grønne etterpå. |
| B9: oppgaver som faner, deloppgavemerker, besvarelse og PDF-eksport (brukerens valg 2026-12-10) | [kode] Fase 1–4 flettet inn i main etter Codex-review og én rettingsrunde hver: oppgavefaner, deloppgavemerker `b)` med Alt+D, besvarelsespanelet (svar, ●/○, «mangler svar», figur med «Juster») og PDF-eksport med forhåndsvisning, topptekst og CAS-loggen som vedlegg (filformat 3.2). Sjekket i den ekte appen på macOS og i Windows-VM-en (GitHub-kjøring 48627773929, `oppgaver` og `pdf`, 7 av 7). Rester står i B9 over. |
