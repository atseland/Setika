# Gap-analyse: Setika mot studiene og læreplanen

**Oppdatering 2026-12-12, statusene rettet 2026-12-13.** S6 i [gjenstår-listen](gjenstar.md) ble bygget; tabellene og avsnitt 4 er rettet etter koden. Brukeren forkastet flytende paneler.

- Bruk `Polynomdivisjon(p,q)` for listen med kvotient og rest, `Kryssprodukt(u,v)` i 3D og `Zip(u+v; u,L,v,M)` for parallelle lister.
- `Re`, `Im`, `Konjugert` og `Arg` regner med komplekse tall. Øyet på raden `z:=3+4i` viser punktet (3,4) i 2D.
- `Histogram(L,5)` viser frekvenser i fem like brede klasser. `Boksplott(L)` bruker skolens kvartilmetode.
- `Løs(sin(x)>1/2)` gjentar løsningene med en heltallsparameter. Metoden krever lineære vinkler med samme absolutte vinkelfart.
- I en ny 2D-rad endrer `ZoomInn(2)`, `ZoomUt(2)` og `Vinduoppsett(-5,5,-2,8)` hovedfeltet direkte. Grensene er x-min, x-maks, y-min og y-maks. `Vinduoppsett()` gjenoppretter standardutsnittet. De tre står i registeret `COMMANDS` (`Op::View`, eier `Owner::View`), hjelpen og fullføringen i 2D kjenner dem, og grensesnittet utfører dem (`ui/src/state/viewstate.ts`, `viewCommand`). Ingen motor kjenner dem.
- Grafikk kan lagres som en egen PDF med ett rasterbilde fra 2D eller 3D.

Dato: 2026-12-03, statusene oppdatert mot koden 2026-12-08 og rettet for én flate 2026-12-09 (Graf, Geometri og Utforsk er fjernet, se [en-flate.md](en-flate.md); delappene er nå `cas`, `threeD`, `sheet`, `python`, `probability`, `calculator`). Åpne punkter fra denne analysen står også i [gjenstar.md](gjenstar.md). Kilder: `docs/study/classic6.md`, `docs/study/calculator-suite.md`, `docs/*.md`,
`crates/setika-cas/LIMITATIONS.md`, kommandoregisteret `crates/setika-expr/src/commands.rs` (`COMMANDS`), hjelperegisteret
`crates/setika-api/src/commands_help/registry.rs`, `ui/src/state/layout.ts`, `ui/src/toolbox/tools.ts`, `ui/e2e/*.test.mjs`. Ingen kode er endret, ingen tester er kjørt.

**Status:** *Finnes* = implementert og dekket av kode eller e2e-test. *Delvis* = noe av funksjonen finnes,
resten mangler. *Mangler* = finnes ikke i registeret eller UI-et. Studienes punkter merket «(fra offentlig
kunnskap)» er ikke verifisert mot appen; de er vurdert ut fra det de beskriver.

## 1. Studiefunksjoner → status

### 1a. Classic 6, prioritering (seksjon 9)

