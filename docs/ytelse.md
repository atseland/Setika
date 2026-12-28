# Ytelse

Hvordan ytelsen måles, hvilke mål som gjelder, tallene fra siste måling per område, og fellene og
mekanismene som holder tiden nede. Ytelse måles i det eleven ser (`e2e:ytelse` eller den ekte appen),
ikke bare i motoren (AGENTS.md). Åpne punkter: [#5](https://github.com/atseland/Setika/issues/5)
(draing i den store fila) og [#23](https://github.com/atseland/Setika/issues/23) (bildebudsjett ved
tung tegning og gliderslipp).

## Mål

- **Ett steg under draing eller med en glider** (endring + omregning + tegneliste for et utsnitt på
  1200×800) skal holde seg innenfor **16 ms** i motoren.
- **En hel runde under draing i den store fila** (5 000 objekter, 10 000 celler: endring +
  `ui_snapshot` + tegneliste) på 16–33 ms (stedfortrederens mål). Det holder: 25–26 ms
  (`bench_dokument --draing`, 2026-12-23).
- **Ny CAS-rad: under 100 ms** for hver radtype i benken (orkestratorens forslag). **Omskriving midt i:
  under 200 ms** (forslag fra sporet). Grensen er satt fordi et svar innen et par tideler av et sekund
  etter Enter oppleves som med en gang i en matteapp, mens sekunder får eleven til å tro at appen henger.
- **Draing i den store fila i grensesnittet:** under 50 ms er ikke nådd (64–76 ms med last 3–10, se under og #5).

## Slik måler du

### Motoren

```sh
cargo run --release -p setika-api --example bench_interaktiv            # alle scenariene
cargo run --release -p setika-api --example bench_interaktiv a c        # utvalgte (a–g)
cargo run --release -p setika-api --example bench_dokument              # oppstart, stor fil, minne
cargo run --release -p setika-api --example bench_kjede                 # doblingskjeden a_0 … a_40
```

`bench_interaktiv` går gjennom `rpc::call`, samme kommandotolk som appen, og regner med serialisering
til JSON og oppdatering av vindustittelen. Hver bevegelse har 120 steg med nye verdier, og kjøres så
en gang til over de samme verdiene. Det rapporteres median, p95 og maks:

- **motorsteg**: endringen og tegnelisten (scenen i 3D, utsnittet i regnearket);
- **hele UI-runden**: i tillegg `objects`, `cas_rows` og `document_state`;
- **slipp**: `end_gesture` med ny henting, der utsatte utregninger gjøres.

| Scenario | Innhold |
|---|---|
| a | glider `a`: `f(x)=a x^3-3x`, `Deriver`, `Integral(f,0,a)`, `Løs(f(x)=a)`, `Nullpunkt`, tangent |
| b | draing av fritt punkt i en konstruksjon med 196 objekter |
| c | 10 000 celler som bygger på en glider |
| d | 3D-flate med glider, grov kvalitet |
| e | tillegg: tunge symbolske kommandoer (`NLøs`, `Integral(sin(x^2),0,a)`, femtegradslikning, fjerdederivert, `Ekstremalpunkt` …) |
| f | tillegg: glider ved siden av 4 implisitte kurver og 12 grafer som ikke avhenger av den |
| g | geometriske steder: draing, glider, 196-objekters konstruksjon og et sted gjennom et numerisk grafsøk |

`bench_dokument` uten argumenter åpner den store fila (5000 objekter og 10 000 celler) og måler
oppstart, åpning, første skjerm, minne, lagring og én ny CAS-rad. Valgene:

```sh
cargo run --release -p setika-api --example bench_dokument -- --cas [--gjenta n] [--steg <tekst>]
cargo run --release -p setika-api --example bench_dokument -- --draing [runder]
cargo run --release -p setika-api --example bench_dokument -- --skala [punkter|blandet] 50 100 200
cargo run --release -p setika-api --example bench_dokument -- --kjede [antall ...]
cargo run --release -p setika-api --example bench_dokument -- --bytes <fil.setika|stor> [dybde]
cargo run --release -p setika-api --example bench_dokument -- --skriv <mappe>
cargo run --release -p setika-api --example bench_dokument -- --svar <mappe>
```

- `--cas` måler i tillegg radtypene i tabellen under (ny funksjonsrad, rad som leser radene over,
  navn uten verdi, omskriving midt i). `--gjenta n` legger inn n nye rader med nytt navn før den målte,
  så en stikkprøve med `sample` rekker å se steget; `--steg <tekst>` kjører bare stegene med teksten i
  navnet.
- `--draing` drar `P_0`, `P_500`, `P_999`, et `PunktPå`-punkt og glideren `a` i den store fila, med
  merkene fra forrige `ui_snapshot` slik grensesnittet sender dem, og skriver ut endring, tegneliste,
  `ui_snapshot` og hele runden.
- `--skala` måler åpning, `cas_rows`, `ui_snapshot`, `objects` og `draw_list` for filer med så mange
  objektgrupper som oppgitt (fem objekter per gruppe, så `50` gir 250 objekter; utskriften viser
  antall objekter).
- `--kjede` åpner kjeder av tall (`a_k = a_{k-1} + 1`), kjeder av punkter
  (`A_k = (x(A_{k-1}) + 1, y(A_{k-1}))`) og like mange uavhengige tall (standard 1500, 3000 og 6000).
- `--bytes` åpner fila (`stor` er fila med 5000 objekter) og deler `ui_snapshot` og `draw_list`
  opp etter felt (kB, andel og antall per sti, til den oppgitte dybden), teller kurvepunktene, og
  viser hva som er nytt i øyeblikksbildet etter at punktet `P_0` er flyttet.
- `--skriv` lager testfilene til målingen av grensesnittet: `middels.setika` (100 objekter og 10 000
  celler), `ark.setika` (glider `a` og 10 000 celler, der B1:B1000 bygger på `a`) og `stor.setika`.
- `--svar` skriver svarene fra motoren på den store fila og kjedene til en mappe, så to utgaver av
  motoren kan sammenlignes svar for svar.

«Hele UI-runden» i `bench_dokument` og `bench_interaktiv` henter `objects` og `cas_rows` hver for seg;
grensesnittet henter `ui_snapshot`.

### Grensesnittet

```sh
pnpm -C ui e2e:ytelse                                         # bare ny utgave (ui/dist)
pnpm -C ui e2e:ytelse --gammel <dist> --runder 5 --steg 12    # gammel og ny annenhver gang
pnpm -C ui e2e:ytelse --scenario drag --scenario celle --profil --ut <mappe>
pnpm -C ui e2e:ytelse --scenario dokument --profil --spor --ut <mappe>    # også et spor med layout
```

Scenariene (`SCENARIOS` i `ui/e2e/ytelse-ui.mjs`): `oppstart`, `apne`, `drag`, `stor`, `glider`,
`celle`, `rulle`, `cas`, `oppgave` og `dokument`. Skriptet går gjennom køen, bygger testserveren
(`e2e_server`) og `bench_dokument` med `--release`, lager testfilene og kjører scenariene i den hodeløse
nettleseren. CAS-fila med 300 rader lages gjennom motoren første gang. Lagene for hvert steg:

- **motor**: tiden i motoren (`Server-Timing` fra testserveren), summert over kallene i steget;
- **transport og tolking**: HTTP, lesing og `JSON.parse` av svarene, med antall bytes;
- **hovedtråd**: resten av tiden utenfor kallene (fra inndata til første kall, mellom kallene og fra
  siste svar til tegnet bilde). Det er ikke CPU-tid, og ventetid på tidtakere telles med. Den måles med
  et bilde-ur, så oppløsningen er ett bilde (ca. 16,7 ms);
- **cpu**: skript, stil og layout i siden (`Performance.getMetrics` fra CDP).

«Synlig» er tiden fram til bildet er tegnet etter siste kall som påvirker skjermen; «ferdig» tar med
de utsatte kallene for skjermleseren (`a11y_*`, ca. 600 ms senere). Lagringen av utsnittet
(`set_view_state`, 200 ms etter siste endring, `ui/src/state/prefs.ts`) telles ikke i «synlig». Første
steg i hver bevegelse er oppvarming og telles ikke. `--profil` lagrer CPU-profiler (`.cpuprofile`;
bruk et bygg med kildekart), også av oppstarten (den tredje). `--spor` tar i tillegg et spor med stil-
og layoutomgangene og hvem som tvang dem fram. Sammendraget har en andre tabell med alle kallene i
steget; `maalinger.json` har utsnittet for hver `draw_list`, antall uttrykk i hvert `a11y_speech` og
tidslinjen per kall (`timeline`: sendt, svarhoder, lest og tolket, i ms fra inndataen).

Begge utgavene av grensesnittet kjører mot samme testserver, bygget fra arbeidskopien, så målingen
sammenligner bare grensesnittet; motoren sammenlignes med benkene. En gammel utgave bygges uten ny
worktree:

```sh
git archive <commit> ui | tar -x -C <mappe>
(cd <mappe>/ui && pnpm install && pnpm exec vite build --outDir <dist>)
```

Én runde (alle scenariene, gammel og ny) tar ca. 4 min; fem runder ca. 19 min, pluss ca. 2,5 min
første gang for å lage CAS-filen med 300 rader.

`ui/e2e/ytelse.test.mjs` låser hvilke kall et drasteg gir (`move_point`, `ui_snapshot`, `draw_list`),
og at åpne og bytte oppgave gir én `ui_snapshot`, én `draw_list` og høyst ett `a11y_speech`.

### Feller i målingene

- **Veggklokke.** Sammenlign bare tall tatt på samme maskin, med gammel og ny utgave annenhver gang,
  og skriv ned lastsnittet. Andre agenter som bygger samtidig, flytter tallene mer enn mange rettinger.
- **Chromium er ikke WKWebView eller WebView2**, og transporten er HTTP, ikke kanalen i Tauri. Tallene
  sammenligner utgaver; de er ikke tiden i appen.
- **Testserveren tar ett kall om gangen.** Grensesnittet sender neste kall over HTTP først når det
  forrige er besvart (`posts = serial()` i `ui/src/backend/transport.ts`). Et kall som kommer etter
  øyeblikksbildet, venter derfor i hovedtråden i målingen; appen sender kallene uten å vente.
- **Kolonnen «transport» summerer kall som overlapper**, så ventetid i motorkøen telles dobbelt. Den er
  ikke tiden det tar å sende bytene. «Transport» for slipp (15–18 ms) er ventetid til neste bilde:
  Chromium holder svaret og en tidtaker satt ved `pointerup` til bildet etter.
- **Chromium holder `pointermove` tilbake til starten av neste bilde.** Målingen gir inndataen rett
  etter et bilde, så alt som trenger et svar fra motoren, kan tidligst vises i neste bilde. Median under
  16 ms kan ikke sikres i denne målingen uansett arbeid: medianen leser 15,8–17,1 ms etter fasen mot
  bildet. Mål heller hvor mange steg som lander i første mulige bilde.
- **Debug-bygg sammenligner hver hurtigvei med full utregning** (`same_as_full`, `same_as_built` og
  definisjonene). e2e (`e2e:files`, `smoke`) og `e2e:app` bygger motoren uten `--release`, så sjekken
  er på der og tidene er høyere; webappen og release-bygget har den ikke. Mål i release.
- **CPU-tid fra CDP** (`ScriptDuration`) og CPU-profilene kan vise ulike tall for samme kjøring;
  profilene er sikrere. CPU-tallene fra `Performance.getMetrics` følger ikke med over `reload` og står
  ikke for oppstart.

## Tallene nå

Siste måling per område. Ingen av tallene er målt på nytt etter at de ble skrevet her; datoen sier når.

### Grensesnittet (`e2e:ytelse`, Chromium mot testserveren)

| Måling | Synlig median / p95 (ms) | Målt |
|---|---|---|
| dra punkt (100 objekter): steg | 17,7 / 19,1 | 2026-12-21, last 2,3–4,1 |
| glidertrekk: steg | 16,2 / 18,0 | 2026-12-21 |
| stor fil (5000 objekter): flytte punkt | 64,1–76,3 / 74,4–93,7 (tre kjøringer) | 2026-12-25, last 3–10 |
| CAS 300 rader: ny rad | 60,8 / 63,4 (140 kB) | 2026-12-11 |
| bytte dokument: middels til CAS-fil | 168 / 175 (267 kB) | 2026-12-11 |
| bytte dokument: CAS-fil til middels | 114 / 116 | 2026-12-11 |
| åpne middels fil | 130 / 132 | 2026-12-11 |
| skrive én celle | 33,5 / 35,0 | 2026-12-11 |
| rulle i regnearket | 15,8 / 77,6 | 2026-12-11 |
| oppstart til første skjerm | 55,1–59,7 (median, flere kjøringer) | 2026-12-11 |

Trykk og slipp hopper mellom ett og to bilder (ca. 17 eller 33 ms); forskjeller under ett bilde er
bildetakt, ikke arbeid. `a11y_speech` for 9 500 uttrykk i den
store fila: «ferdig» etter slipp 650 ms (2026-12-17).

**Draing i den store fila, 64–76 ms per steg (2026-12-25, last 3–10; 63 ms med last 2 2026-12-23):**

- Motoren 30–35 ms i testserveren (34,8–35,5 før hash-mengdene og flyttingen av figurdefinisjonene,
  #5); `ui_snapshot` er 16–21 ms i `bench_dokument --draing`. Det meste
  av `ui_snapshot` er radgjennomgangen i `crates/setika-api/src/cas/rows/` (`compute::pass`), og over
  en tredel av den er `Locals::pass`, der `NameSet` i `setika-expr` legger inn og tar ut navn
  [målt med `sample`]. JSON-kodingen og sammenligningen i `snapshot.rs` er liten.
- Tre rundturer over HTTP i serie i testserveren.
- Hovedtråden: skript ca. 8 ms, layout over hele dokumentet (ca. 424 000 layout-objekter med CAS-
  radene, 2,5–7,7 ms per bilde selv når få er endret), maling ca. 5,5 ms, canvas ca. 6 ms, og et bilde
  mellom øyeblikksbildet og tegnelista.

**Tauri-kanalen** [målt i den ekte appen, debug, 2026-12-21]: `draw_list` i den store fila (644 kB) tar
33 ms fra kall til svar i siden. Motoren alene bruker like mye eller mer på samme kall i debug: 30,2 ms
i `bench_dokument --draing` og 36,9 ms i testserveren. Kanalen og tolkingen kan derfor ikke skilles fra
støyen og koster høyst noen få ms per steg; `JSON.parse` av teksten tar 1 ms i WKWebView.

### Motoren: den store fila (release, Mac mini)

`bench_dokument --cas`, 5 000 objekter og 10 000 celler, median av tre kjøringer, 2026-12-17 (last 6–8).
Målt med en annen husking av oppsettet for radgjennomgangen enn i dag, og ikke målt på nytt.

| Steg | ms |
|---|---|
| Ny CAS-rad (`z = 5`, en feilrad i 2D) | 87 |
| Ny funksjonsrad (`p(x) = x^2`) | 66 |
| Ny rad som leser radene over (`x(M_3) + n_3`) | 63 |
| Ny rad med et navn uten verdi (`q(x) := a x^2`) | 75 |
| Skrive om et tall midt i (`n_500 := 7`) | 136 |
| Skrive om et punkt midt i (`P_500 := (1, 2)`) | 156 |
| Ny rad som leser et tall uten objekt (`h(x) := k x^2`), første / neste | 101 / 67 |
| Ny rad som leser en sum (`w + 1`) | 66 |
| Slette en rad midt i (`P_250`) og hente radene | 159 |
| Angre slettingen | 108 |
| Flytte en rad til rommet og hente radene | 52 |

«Neste» er `--gjenta 4`: en ny rad med nytt navn rett etter en annen ny rad. Den første raden etter
en åpning eller en endring midt i går gjennom radene over én gang for å finne uttrykkene til objektene
(ca. 30 ms); den første raden som leser radene over etter en endring midt i, tar derfor 100–116 ms
(last 7–8).

Draing i den store fila (`bench_dokument --draing 60`, `ui_snapshot` median i ms, 2026-12-25, last
9–12, beste av tre vekslende par før / etter): `P_0` 22,4 / 16,1, `P_500` 22,9 / 17,3, `P_999` 23,6 /
17,6, glideren `a` (1000 celler bygger på den) 21,4 / 16,6, `PunktPå K` 28,8 / 24,5. Med last ca. 3
(2026-12-23) var tallene før ca. 18–19. Gevinsten kommer fra to ting: navnene radene ser (`NameSet` i
`setika-expr` og `Locals`), slås opp i hash-mengder i stedet for BTree-mengder med
strengsammenligning, og definisjonene i figuren flyttes fra forrige gjennomgang i stedet for å
kopieres og sammenlignes én for én (`Reuse::figure_definitions`). `Locals::pass` gikk fra ca. 22 % til
ca. 14 % av `ui_snapshot` [målt med `sample`]. Det som står igjen i `compute::pass`, er mest
kopieringen av definisjonene til `sequential` (ca. 15 %) og `Locals::pass`. Sjekken fra #99 som
prøver figurrader uten objekt (`refused_arguments`), kjører ikke per steg når et punkt dras
(6 kall i hele `--draing 60`), så den kan ikke forklare tiden for å dra et punkt.
Gjenbruket av starten sparer ca. 7 ms per steg.

Andre tall for den store fila: åpne 94 ms og første skjerm 374 ms (2026-12-16). Minne etter åpning
42 MiB (topp 67 MiB, 2026-12-11). Angreloggen etter 200 steg med vekselvis punktflytting og
celleendring 58,1 MiB, og etter 100 glidertrekk som endrer 9 000 celler hver 103,6 MiB (2026-12-12,
én måling av hver). Angre 200 steg 50 / 54 ms (2026-12-11).

### Motoren: lange kjeder (`bench_dokument --kjede`, release)

Ny CAS-rad, ms (2026-12-16):

| | 2000 objekter | 6000 objekter |
|---|---|---|
| Tallkjede | 13 | 43 |
| Punktkjede | 18 | 59 |
| Uavhengige | 12 | 40 |

Med 6000 objekter (2026-12-16): åpne 78 / 81 / 70 ms og første `ui_snapshot` 221 / 237 / 162 ms for
tallkjede / punktkjede / uavhengige. Tidene dobles omtrent når antallet dobles: tallkjeden har første
`ui_snapshot` på 53, 109 og 221 ms for 1500, 3000 og 6000 objekter.

### Motoren: interaktive scenarier (`bench_interaktiv`, release)

- Motorsteg, median (2026-12-11): a 1,08–1,09, b 0,24, c 2,41, d 0,87, g 0,10–0,30 ms.
- f, motorsteg: 2,7 ms i median (2026-12-29). Plasseringen av kurvenavnene tok 24 ms før kurvene ble delt i
  biter med omriss (`Obstacle` i `render/draw.rs`).
- f, første tegning: 38, 35 og 31 ms i tre kjøringer (2026-12-13).
- g, siste slipp (sted gjennom et numerisk ekstremalpunktsøk), med parallelle midtpunkter: 165, 161
  og 161 ms (2026-12-13). Over bildebudsjettet (#23).
- e (2026-12-12): p95 for UI-runden 10,68 ms og slipp 31,91 ms.
- `bench_kjede` (a_0 … a_40, 500×500 px, 2026-12-08): `draw_list` 0,12 s, `objects()` 0,7 ms,
  innskriving av de 41 objektene 5 ms.

### Regnearket

Formler med områder i hver av 9999 rader (`CARGO_PROFILE_DEV_OPT_LEVEL=2`, 2026-12-04):

| Formel i hver rad | ms |
|---|---|
| `Median(A$1:An)` | 26 |
| `Q1(A$1:An)` | 38 |
| `Stdav(A$1:An)` / `Varians(A$1:An)` | 21 / 19 |
| `AntallHvis(A$1:An; ">0")` / `x > 0` | 14 / 14 |
| `AntallHvis(A$1:An; x > An)` | 15 |
| `Sum` over de neste 5000 radene | 20 |
| `Sum(A$1:An)` | 15 |

## Slik holdes tiden nede

### Motoren

- **Omregning**: bare objektene som bygger på det endrede, sorteres og regnes ut.
- **Delt tilstand**: objektene ligger bak `Arc`, og et objekt kopieres først når det endres.
  Regnearket deler celleinnhold og avhengighetsgraf mellom kopier.
- **Angreloggen**: et steg deler uendrede objekter og CAS-rader med nabostegene, og regnearket lagres
  som en lapp (`SheetPatch`) med endrede celler; for celler der bare verdien er ny, bare verdien.
- **Lasting**: ingen angrelogg eller tilbakerulling per objekt, og navnekonteksten kopieres ikke for
  hver tolkning og hver formel (`ParseContext::over`). Parseren holder navnene i delte bunker
  (`crates/setika-expr/src/lexer/name_set.rs`), så en tolkning ikke kopierer alle navnene.
- **Symbolske svar** huskes med nøkkel av definisjonen og alt motoren kan slå opp
  (`setika-geo/src/memo.rs`). Hukommelsen er tråd-lokal og deles av dokumentene. En feil under en
  kortere tidsgrense huskes bare for samme grense, og ingenting fra en avbrutt jobb huskes: begge
  kan gi «for stor» der motoren ellers hadde svart. Hullene i grafene (`graph/curves.rs`) har
  tidsgrensen i nøkkelen og husker heller ikke noe fra en avbrutt jobb.
- **Utsettelse**: under en interaktiv bevegelse får symbolske utregninger 4 ms per steg. Det som
  ikke får plass, beholder forrige svar, merkes `pending` (dempet i CAS-raden) og regnes ut når
  grensesnittet sender `end_gesture`. En animasjon slippes ikke av seg selv, så den sender
  `refresh_pending` en gang i sekundet. Reglene er på i `Host` (appen og testserveren) og av i
  `Session::new`.
- **Grafsøk**: punktene `Nullpunkt`/`Ekstremalpunkt`/skjæring på samme graf deler ett numerisk søk
  per omregning.
- **Geometriske steder**: under en bevegelse samples stedet grovt med et tak på 6 ms; rekker ikke
  første runde det, står forrige kurve til slippet. Den fine samplingen begrenses av antall punkter; taket på 20 s er en nødbrems med god margin, så en treg maskin under last ikke mister kurven (#1). Tiden måles med `setika_cas::clock`, som under nextest er trådens CPU-tid. Ved ferdig
  tegning av et sted fra en glider via en funksjon til et ekstremalpunkt eller nullpunkt kan første
  runde regne midtpunktene på en egen tråd; avbrytbare jobber beholder én tråd
  (`parallel_midpoints_match_serial_search` sammenligner alle punktene).
- **Tegnecache**: punktene i grafer, kurver og ulikheter regnes bare ut på nytt når utsnittet eller
  noe de leser er endret (`setika-api/src/perf.rs`).
- **Kø i skallet**: ligger motoren etter, hoppes en eldre `set_slider`, `drag_slider`, `move_point`, `drag_object`,
  `space_move_point` eller `move_slider` over når en nyere for samme objekt og bevegelse venter; den
  får samme svar. Andre endringer krysses aldri (`src-tauri/src/coalesce.rs`). Grensesnittet sender
  høyst ett slikt kall av gangen per kontroll, så dette er en sikring. På samme måte hoppes
  en eldre `draw_list` over når en nyere for samme visning venter og bare lesinger står imellom
  (`SUPERSEDABLE_READS`), så panorering ikke legger tunge tegninger i kø.
- **Kallhukommelse** (brukerens valg 2026-12-08): `GeoEnv` husker verdien av hvert funksjonskall
  inne i et annet kall (nøkkel: funksjon og argumentene som bitmønstre) så lenge miljøet lever, så
  `a_n(x) = a_{n-1}(x) + a_{n-1}(x)` koster n kall og ikke 2^n. Verdier regnet ut mens taket ble
  nådd, huskes ikke, og hvert husket kall har med hvor dypt det gikk, så dybdetaket slår til likt
  med og uten hukommelse. Treff teller ikke mot kalltaket. Delte forskrifter med grenser
  (`p(x) := 7, x > 0; …`) huskes ikke, fordi grensene ikke typesjekkes som kroppen og kan måle et
  objekt med tidsgrense.
- **Kalltaket**: når en utregning når taket for dybde eller antall funksjonskall
  (`setika-geo/src/expression/`), merker `GeoEnv` det. Grafsamplingen stopper da og tegner ikke
  objektet. Sjekken av funksjoner av én variabel (`flow::no_graph`) stopper ved første punkt som
  når taket, i stedet for å prøve alle, og raden får `too_heavy` («For tung å regne ut,
  dobbeltsjekk oppgaven.») i stedet for `no_values`.
- **Kvadratrøtter**: `extract_root` deler ut kvadratfaktorer med prøvedivisjon i `u64` når tallet får
  plass, og primtall fra en delt tabell. Store heltall ved hvert forsøk ga sekunder ved slipp i
  scenario g.
- **Regnearkområder** (`setika-sheet/src/aggregate.rs`): formler med områder deler det de leser gjennom
  en omregning. Radene deles i strekk, summer og kvadratsummer holdes nøyaktige til de rundes av, og
  median, kvartiler og `AntallHvis` slås opp i sorterte strekk. `AntallHvis` med et sammensatt vilkår
  (`x > 2 && x < 5`, `sqrt(x) > 1`) prøver hvert tall i hver formel, siden vilkåret kan være hva som
  helst. `Sheet::set_parse_context` tolker bare formler som kan lese navn.

### CAS-radene: gjenbruk i stedet for full utregning

Reglene for når en rad regnes ut på nytt og når den spilles av. Velg heller å regne en rad for mye
enn å spille av en som er feil (orkestratorens valg etter Codex-review).

- `Memo` (`cas/rows/memo.rs`) husker forrige gjennomgang (`Last`): radene, en kopi av objektene, og per
  rad hva den leste (`Trace`: navnene i teksten og uttrykket, definisjonene den slo opp, `$n`, punktene
  den la til og det den ga videre). Etter en endring finner `Reuse` (`cas/rows/reuse.rs`) objektene som
  er endret (sammenlignet med kopien) og alt som bygger på dem.
- Navnene en rad leser, er alle navnene motoren slo opp for den, med eller uten definisjon og også i
  utregninger som ikke blir svaret (`cas::engine::Seen`), og de frie navnene etter at `$n` er satt inn.
  `with_functions` (vinkelsvar med funksjoner satt inn) slår også opp utenom `evaluate_tracked`; de
  oppslagene logges også.
- En rad regnes ut på nytt når den har feil, leser et endret navn, en celle i regnearket, eller en
  `$n`-rad som er regnet ut på nytt, eller når raden selv er endret. De andre spilles av. Gir en ny
  utregning radene under noe annet å lese, regnes alt ut. At svaret går mellom eksakt og avrundet,
  teller ikke som det: formen leses bare gjennom navnet eller `$n`, og de radene følger med. Tilbud
  (som «Flytt til 3D») står bare på feilrader, som alltid regnes.
- **Objekter som leser celler** (`f(x) = A1 x`) regnes alltid som endret, med alt som bygger på dem:
  cellene er ingen foreldre, og verdien kan være den samme selv om svaret er et annet.
- **Alt regnes ut når formen er endret** (`Reuse::new` i `cas/rows/reuse.rs`): et objekt har fått
  nytt navn eller slag, valgene svarene regnes etter er endret (dokumentets valg, vinkelenhet,
  avrunding, svarform, språk; `Stamp` i `cas/rows/memo.rs`), eller en rad har fått andre valg (vist i
  grafikken, modus, tolkning). Et nytt søkeutsnitt gir ikke full utregning (se under), og en omskrevet
  rad regner ut seg selv og dem som leser den.
- **Rader og objekter som legges til nederst** regnes ut alene; radene over spilles av. Det den
  nederste raden og en ny rad ser av radene over, huskes (`Above` i `cas/rows/above.rs`) og føres
  videre et steg når én rad er lagt til (`Above::carry`), også forbi rader uten objekt. Å føre
  gjennomgangen videre forbi en endret rad krever tilstanden ved hver rad, ikke bare de to siste.
- **Sletting, innsetting og angre** stiller opp radene parvis og kjenner objektene igjen på id; bare
  radene som leser den slettede eller flyttede raden, regnes ut (`Last::realigned`).
- **Flytting til rommet** bruker tilbudet fra de huskede radene; gjenbruken er sjekket av
  differensialtesten, `same_as_full` og `cas_rows_unchanged`.
- **`sync`** hopper over rader der objektet alt er det raden sier (`Construction::defined_as`); ellers
  redefinerte hver rad under en omskriving objektet sitt, og hver redefinering går gjennom hele
  konstruksjonen.
- **Prøvene** for «Lag glidere» og manglende navn, og prøvekjøringen av en konstruksjonsrad uten
  objekt, går med `Construction::try_out`, uten å holde regnearket i takt.
- **Et navn på flere tegn som kommer, går eller endres**, gjør radene der det står inni et ord skitne:
  `axy` er `a*x*y` uten `ax` og `ax*y` med. Ordet foran en parentes prøves bare med lengdene navnene har
  (`above::Variables`).
- **Navngivingen** (`cas/names.rs`): gjennomgangen gir det raden så (`Pass::seen_by`), og navnene per
  rad huskes; ellers vokser prisen med plassen i fila (ca. 18 µs per rad over). `Names` husker hvilke
  rader som følger grafikken og følgeobjektene per rad, og regner bare kildene for rader som er regnet
  ut på nytt; hva som vises (synlig, definert verdi), regnes ved hvert kall.
- **Oppsettet for radgjennomgangen** (`Groups` i `cas/rows/groups.rs`: hjørner per foreldre, like kall
  per kommando, sider per mangekant; `Locals`; eierskap) bygges av `Start::new`. Starten fra forrige
  gjennomgang brukes om igjen (`same_start` i `cas/rows/memo.rs`) bare når radene står som sist, objektene
  er de samme, og hvert endret objekt har samme navn, slag og foreldre og enten samme definisjon eller er
  et fritt punkt eller et tall før og etter. Teksten kan bare være ny i en rad som viser et slikt
  objekt. Det dekker draing av et fritt punkt og en glider; alt annet (også et punkt på en kurve, der
  kallet får nye argumenter) bygger starten på nytt. Debug-bygg sammenligner den gjenbrukte starten
  med en ny (`same_as_new`). Formen på kall og tekst sammenlignes ikke. Tolkekonteksten bygges én gang per
  gjennomgang, og radenes lokale navn legges i et lag over den (`ParseContext::over`,
  `Locals::context`, `Construction::parse_over`).
- **Svar per endring**: svarene på CAS-radene huskes per endring (svar, øyeblikksbilde og
  sikkerhetskopi deler dem), og den symbolske motoren husker svar til en definisjon den slo opp,
  endrer seg. `$n` slås opp, ikke kopiert fra alle radene over. Med 100 objekter og 300 rader tar
  sikkerhetskopien 0,2 ms.

**Like svar.** `session/tests/cas_differential.rs` kjører tilfeldige dokumenter (frie navn, `:=`,
`$n`, `#n`, feil, glider, punkter fra CAS-radene, lister, følger, celler, funksjoner som leser celler,
deloppgaver og numerisk modus, halvparten lagret og lastet inn igjen) og tilfeldige steg (flytte punkt,
glider, celle, skrive, legge til, slette og omskrive rad, vise, angre og gjøre om, flytte til rommet),
og sammenligner hver gjennomgang med en full utregning med egen motor. Flere frø med `CAS_DIFF_SEEDS`;
`cargo nextest run --release -p setika-api cas_differential` kjører den i release. Frø som har funnet
feil, står fast (`seeds_that_found_errors_still_match`). Debug-bygg sammenligner i tillegg hver
gjenbrukte gjennomgang (`memo::same_as_full`, panikk ved avvik). `tests/it/cas_rows_unchanged.rs`
låser radene etter en rekke steg mot `tests/data/cas_rows_golden.json`. Tellere i
`session/tests/cas_incremental.rs` vokter at radene over gjennomgås én gang (`ABOVE_WALKS`), at `$n`
slår opp bare raden den nevner, og at regnearket ikke holdes i takt ved prøver
(`setika_geo::sheet_settled`, bare i debug). Telleren for `$n` ser bare oppslagene; en kopi som bygges
utenom oppslaget, fanger den ikke.

### Øyeblikksbildet og tegnelisten

- **`ui_snapshot` sender endringer**: `objects` og `casRows` som endringer mot det grensesnittet har,
  og `subtasks` bare når de er endret; se «Én henting per endring» i [ARCHITECTURE.md](ARCHITECTURE.md)
  og modulteksten i `crates/setika-api/src/snapshot.rs`. Motoren husker hva den sendte sist
  (`Host::sent`, ca. 3,5 MB JSON i den store fila, anslått). Differensialtesten
  `snapshot::differential::merged_changes_match_the_full_lists` (flere frø med `SNAPSHOT_DIFF_SEEDS`)
  fletter som grensesnittet og sjekker at lista er lik den hele etter hver henting; flettingen i
  TypeScript prøves i `ui/e2e/list-changes.test.mjs`.
- **`ObjectDto` huskes per objekt** (`session/object_dtos.rs`). Et objekt bygges på nytt når det selv
  eller noe det bygger på er endret, og når det leser noe som ikke står blant foreldrene: celler, en
  fargeregel, et symbolsk svar som ikke er ferdig, eller søkeutsnittet når det er et annet enn sist.
  Rader og spor deles som `Arc`, og `ui_snapshot` gjenbruker JSON-en til en rad eller et objekt med samme
  `Arc` som sist. Figurdefinisjonene bygges fra forrige gjennomgang for objektene som ikke er endret.
  `session::tests::draing` viser at en draing midt i bare bygger punktet og raden på nytt.
- **Søkeutsnittet**: radene ser utsnittet bare gjennom punktene på grafer, og et punkt som har flyttet
  seg, er et endret objekt. Et nytt utsnitt gir derfor vanlig gjenbruk (ellers tok første dra etter
  panorering ca. 300 ms). Men de huskede radene gis bare med samme utsnitt; ellers viste en rad som
  `x(A)` med `A` funnet i utsnittet det gamle punktet etter panorering
  (`a_new_search_view_keeps_rows_that_do_not_search`, `rows_that_search_follow_the_search_view`).
- **`draw_list` sendes med forenklede kurver** (`draw::slim`, kalt fra `rpc.rs`): punkter i
  polylinjene som ligger innenfor 0,05 px fra linjen mellom naboene som står igjen, tas ut
  (Douglas–Peucker i vinduer på 256 punkter, så tiden vokser lineært også for kurver som svinger).
  Punktene som står igjen, er de samme tallene. En polylinje med flere enn to punkter beholder minst
  tre, fordi `crisp` i `ui/src/canvas/render.ts` legger vannrette og loddrette linjer med to punkter på
  pikselgitteret. Ingen polylinje blir mer enn 0,25 px kortere (et vindu som ville gjort den kortere,
  beholdes helt), så strekmønsteret står der det stod; uten lengdegrensen ble `sin(1/x)` kortere nær 0
  og prikkene etter det stedet flyttet seg. Bare svaret på `draw_list` forenkles: eksporten
  (`export_svg`), sporet, skjermleseren og avstanden til kurvene bruker de fulle kurvene.
  `draw::slim_tests` rasteriserer og sammenligner med det fulle bildet. Forenklingen tar ca. 0,5 ms for
  20 000 punkter. Årsaken til at den trengs: samplingen (`crates/setika-num/src/sample.rs`) deler til
  kurven er flat innenfor 0,25 px, men også til hvert stykke er kortere enn 8 px (`MAX_SEGMENT_PX`), og
  den klipper med én skjermhøyde margin over og under, så en bratt parabel får hundrevis av punkter der
  tre tegner det samme.
- Tegnelisten sendes som JSON. Den kostet lite nok i målingene til at et eget format ikke er innført.

### Grensesnittet

- **`pointerrawupdate`** (`ui/src/graphics/pointer.ts`, `components/view/GraphicsView.tsx`): draing som
  sendes til motoren (punkt, objekt, gliderknott, gliderfelt), følger `pointerrawupdate` der den finnes,
  og steget sendes straks. `pointermove` som kommer etterpå med samme sted, sender ingenting nytt.
  Panorering, klyp og pekerstedet følger `pointermove`. WKWebView har ikke hendelsen, så Mac-appen
  bruker `pointermove`; der leverer WebKit den uten å vente på bildet [målt i Playwright-WebKit, ikke i
  appen]. WebView2 er ikke målt.
- **Tegnelisten samtidig med øyeblikksbildet** (`state/snapshot.ts`, `graphics/content.ts`): tegnelistene
  følger `drawRevision`. Når noe bare flyttes (draing, animasjon), øker den før `ui_snapshot` sendes, så
  `draw_list` går rett etter, mens grensesnittet tar imot bildet. Motoren svarer i rekkefølge, så listen
  gjelder samme innhold. Ved andre hentinger (der flaten eller dokumentet kan byttes) øker den etter
  bildet.
- **Uendrede elementer beholdes** (`kept` i `ui/src/state/snapshot.ts`): objekter, CAS-rader,
  oppgavelisten og deloppgavene med samme innhold som i forrige bilde beholder referansen, så signalene
  ikke varsler om dem.
- **Hver CAS-rad følger bare sitt eget objekt**: hvert objekt som en rad viser, har ett signal per id
  (`ui/src/components/cas/CasRowObject.ts`), som varsler bare når objektet med den id-en er byttet ut,
  og `count` i `CasController.ts` er et memo (`ui/unit/row-object.test.ts`). Uten det regnet alle 5 000
  radene seg ut på nytt per steg i den store fila.
- **Mønstermerkene** (`marks` i `ui/src/shared/a11y.ts`) har likhet på innhold (`sameMarks`). Et nytt
  kart per objekt-array fikk tegneeffekten til å tegne den gamle tegnelista på nytt (ca. 14 ms) før den
  nye kom.
- **`Clip`** (`ui/src/components/common/Clip.tsx`) måler med en `ResizeObserver` etter layout, ikke med
  en gang etter en endring (det tvang fram layout for hver endret rad).
- **`Formula`** lager MathML-en uten den opplest etiketten, og en effekt setter eller fjerner bare
  `aria-hidden` på `<math>`. Avhang MathML-en av etiketten, kjørte hver formel KaTeX og byttet
  `innerHTML` to ganger, og hele CAS-lista måtte legges ut på nytt. `e2e/a11y.test.mjs` sjekker at
  MathML under en etikett er `aria-hidden`.
- **Opplesningen samles**: én felles tidtaker samler alt som ber om opplesning innen 150 ms til ett
  `a11y_speech`-kall (`requestSpeech` i `ui/src/shared/a11y.ts`). Uttrykk i bevegelse venter til de står
  stille (`inMotion`). I motoren bygges tolkekonteksten for opplesningen én gang (`parse_over`), ikke
  for hver tekst.
- **Én henting per bytte**: `restoringSurface` (`ui/src/state/layout.ts`) samler flatebyttene under
  `loadView`, og `loadView` henter én gang når de er utført; den som kaller, henter ikke selv. Et
  flatebytte som feiler, rettes opp etterpå (`confirmSurface`). Grafikken venter fra `loadView` starter
  til innholdet er hentet (`drawingHeld`, også ved oppstart til første henting), og samme innhold og
  utsnitt bes ikke om to ganger (`ui/src/graphics/content.ts`). Før «Åpne» holder `document_state` for å
  spørre om lagring; innholdet hentes bare hvis sendingen av det halvskrevne endret noe som ikke vises.
- **Tvungen layout i `painter`** (`ui/src/canvas/render.ts`): `getComputedStyle(canvas).getPropertyValue("--font-mono")`
  tvinger stil og layout av hele siden én gang per bytte. Å flytte den ville trolig bare flyttet tiden
  [ikke verifisert].

## Prøvd og forkastet

- **`content-visibility: auto` på CAS-radene** (2026-12-21): layout-cpu 4,7 → 2,7 ms, men median og p95
  innenfor støyen. Det krevde også endring i designsystemet og sjekk i WKWebView.
- **Trinnvis tegneliste** (`draw_list` med merket til lista som vises og bare de endrede bitene per
  objekt, `ced446c7`, 2026-12-17): 659 → 3,3 kB per steg i den store fila, men ingen synlig gevinst, og
  flere steg ett bilde for sent i små filer, uten funnet årsak.
- **Direkte sammenligning av CAS-rader i `ui_snapshot`** (2026-12-13): ingen tydelig gevinst.
- **Koordinater avrundet til 1/100 piksel** i tegnelisten sparte lite etter forenklingen og må følge
  zoomen; å klippe bort margen ville gitt avkuttede kurver mens grensesnittet tegner den gamle listen
  under panorering (agentens forslag).
- **Stilene som tabell i `draw_list`** (hvert element peker på en stil; K3) er ikke bygget: `style` på
  hvert element er ca. 240 kB av 670 kB i den store fila, lav prioritet.

## Det som står igjen

- **Draing i den store fila** (#5): radgjennomgangen i `ui_snapshot` går gjennom alle 10 000 radene og
  spiller de rene av én for én. Under 16 ms for hele runden krever at gjennomgangen hopper over rene
  rader, med en indeks fra navn til radene som leser det og tilstanden ved hver omregnet rad. Det er
  ikke bygget.
- **Første rad som leser radene over etter en endring midt i**: én gjennomgang (ca. 30 ms).
- `names::is_stale_point` er ca. 12–20 % av en ny rad (stikkprøve med `sample`).
- **Bildebudsjettet** (#23): tunge grafsøk og første tegning kan overskride det; siste slipp i scenario g
  er ca. 160 ms, og det numeriske ekstremalpunktsøket er tregt.
- **Angreloggen** deler uendrede objekter, men endres tusenvis av objekter i hvert steg, tar hvert steg
  vare på alle de gamle utgavene. Verste fall for regnearket (9000 celler endret i hvert av 200 steg)
  vil gi rundt 100 MiB.
- Oppstart henter to `ui_snapshot` (ett for første skjerm, ett etter at dokumentets oppsett er lest);
  begge er små. Bytte til CAS-fila henter `a11y_view` to ganger (ikke sporet).
