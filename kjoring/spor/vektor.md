# Spor `vektor` (bølge 3)

Gren `t3/fix-vector-and-curve-cases`, worktree `~/.t3/worktrees/SkoleCAS/t3-51627452-88ed0166c501477f`. Startet fra main `01ed398d`.

## Oppdrag (fra PL)
E88 (alt under «Ikke rettet» og kanttilfellene), E21 (2) punkt på implisitt kurve med draing, E34 rest (hyperbel mot asymptote, fem punkter), E61 (6), E91 (topp i `sample.rs`, panorering i 3D), E96 (verktøylinja veksler form), E95 (`sheet.test.mjs` i web). Eier: `setika-geo/` utenom `sheet.rs` og `construction/`, `setika-space/`, `setika-doc/`, `setika-num/src/sample.rs`, `setika-api/src/cas/rows/curve_points.rs`, `panels/`, `props.rs`, `ui/src/` utenom `generated/`, egne e2e-filer, `docs/design/system/`, `en-flate.md` og `ARCHITECTURE.md` for området.

## Ferdig
- E34 rest: commit `d6f17e49` og `88512c20`. `graph/intersect.rs`:
  - `beyond_noise`: et møtepunkt fra kjeglesnittlikningen i flyttall står bare når likningen langs grafen like ved (±10⁻⁴·(1+|x|)) er større enn støyen (16 ulp·Σ|leddene|; 10⁻¹² mistet ekte punkter ved ±67 580 for `0.577350269x` mot hyperbelen gjennom `Midtpunkt`, der signalet er 7,7·10⁻¹⁴ av leddene) på begge sider. Falske punkter langs en asymptote (x ≈ ±7,7·10⁷) avvises; ekte punkter og berøringer står.
  - `conic_crossings`: eksakt likning (skrevet, eller fra brennpunkt/styrelinje/fem punkter med korte tall) først; ellers flyttall med kontrollen; finner den ingenting, prøves likningen bygd av koordinatene slik de er skrevet (`(sqrt(3), 0)`, `A = (sqrt(3), 0)`), der berøringspunkter ellers går tapt. Likningen med rot prøves bare da, fordi motoren bruker opptil 300 ms på generelle tilfeller med rot.
  - `five_point_equation`: kjeglesnitt gjennom fem punkter får eksakt likning (determinant med forenklede underdeterminanter).
  - Er det eksakte svaret sikkert og fullstendig, hoppes det numeriske søket over. CAS-raden `Skjæring(f, h)` (hyperbel, `f(x) := x/sqrt(3)`) svarer nå på 27–35 ms med `row.noCrossing` i `gap_runner` (var over 10 s på grenen, 4,4 s og to falske punkter på main).
  - Tester `graph_search::a_graph_along_an_asymptote_gives_no_false_points` (feilet før), `graph_search::a_conic_from_its_foci_keeps_the_touch_points` (nye tilfeller med rot og fem punkter; feilet før).

- E95: `ui/e2e/sheet.test.mjs`. Linjediagramtesten laster ikke siden på nytt i web (angrehistorikken går tapt der, avtalt i `docs/webapp.md`), bare åpner panelet igjen. E44-eksporten venter på fila (`t.until`): i web skrives nedlastingen (`download.saveAs`) etter at meldingen vises, så `existsSync` rett etter meldingen var et kappløp. `pnpm -C ui e2e:web e2e/sheet.test.mjs`: 35 ok, 0 feil, 2 hoppet over (logg `.git/testkjor/7033694fc2981ef2/45c42c3c35a3/logg.txt`).

- E96: `ui/src/components/toolbar/ToolColumn.tsx`. Valget målte alltid fra form 3 og ned, så det kan ikke veksle med gjeldende form, og et sveip 700–1300 px opp, ned og opp igjen og språkbytte fram og tilbake ga samme form. Årsaken til ulike former ved samme bredde: det ble bare målt på nytt når linja endret størrelse. Ble innholdet smalere uten at linja endret høyde (fonter som lastes, tekst i «Alle verktøy» eller en gruppe), ble linja stående i en fattigere form. Nå observeres hvert element, og det måles på nytt når en bredde avviker fra siste måling (signatur `sizes()`, så prøveformene under en måling ikke gir måling i ring), og ved `document.fonts` `loadingdone`. `data-form` på linja. Test `cas-tools.test.mjs` «verktøylinja velger samme form for samme bredde … (E96)» (feilet uten rettingen: 2 i stedet for 3). `pnpm -C ui e2e:files e2e/cas-tools.test.mjs`: 19/19. README for Verktoykolonne oppdatert.