| Funksjon | Status | Bevis |
|---|---|---|
| **Må ha:** sammenkoblede visninger (CAS-logg ↔ grafikk ↔ regneark; algebrapanelet Utforsk er fjernet) | Finnes | `ui/src/state/layout.ts` (PRESETS); ARCHITECTURE «Én objektmodell»; e2e `sheet.test.mjs`: «lar celler følge glidere, og objekter følge celler» |
| **Må ha:** inntasting med kommandoer, norske navn + engelske aliaser | Finnes | `registry.rs`, f.eks. `&["Løs", "Solve"]`; e2e `autocomplete.test.mjs` |
| **Må ha:** verktøylinje med geometriverktøy og hjelpelinje | Finnes | `state/layout.ts` (grupper per delapp); `toolbox/tools.ts`; 54 `hint.*`-nøkler i `i18n/nb.json` |
| **Må ha:** CAS-rader, eksakt/numerisk, `$n`-referanser, substitusjon | Finnes | e2e `cas.test.mjs`: «regner ut CAS-rader, og $1 følger raden over»; `Substituer`, `Numerisk`; `components/cas/CasSubstituteDialog.tsx` |
| **Må ha:** glidere med animasjon og synlighetsbetingelser | Finnes | `components/view/SliderControl.tsx` (spill/pause); e2e «skjuler objekter etter vilkår» |
| **Må ha:** tilgjengelighet fra start (roller, etiketter, tastatur) | Delvis | `docs/universell-utforming.md`; e2e `a11y-axe.test.mjs` og `a11y.test.mjs`. VoiceOver og NVDA/JAWS er ikke prøvd («Kjente mangler») |
| **Må ha:** eksport PNG/SVG og eget format | Finnes | e2e `settings.test.mjs`: «eksporterer SVG … PNG og tekstfiler»; `.setika` i ARCHITECTURE |
| **Må ha:** eksamensmodus (låst, begrenset deling) | Finnes, på i appen og som eksamensprofil i webappen (D351) | `docs/eksamensmodus.md`; e2e `settings.test.mjs`: «kjører eksamensmodus med banner, sperrer og logg» |
| **Bør ha:** regneark med formelreferanser og fylling | Finnes | e2e `sheet.test.mjs`: «skriver, regner ut og fyller formler med relative referanser». Fylling mot høyre krever peker (kjent mangel) |
| **Bør ha:** sannsynlighetspanel med fordelingsvisning | Finnes | `components/probability/ProbabilityDistribution.tsx`; e2e `probability.test.mjs` |
| **Bør ha:** egenskapsdialog med faner | Delvis | `components/settings/SettingsProperties.tsx`: fire faner (Grunnleggende, Farge, Stil, Avansert). Ingen egen Algebra-fane |
| **Bør ha:** lag (nivåer) | Finnes | `props.layer` 0–9 i `components/settings/SettingsProperties.tsx`; `geo/style.rs` (`layer: u8`) |
| **Bør ha:** perspektiver som kan lagres og byttes | Delvis | Delapp og om grafikken vises lagres med dokumentet (`restoreLayout` i `state/layout.ts`; e2e «lagrer utsnitt og paneler med dokumentet»). Navngitte perspektiver finnes bare i motoren (`setika-api/src/perspectives.rs`, `perspectiveApi` i `ui/src/backend/dynamicsApi.ts`); ingen UI bruker dem (`PerspectiveMenu.tsx` er borte) |
| **Bør ha:** innstillinger for avrunding, vinkelenhet, språk | Finnes | e2e: «avrunder verdiene som vises», «sin(30) = 0,5 i gradmodus», «husker språk og skriftstørrelse» |
| **Kan ha:** 3D med kamera og flater | Finnes | `docs/kjeglesnitt-og-3d.md`; `ui/e2e/space.test.mjs` |
| **Kan ha:** Grafikk 2 | Finnes | `state/layout.ts` (`graphics2`); `components/app/Workspace.tsx` rendrer `GraphicsView view="graphics2"` |
| **Kan ha:** dynamisk farge | Finnes | `ColorRule` i `setika-geo/src/actions.rs`; `Farge`-kommandoen; `dynamicColour` i `components/settings/SettingsProperties.tsx` |
| **Kan ha:** tekst i grafikk | Finnes | `components/view/GraphicsTexts.tsx`; e2e «tegner tekster og glidere i grafikkfeltet» |
| **Kan ha:** regresjon og statistikkpanel med boksplott | Finnes | Regresjon er algebrakommandoer (`RegLin`, `RegPoly` osv.). `components/sheet/SheetStatsDialog.tsx` («Histogram og boksplott», `sheet.stats.plot`), og `Histogram` og `Boksplott` som kommandoer |
| **Kan ha:** delingslenker | Mangler | Bevisst utelatt; lokal lagring er prinsippet (ARCHITECTURE) |

### 1b. Classic 6, funksjonsseksjoner

| Funksjon | Status | Bevis |
|---|---|---|
| Delapper: CAS (med grafikk og planverktøy), 3D, Regneark, Sannsynlighet, Kalkulator, Python | Finnes | `APPS` i `ui/src/generated/contract.ts` (cas, threeD, sheet, python, probability, calculator), `SubApp` i `crates/setika-doc/src/model.rs` og `PANELS` i `state/layout.ts`. Graf og Geometri finnes ikke som egne delapper; gamle filer åpnes i CAS |
| Perspektiver med flere paneler samtidig, dra/dokke | Delvis | Hver delapp har faste paneler (`PRESETS` i `state/layout.ts`); grafikken kan skjules og bredden dras (`widthOf`). Ingen dokking, og `togglePanel`/`weight` finnes ikke lenger. Brukeren forkastet å flytte og lukke paneler (S4, 2026-12-12) |
| Verktøy: Flytt, Punkt, Linje, Vinkelrett/parallell | Finnes | `state/layout.ts` (`perpendicular`, `parallel`) |
| Median i trekant, aksedeling | Finnes | `median` og `angleBisector` i `state/layout.ts` (gruppen `group.triangle`) |
| Mangekant og regulær mangekant | Finnes | `polygon`, `regularPolygon` i `state/layout.ts` |
| Sirkel med tre punkter, sirkel med radius | Finnes | `circle3`, `circleRadius` i `state/layout.ts` |
| Kjeglesnitt (ellipse, hyperbel, parabel), fem punkter | Finnes | `ellipse`, `hyperbola`, `parabola`, `conic5`; e2e `conics.test.mjs` |
| Vinkel, avstand, areal, stigning | Finnes | `angle`, `distance`, `area`, `slope` i `state/layout.ts` |
| Speiling, rotasjon, translasjon, skalering | Finnes | `reflect`, `rotate`, `translate`, `dilate`; `Speil`, `Roter`, `Forskyv`, `Skaler` i registeret |
| Glidebryter, flytt grafikkfelt | Finnes | `slider`; `ytelse.test.mjs: bevegelser` |
| Bue, sektor, tekstverktøy som verktøy | Finnes | `arc`, `arc3`, `sector`, `sector3`, `text` i `state/layout.ts` |
| Angre/gjør om, søk | Finnes | `geo/history.rs`; `components/app/Header.tsx` |
| Hjelp til kommando (F1) | Finnes | e2e `autocomplete.test.mjs`: «åpner hjelpen … med F1» |
| CAS: `$n`, eksakt/numerisk, substitusjon, grafikk fra rad | Finnes | e2e `cas.test.mjs`: «viser en rad i grafikken, og den følger raden» |
| Regneark: formler, kopiering, referanser | Finnes | `sheet.test.mjs`; `crates/setika-sheet` |
| Sannsynlighet: fordelinger, t-test | Finnes | `probability.test.mjs`: binomisk, normal, t-test |
| Egenskaper: stil, linjetykkelse, punktform | Finnes | `props.tab.style` i `components/settings/SettingsProperties.tsx` |
| Betingelse for synlighet | Finnes | e2e «skjuler objekter etter vilkår» |
| Eksport bilde (PNG, SVG, PDF) | Finnes | PNG og SVG finnes (`setika-api/src/render/svg.rs`, `setika-doc/src/export.rs`). PDF med ett rasterbilde (`export_graphic_pdf`) |
| Utskrift | Finnes | `components/settings/SettingsPrint.tsx`; e2e «viser utskriftsvisningen» |

### 1c. Calculator Suite, «Det beste fra Suite» (seksjon bakerst)

| Funksjon | Status | Bevis |
|---|---|---|
| 1. Tydelig app-velger i headeren | Finnes | `state/layout.ts` `APPS`; `components/app/Header.tsx` |
| 2. Sidebar med få ikoner for paneler | Fjernet | Ingen sidebar (ingen treff på «sidebar» i `ui/src/components` eller `state/layout.ts`); panelene følger delappen (`PRESETS` i `state/layout.ts`), og CAS-flaten har verktøykolonnen i grafikken |
| 3. Ulagrede data-varsel (Lagre / Ikke lagre / Avbryt) | Finnes | `components/app/CloseDialog.tsx`; e2e «lagrer fra spørsmålet når vinduet lukkes» |
| 4. Algebrapanel med forslag og spesielle punkter | Delvis | Algebrapanelet (Utforsk) er fjernet; CAS-loggen har tatt over. Forslag finnes (`components/math/CompletionLayer.tsx`, e2e «foreslår Løs»). Forslag for nullpunkt, skjæring, topp/bunn er ikke verifisert |
| 4b. Eksakt/desimal-veksling | Ikke verifisert | `AlgebraRow.tsx` er borte. Svarformen velges i innstillinger (`prefs.answerForm`, `components/settings/SettingsPreferences.tsx:243`) og i kalkulatoren (`components/cas/CalculatorPanel.tsx:341`); en veksling per CAS-rad er ikke funnet i `components/cas/CasRow.tsx` |
| 5. Glidere for parametre | Finnes | Lages bare eksplisitt: feilen «a, b er ikke definert.» har knappen «Lag glidere a, b» (`components/math/InputError.tsx`); e2e «avviser navn som ikke er definert, og lager glidere bare med knappen» |
| 6. Angre/gjør om og zoom i hjørnene | Finnes | `components/view/GraphicsView.tsx` (`ZOOM_STEP`); `graphics.zoomIn` / `graphics.zoomOut` i i18n |
| 7. Matematisk tastatur med faner | Finnes | `components/math/MathKeyboard.tsx` |
| 8. Eksamensmodus | Finnes, på (D351) | Se 1a |
| 9. Verktøyliste per delapp | Finnes | `PRESETS` i `state/layout.ts` |
| 10. Eget oppsett for Sannsynlighet og Kalkulator | Finnes | `PRESETS.probability`, `PRESETS.calculator` |
| Verditabell | Finnes | `components/sheet/TablePanel.tsx`; e2e «lager verditabell for f(x) = x^2» |
| Kalkulator | Finnes | `components/cas/CalculatorPanel.tsx`; e2e «regner eksakt i kalkulatoren» |
| Statistikk og regresjon fra regneark | Finnes | `stats.rs` (`stats_one`, `stats_pairs`); regresjonen i regresjonsvisningen (D348); e2e «sender tallparene til regresjonsflaten» |
| Lokal lagring som standard | Finnes | `.setika` |