- E91 panorering: commit `316acc08`. `ui/src/space/motion.ts` `pan` regner skalaen fra banen inne i `setOrbit` (`unitsPerPx(o, w, h)`), ikke fra forrige bilde. Test `ui/unit/space-zoom.test.ts` «pan bygger på zoomen før den er tegnet» (feilet før). Gjenstår: `e2e:app` i sluttserien.

- E91 `sample.rs`: ikke endret; begrunnelse til PL for stedfortrederen. Målt (800 px, 40 sentre per bredde, tapt = toppen mer enn 1 px for lav): `exp(-a(x-c)²)` taper 2/40 ved a=10⁵ (0,2 px bred), 22/40 ved 3·10⁵, 34/40 ved 10⁶; `1/(a(x-c)²+1)` 2, 6, 19 av 40. Ingen punktvis prøving kan se en gaussisk topp mellom to prøver (halene er 0 i flyttall). Prøvd og forkastet: (1) prøver på alle dybder fikser Lorentz-toppene til a=10⁶ men dobler evalueringene for tette kurver (`sin(20πx)` 9 601 → 19 201) og hjelper lite for gaussiske; (2) prøver dypere bare etter et funn: nesten ingen gevinst; (3) motorens ekstremalpunkter som faste prøver: `graph::extrema` huskes bare under én omregning (`answer::shared`), numeriske svar og trege feil huskes ikke, så hvert bilde kunne bruke 300 ms til over 1 s per graf.

## Avtaler med PL
- V4 (E21 (2)): `construction/drag.rs` og `construction/state.rs` er mine fra 07:4x. Resten av `construction/` er `ytelse`s.
- V2: smal endring i `cas/rows/run.rs` (`own_call`-linja) pluss test; ikke noe annet i fila.
- V1, V3 (`cas/rows/source.rs`): les og finn årsaken nå, endre først når `ytelse` er flettet (PL sier fra); flett inn main før endringen. V3-årsak i en annen fil meldes PL.
- `scan_points`-funnet er E99 og eies av `cas4` (PL, etter at `cas3` ble flettet, main `5c134df8`). `ui/src/components/cas/CalculatorPanel.tsx` er tatt ut av min `ui/src`.

## Pågår

## Funn utenfor egne filer
- [kode] `setika-num/src/search/roots.rs` `scan_points` (eies av `cas3`): en funksjon som er nesten konstant med |y| < 1 (her ≈ −1 pluss støy) gir mange nærsøk (`close_pair`, `golden_min_abs`) fordi grensen `y.abs() < 1.0` er absolutt. Ett søk i [−10, 10] tar 1,1 s i debug (12 ms for en vanlig linje). CAS-raden `Skjæring(f, h)` med `f(x) := x/sqrt(3)` og hyperbelen bruker over 10 s i `gap_runner` (debug); på main 4,4 s (der fant den to falske punkter, og færre søk ble gjort).

- [kode] (fantes på main) Ellipse med brennpunkt `M = Midtpunkt(A, (sqrt(2), 0))` mot berøringslinja `f(x) = sqrt(2)` gir ingen punkter uten utsnitt (med utsnitt (0, √2)). `Midtpunkt` utvides ikke til skrevne koordinater, så det finnes ingen eksakt reserve, og dobbeltroten i flyttall blir kompleks.
- [kode] (fantes på main) Nær asymptoten er plassen dårlig betinget i flyttall: `0.577350269x` mot hyperbelen gir x = 67 579,73 (eksakt 67 579,76).

## Forkastet
- E96: observere alle elementene uten signatur: prøveformene lager nye elementer, og den første observasjonen av dem utløste ny måling, så linja målte i ring (knappene ble hele tiden byttet ut).
- Eksakt likning med rot alltid først: motoren gir opp (300 ms) på generelle tilfeller (fem punkter med rot mot `x^2 - 1`), og da manglet alle punkter uten utsnitt. Nå prøves den bare når flyttallene ikke fant noe.

## Neste
E91 `sample.rs` (smal topp), så E88 (V2 nå, V1/V3 etter at `ytelse` er flettet), E21 (2), E61 (6).