## 2. Kommandoer: status

Verifisert mot `commands.rs` (`COMMANDS`), `registry.rs` og UI-nøkler.

| Kommando / funksjon | Status | Merknad |
|---|---|---|
| Lister (`{…}`), `Element`, `Sorter`, `Filtrer`, `Unik`, `Snu`, `Median` | Finnes | `Op::List` i `commands.rs`; `setika-geo/src/lists.rs`. Listelengde heter `Antall`; `Lengde` er segment og vektor |
| `Zip` | Finnes | `ListOp::Zip` i `commands.rs`. `Følge` (`Sequence`) finnes også |
| Sum, Produkt, Følge | Finnes | `commands.rs` |
| Geometrisk sted (`GeometriskSted`, `Locus`) | Finnes | `setika-geo/src/locus.rs`; verktøyet `locus` |
| Spor | Finnes | `setika-api/src/render/trace.rs`; `components/view/TraceControls.tsx`. Egenskap ved objektet, ikke en kommando |
| Konstruksjonsforklaring | Finnes | `setika-api/src/protocol.rs`; `components/view/ProtocolPanel.tsx` |
| Egendefinerte verktøy (makroer) | Finnes | `setika-api/src/custom_tools.rs`; `setika-geo/src/macros.rs`; `components/toolbar/CustomToolDialogs.tsx`; filformat `toolfile.rs` i `setika-doc` |
| Grafikk 2 | Finnes | Panel, ikke kommando |
| Dynamiske farger | Finnes | `Farge` med kanaler, `ColorRule` |
| Animasjonseksport | Finnes | GIF og PNG-bilder i zip: `setika-api/src/render/animate.rs`; `components/view/AnimationExportDialog.tsx` |
| Vektorregning 2D | Finnes | `Skalarprodukt`, `Projeksjon`, `Vektor`, `Vinkel` og `Kryssprodukt` (`MeasureOp::Cross`) finnes |
| Matriser | Finnes | `Matrise`, `Determinant`, `Invers`, `Rang`, `Trappeform` i `commands.rs`; `setika-geo/src/matrices.rs`. Begrensninger i LIMITATIONS |
| Komplekse tall i UI | Finnes | `i` er en konstant, `KLøs`, `Re`, `Im`, `Konjugert` og `Arg` finnes, og øyet på en rad som `z:=3+4i` viser punktet i 2D |
| Differensiallikninger | Finnes | `LøsODE` (analytisk), `NLøsODE`, `Retningsfelt` |
| Rekker / Taylor | Finnes | `Taylor` (`Taylorpolynom`), `Rekke` (alias for `Sum`), `GeometriskSum` |
| Trigonometriske likninger i grader | Delvis | Gradmodus finnes. Trig-likninger uten kjent metode avvises. Trig-ulikheter løses uten intervall når den ukjente bare står i trig-funksjoner med samme vinkelfart; ellers kreves intervall (LIMITATIONS) |
| Prosent / vekstfaktor | Finnes | `Prosent`, `Vekstfaktor`, `Helhet` i `commands.rs` |
| Regresjon fra algebralister | Finnes | `RegLin`, `RegPoly`, `RegEksp`, `RegPot`, `RegLog`, `RegLogistisk` (`Op::Regression`) |
| Polynomdivisjon (rest) | Finnes | `Polynomdivisjon(p,q)` gir kvotient og rest. `Delbrøk` finnes også |
| Vis / Skjul / Farge som kommandoer | Finnes | `Op::Action` i `commands.rs` |
| ZoomInn / ZoomUt / Vinduoppsett som kommandoer | Finnes | `Op::View` i `commands.rs`; utføres av `viewCommand` i `state/viewstate.ts` |
| Histogram / boksplott som kommando | Finnes | `Histogram` og `Boksplott` (`PathOp`), og i regnearkdialogen (`components/sheet/SheetStatsDialog.tsx`) |
| Integral mellom to kurver | Ikke verifisert | Bestemt `Integral` finnes. Areal mellom kurver er ikke sjekket |

`Normal` er både fordelingen og den vinkelrette linjen. Motoren avgjør etter argumentene (tall gir
fordelingen, geometri gir linjen), og hjelpen viser begge (`commands_help/tests.rs`, `DISPATCHED`).

## 3. Forventninger i norsk matematikk (læreplan)

| Trinn | Behov | Status |
|---|---|---|
| 1T | Likninger, ulikheter, faktorisering, lineære systemer | Finnes. Faktorisering av grad ≥ 3 uten rasjonale røtter er ufullstendig (LIMITATIONS) |
| 1T | Funksjoner og grafer, derivasjon | Finnes |
| 1P | Prosent og vekst | Finnes (`Prosent`, `Vekstfaktor`) |
| 1P | Sannsynlighet, kombinatorikk (`nCr`, `nPr`, `Fakultet`) | Finnes |
| R1 | Vektorer i planet, skalarprodukt | Finnes (`Skalarprodukt`, `Projeksjon`, `Kryssprodukt`) |
| R1 | Trigonometri i grader og likninger | Delvis |
| R2 | Derivasjon, integrasjon, grenser | Finnes |
| R2 | Differensiallikninger | Finnes (`LøsODE`, `NLøsODE`) |
| R2 | Rekker og Taylor-rekker | Finnes (`Taylor`, `Rekke`) |
| R2 | Matriser og komplekse tall | Finnes |
| R2 | Kurver (parameter) | Finnes (`Kurve`) |
| S1 | Statistikk, histogram, boksplott | Finnes (regneark og kommandoer) |
| S1 | Regresjon fra data | Finnes (regneark og `RegLin` m.fl.) |
| S2 | Normal, binomisk, konfidensintervall, hypotesetest | Finnes (e2e `probability.test.mjs`, t-test og intervall) |
| Del 2 på eksamen | Eksamensmodus, utskrift, eksport | Finnes; eksamensmodus på (D351) |

## 4. Gjenstående mangler

Den opprinnelige listen «Top 15 anbefalinger for neste bølge» er erstattet av denne. Resten av den
(liste- og regresjonskommandoer, prosent, matriser, Taylor, ODE, sted, spor, konstruksjonsforklaring,
dynamisk farge, manglende verktøy, makroer, animasjonseksport) er bygget. Punktene under var agentens forslag, ikke vedtatt av
brukeren. Per 2026-12-13 er 1–8 bygget og 9 forkastet; ingen tiltak fra listen gjenstår. Statusene er sjekket mot
`commands.rs` og koden 2026-12-13 [kode], ikke prøvd i appen.

| # | Tiltak | Status |
|---|---|---|
| 1 | `Zip` for lister | Bygget (`ListOp::Zip`) |
| 2 | `Kryssprodukt` | Bygget (`MeasureOp::Cross`) |
| 3 | `Re`, `Im`, `Konjugert`, `Arg` og kompleks visning | Bygget (CAS-kommandoer; punktet vises i 2D) |
| 4 | Polynomdivisjon med rest | Bygget (`Polynomdivisjon`) |
| 5 | Histogram og boksplott som kommandoer | Bygget (`PathOp::Histogram`, `PathOp::BoxPlot`) |
| 6 | `ZoomInn`, `ZoomUt`, `Vinduoppsett` som kommandoer | Bygget (V19, `Op::View`) |
| 7 | PDF-eksport av bilde | Bygget, som ett rasterbilde (`export_graphic_pdf`) |
| 8 | Trig-ulikheter uten intervall | Bygget når den ukjente bare står i sin, cos, tan eller cot med samme vinkelfart (`periodic_inequality` i `setika-cas/src/inequality/window.rs`); ellers kreves intervall |
| 9 | Dokking av paneler | Forkastet av brukeren (S4 «Flytte og lukke paneler», 2026-12-12) |

- Gjennomgangen av registeret er gjort med grep på navn. Kommandoer som bare finnes i motoren uten
  registerpost, kan være undervurdert der det er merket «Delvis» eller «Mangler».
- Forslag for «spesielle punkter» i CAS-radene og areal mellom kurver er ikke verifisert.
