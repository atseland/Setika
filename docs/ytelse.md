# Ytelse

## Dra-steget i den store fila (E10) 2026-12-21

Sporet `feil-s7`. `e2e:ytelse --runder 4 --scenario drag --scenario glider --scenario stor`, main-UI
(`--gammel`, bygget fra main 72ad9c1e) og grenen annenhver gang mot samme motor, last 2,3–4,1.
Synlig median / p95 i ms. Steg over 22 ms (ett bilde for sent) i små filer: 3 av 96 før og 0 av 96
etter i denne kjøringen, men 0 mot 3 i kjøringen før ved last 5–11 (motortiden i de trege stegene var
5–7,6 ms mot vanlig 3,5). Til sammen er det ingen forskjell.

| Måling | Før | Nå | Skript per steg |
|---|---|---|---|
| stor fil: flytte punkt | 104 / 112 | 74,1 / 84,7 | 27,0 → 8,1 |
| dra punkt: steg | 18,4 / 19,9 | 17,7 / 19,1 | 2,7 → 1,4 |
| glidertrekk: steg | 17,0 / 30,1 | 16,2 / 18,0 | 1,9 → 1,1 |

Hva som ble rettet [målt med CPU-profil og spor av hovedtråden]:

- **To canvas-tegninger per steg.** Mønstrene står på som standard, og `marks` i
  `ui/src/shared/a11y.ts` ga et nytt kart for hvert nytt objekt-array. Tegneeffekten leser kartet, så
  øyeblikksbildet tegnet den gamle tegnelista på nytt (ca. 14 ms) før den nye kom. Nå har memoet
  likhet på innhold (`sameMarks`).
- **Alle 5 000 radene regnet om per steg.** `rowObjectMemo` leste hele objektlista i hver rad, og
  `editing()` i hver rad leste `casRows()` gjennom `current()`/`count()`. Nå har hvert objekt som en
  rad viser, ett signal per id (`CasRowObject.ts`), som varsler bare når objektet med den id-en er
  byttet ut, og `count` i `CasController.ts` er et memo. Testen er `ui/unit/row-object.test.ts`.
- `e2e:ytelse` skriver tidslinjen per kall (`timeline` i `maalinger.json`: sendt, svarhoder, lest og
  tolket, i ms fra inndataen).

Tidslinjen viste også at testserveren sender neste kall først når det forrige er besvart (`posts =
serial()` i `transport.ts`). Før rettingen ventet `draw_list` derfor på hovedtråden etter
øyeblikksbildet: sendt ved ca. 36 ms og lest ved ca. 73, selv om motoren bruker 5,5 ms på den. Appen
sender kallene uten å vente, så der var denne ventingen mindre.

**Tauri-kanalen** [målt i den ekte appen, debug]: `draw_list` i den store fila (644 kB) tar 33 ms fra
kall til svar i siden. Motoren alene bruker like mye eller mer på samme kall i debug: 30,2 ms i
`bench_dokument --draing` (med en flytting før hvert kall) og 36,9 ms i testserveren (samme kall og
utsnitt, uten flytting, med serialisering). Kanalen og tolkingen kan derfor ikke skilles fra støyen
og koster høyst noen få ms per steg; `JSON.parse` av teksten tar 1 ms i WKWebView. Kontrollen med et
utsnitt langt unna ga like stort svar (645 kB), så den skilte ikke motor fra kanal.

Det som står igjen per steg i den store fila (ca. 74 ms):

- Motoren ca. 39 ms i serie: `move_point` 5, `ui_snapshot` 28, `draw_list` 5,5. Over 90 % av
  `ui_snapshot` er radgjennomgangen i `crates/setika-api/src/cas/rows/` (`Memo::get`,
  `compute::pass`, `Start::new`) [målt med `sample`, `bench_dokument --draing`]. `Start::new` er ca.
  en fjerdedel; huskingen av den ble fjernet 2026-12-19 (se under). JSON-kodingen og
  sammenligningen i `snapshot.rs` er liten.
- Tre rundturer over HTTP i serie i testserveren.
- Hovedtråden: skript ca. 8 ms, layout over hele dokumentet (ca. 424 000 layout-objekter med CAS-
  radene, 2,5–7,7 ms per bilde selv når få er endret), maling ca. 5,5 ms, canvas ca. 6 ms, og et bilde
  mellom øyeblikksbildet og tegnelista.

**Prøvd og forkastet:** `content-visibility: auto` på CAS-radene (injisert CSS, samme bygg med og
uten): layout-cpu 4,7 → 2,7 ms, men median 81 → 76 og p95 87 → 101 ms, innenfor støyen. Det krevde
også endring i designsystemet og sjekk i WKWebView, så det er ikke tatt inn.

## Øyeblikksbilder under draing (E10) 2026-12-17

Mål (stedfortrederen): en hel runde under draing i den store fila (5 000 objekter, 10 000 celler),
altså endring + `ui_snapshot` + tegneliste, på 16–33 ms.

Måling: `bench_dokument --draing 60`, release på Mac mini. Benken drar `P_0`, `P_500` og `P_999`
(senere også et `PunktPå`-punkt, se under) og glideren `a`, og sender merkene fra forrige `ui_snapshot` slik grensesnittet gjør. Den gamle og den
nye benken ble kjørt annenhver gang, tre runder, ved last 3,5–6,8. «Før» er `main` `0f11223f` med
samme benk. Tallene er median / p95 i millisekunder for hele runden; motorsteget (endring +
tegneliste) er 8–10 ms av dem.

| Draing | Før | Nå |
|---|---|---|
| `P_0` (først i fila) | 79–85 / 86–90 | 28,5–29,6 / 30,4 |
| `P_500` (midt i) | 98–102 / 106 | 29,4–30,0 / 30,8 |
| `P_999` (nær slutten) | 122–129 / 146 | 30,1–30,9 / 31,6 |
| glideren `a` (1000 celler bygger på den) | 75–78 / 88 | 29,3–30,1 / 33,1 |

Årsaken [målt med `sample`]: JSON-koding og sammenligning var bare ca. 5 % av `ui_snapshot`. Tiden
gikk til CAS-radene (76 %) og objektene (18 %), bygget på nytt hvert bilde selv om bare noen få var
endret:

- Alle 5 000 `ObjectDto` ble bygget. Nå huskes de per objekt (`session/object_dtos.rs`). Et objekt
  bygges på nytt når det selv eller noe det bygger på er endret, og når det leser noe som ikke
  står blant foreldrene:
  - celler
  - en fargeregel
  - et symbolsk svar som ikke er ferdig
  - søkeutsnittet, når det er et annet enn sist
- Oppsettet for radgjennomgangen (`Groups`, `Locals`, eierskap) ble bygget hvert bilde. En tid ble
  det husket (`Starts`) til navn, slag, foreldre, kall, rader eller deloppgavemerker endret seg.
  Gevinsten var 8–15 ms under draing i en fil med 5 000 rader (grenen `t3/measure-cas-row-cache`),
  så huskingen er fjernet igjen (2026-12-19, orkestratorens oppdrag), og `Start::new` bygger
  oppsettet for hver gjennomgang.
- Navngivingen (`names::name_rows`) gikk gjennom alle radene over en omregnet rad for å finne
  kilden, ca. 18 µs per rad. Derfor vokste prisen med plassen i fila. Gjennomgangen gir nå det
  raden så (`Pass::seen_by`), og navnene per rad huskes.
- Rader og spor ble kopiert gjennom memo, navngiving og `ui_snapshot`. Nå deles de som `Arc`, og
  `ui_snapshot` gjenbruker JSON-en til en rad eller et objekt med samme `Arc` som sist.
- Figurdefinisjonene ble regnet ut for alle objektene. Nå bygges de fra forrige gjennomgang for
  objektene som ikke er endret.

Hver hurtigvei sammenlignes med full utregning i debug-bygg (`same_as_built`, `same_as_new`,
`same_as_full` og definisjonene), så tester og e2e fanger avvik.
`session::tests::draing` viser at en draing midt i bare bygger punktet og raden på nytt.
Kontrakten er uendret.

Det som står igjen [målt]: `ui_snapshot` er ca. 20 ms. Det meste går til en gjennomgang av alle
10 000 radene (ca. 11 ms), der de rene radene spilles av én for én. For å komme ned mot 16 ms må
gjennomgangen hoppe over rene rader, med en indeks fra navn til radene som leser det og tilstanden
ved hver omregnet rad. Det er ikke bygget: målet på 33 ms holdt uten den.

Første dra etter åpning og etter hver panorering [målt i grensesnittet]: `ui_snapshot` tok
297–327 ms, fordi et nytt søkeutsnitt ga full utregning av radene. Radene ser utsnittet bare
gjennom punktene på grafer, og et punkt som har flyttet seg, er et endret objekt. Nå gir et nytt
utsnitt vanlig gjenbruk, og første steg er 24–26 ms. Samtidig ga memoet de huskede radene når bare
utsnittet var nytt (revisjonen er den samme), så en rad som `x(A)` med `A` funnet i utsnittet viste
det gamle punktet etter panorering (fantes på `main`). Nå gis de huskede radene bare med samme
utsnitt. Testene er `a_new_search_view_keeps_rows_that_do_not_search` og
`rows_that_search_follow_the_search_view` i `session::tests::draing`.

Draing av et punkt på et objekt (`PunktPå(c, t)`) skriver ny parameter i raden hvert steg (E111).
Starten på radgjennomgangen ble da bygget på nytt hvert steg: hel runde 42 ms mot 34 for et vanlig
punkt (samme kjøring). `Groups` leser bare antall argumenter i det skrevne kallet, og om siste
argument er et tall; da ble starten gjenbrukt når bare det tallet var endret (`start::same_call`,
fjernet med `Starts`). Etterpå: 28,1 / 28,7 ms, som de andre punktene (last 3,5). Huskingen
(`Starts`) er fjernet 2026-12-19, se over; testen heter nå
`dragging_a_point_on_an_object_recomputes_few_rows`.

### Grensesnittet (`e2e:ytelse`, 2026-12-17)

`e2e:ytelse --runder 3 --scenario drag --scenario glider --scenario stor`, last 3,3–6,8, Chromium
mot testserveren over HTTP. Synlig er median / p95 / maks i ms; motor er summen av kallene per steg.

| Måling | Synlig | Motor | Transport | Skript (cpu) | kB |
|---|---|---|---|---|---|
| dra punkt: steg (n = 33) | 18,5 / 26,3 / 27,4 | 1,7 | 6,6 | 2,9 | 20,5 |
| glidertrekk: steg (n = 33) | 16,7 / 17,8 / 31,0 | 3,8 | 3,3 | 1,6 | 6,2 |
| stor fil: flytte punkt (n = 22) | 231 / 358 / 381 | 47,9 | 164 | 139 | 659 |

I den store fila er motoren 35–48 ms per steg: `move_point` ca. 5, `ui_snapshot` 23–29 og
`draw_list` ca. 6. Skripttiden (ca. 135 ms) var ikke tegnelista, men CAS-radene: `rowObject`
(`ui/src/components/cas/CasRowObject.ts`) søkte gjennom alle objektene for hver av de 5000 radene
ved hvert steg, og alle radene ble regnet ut på nytt. Nå slås objektet opp i et id-kart bygd én gang
per liste, og hver rad har et memo med likhet på referanse, så bare rader med endret objekt
reagerer (`ui/unit/row-object.test.ts`).

| Stor fil: flytte punkt | Synlig | Skript (cpu) | Runde |
|---|---|---|---|
| main-UI | 203 / 348 | 129 | ab1, last 1,5–3,6 |
| radrettingen | 105 / 116 | 33 | ab1 |
| main-UI | 212 / 347 | 134 | ab3, last 3,6–7,2 |
| radrettingen og trinnvis tegneliste | 118 / 139 | 37 | ab3 |

Det som står igjen per steg: motoren ca. 31 ms i serie, canvas tegner alle objektene på nytt
(ca. 18 ms), og Solid oppdaterer radene og mønstermerkene (`shared/a11y.ts` `marks` bygges for alle
objekter per steg). Under 50 ms er ikke nådd.

**Trinnvis tegneliste, prøvd og forkastet.** `draw_list` med merket til lista som vises, og svar med
bare de endrede bitene per objekt (ced446c7, med differensialtest), ga 659 → 3,3 kB per steg, men
ingen synlig gevinst: 104 / 107 → 103 / 105 ms. Kolonnen «transport» i måleskriptet summerer kall som
overlapper, så ventetid i motorkøen telles dobbelt; den er ikke tiden det tar å sende bytene. I små
filer kom flere steg ett bilde for sent (18 mot 4 av 88 steg over 22 ms), uten funnet årsak. Hva
672 kB per steg koster over Tauri-kanalen i appen, var ikke målt da; se «Dra-steget i den store fila (E10)» øverst.

To ting til fra målingen:

- E116: `a11y_speech` med 9 500 uttrykk tok 22–28 s i motoren etter åpning og slipp i den store
  fila. Motoren i appen er én tråd, så alt annet ventet så lenge. Årsaken var at hver tekst ble tolket
  med en ny tolkekontekst over alle objektene (`Construction::parse`); nå bygges den én gang
  (`parse_over`). «Ferdig» etter slipp: 21,9 s → 650 ms.
- Måleskriptet talte ingen kall: transporten leser svaret med `text()`, og instrumenteringen fanget
  bare `json()`. Nå fanges begge. Tolkingen av svaret regnes da med i hovedtråden, så kolonnene
  «tolking» og «hovedtråd» kan ikke sammenlignes med eldre tabeller.

## Inkrementell gjenberegning (E10) 2026-12-17

Release på Mac mini, `bench_dokument --cas` (5 000 objekter, 10 000 celler), median av tre hele
kjøringer på `t3/cas-performance-benchmarks` etter at `main` (`8c66be44`) er flettet inn. Maskinen
hadde andre spor i gang: last 6 til 8 nå, 13 til 16 da «før» ble målt (på `main` før sporet, med
benken rettet så generatoren ikke gir `n_g` en glider appen aldri gir; den feilen ga 24 s og 8 s i
tabellen fra 16. desember under). Tall i millisekunder.

| Steg | Før | Nå |
|---|---|---|
| Ny CAS-rad (`z = 5`, en feilrad i 2D) | 118 | 87 |
| Ny funksjonsrad (`p(x) = x^2`) | 160 | 66 |
| Ny rad som leser radene over (`x(M_3) + n_3`) | 377 | 63 |
| Ny rad med et navn uten verdi (`q(x) := a x^2`) | 390 | 75 |
| Skrive om et tall midt i (`n_500 := 7`) | 12 600–18 500 | 136 |
| Skrive om et punkt midt i (`P_500 := (1, 2)`) | 11 400–13 900 | 156 |
| Ny rad som leser et tall uten objekt (`h(x) := k x^2`), første / neste | 118–121 | 101 / 67 |
| Ny rad som leser en sum (`w + 1`) | 140 | 66 |
| Slette en rad midt i (`P_250`) og hente radene | 424–441 | 159 |
| Angre slettingen | 362 | 108 |
| Flytte en rad til rommet og hente radene | 317¹ | 52 |

¹ Målt på grenen før rettingen (last 8, én kjøring, `z = 5` som nederste rad), ikke på `main`.

«Neste» er `--gjenta 4`: en ny rad med nytt navn rett etter en annen ny rad (67–69 ms, last 8).
Den første raden etter en åpning eller en endring midt i (her: `h` etter omskrivingene) går
gjennom radene over én gang for å finne uttrykkene til objektene (ca. 30 ms). Radene etter fører
gjennomgangen videre et steg (`Above::carry`), også forbi rader uten objekt (`k := 4`,
`w := Sum(…)`).

**Målene.** Ny rad: under 100 ms for hver radtype i benken, med unntak av den første raden som
leser radene over etter en endring midt i (100–116 ms ved last 7–8). Omskriving midt i: under
200 ms (forslag fra sporet). Grensen er satt fordi et svar innen et par tideler av et sekund etter
Enter oppleves som med en gang i en matteapp, mens sekunder (som før) får eleven til å tro at
appen henger. 136 og 156 ms ligger under. Sletting og flytting regner ut radene som leser den
slettede eller flyttede raden (`Last::realigned`), ikke alle.

**Like svar.** `session/tests/cas_differential.rs` (Dice) kjører tilfeldige endringer (ny rad,
omskriving, sletting, angre, flytting til rommet) og sammenligner hver gjennomgang med en full
utregning; debug-bygg sammenligner i tillegg hver gjenbrukte gjennomgang (`memo::same_as_full`,
panikk ved avvik). e2e (`e2e:files`, `smoke`) og `e2e:app` bygger motoren uten `--release`, så
sjekken er på der; webappen og release-bygget har den ikke. Frø 40–1040 er grønne på siste kode,
og frø som har funnet feil, står fast (`seeds_that_found_errors_still_match`). Svarene
på den store fila og tre kjeder (116 filer fra `--svar`, med omskriving, rettet gjetning,
sletting og angring) er like før og etter sporet (målt med et skript utenfor repoet som bygger
motoren fra `5bf9d7c6` mot grenen).

Det som ble gjort (testene står i `session/tests/cas_incremental.rs` der ikke annet står):

1. `sync` hopper over rader der objektet alt er det raden sier (`Construction::defined_as`).
   Det var omskrivingen midt i: hver rad under redefinerte objektet sitt
   (`a_rewrite_in_the_middle_redefines_only_the_rows_that_read_it`).
2. Prøvene for «Lag glidere» og manglende navn går med `try_out`, uten å holde regnearket i takt
   (`trying_out_a_row_does_not_settle_the_sheet`).
3. `Sheet::set_parse_context` tolker bare formler som kan lese navn
   (`setika-sheet`: `a_new_name_gives_the_same_sheet_as_a_full_rebuild`).
4. En rettet gjetning slår ikke av det huskede om radene over
   (`a_corrected_guess_keeps_what_is_known_about_the_rows_above`).
5. Sletting, innsetting og angre stiller opp radene parvis og kjenner objektene igjen på id
   (`deleting_a_row_in_the_middle_redoes_only_its_readers`).
6. `Above` husker gjennomgangen av radene over og fører den videre når én rad er lagt til nederst
   (`a_second_row_reading_a_number_above_walks_no_rows`,
   `a_row_without_an_object_does_not_break_the_walk_for_the_next`).
7. Flytting til rommet bruker tilbudet fra de huskede radene i stedet for å regne ut alle
   (`moving_a_row_to_space_does_not_redo_all_rows`). Codex F3 (11. desember) krevde en ny
   utregning fordi gjenbruken da ikke var sjekket; nå er den det (Dice, `same_as_full`, og
   `cas_rows_unchanged` sammenligner tilbudet med en full utregning), og Dice flytter rader til
   rommet som ett av stegene.
8. Et navn på flere tegn som kommer, går eller endres, gjør radene der det står inni et ord
   skitne: `axy` er `a*x*y` uten `ax` og `ax*y` med (`Reuse::clean`,
   `a_name_that_comes_or_goes_splits_the_words_that_contain_it_again`). Ordet foran en parentes
   prøves bare med lengdene navnene har (`above::Variables`,
   `a_long_word_is_tried_only_with_the_lengths_of_the_names`).
9. Innstillingene (eksakt/desimal, antall desimaler, vinkelenhet, språk, numerisk rad), Ny og
   Åpne gir de samme svarene og det samme regnearket som en full utregning
   (`settings_new_and_open_give_the_answers_of_a_full_evaluation`).

Det som står igjen:

- `names::is_stale_point` (eies av `cas3`) er ca. 12–20 % av en ny rad (stikkprøve med `sample`).
- Første rad som leser radene over etter en endring midt i: én gjennomgang (ca. 30 ms). Å føre
  gjennomgangen videre forbi en endret rad krever tilstanden ved hver rad, ikke bare de to siste.
- Øyeblikksbilder under draing: se «Øyeblikksbilder under draing (E10)» over.
- K3 (kontrakten) trengtes ikke; ingen DTO er endret.

## Inkrementell gjenberegning (E10) 2026-12-16

Release på Mac mini, median av tre kjøringer, før (`main`, `5efec902`) og etter annenhver gang.
Maskinen hadde andre jobber i gang (last 2 til 4). Tall i millisekunder.

| `bench_dokument --cas` (5 000 objekter, 10 000 celler) | Før | Etter |
|---|---|---|
| Ny CAS-rad (`z = 5`, en feilrad i 2D) | 464 | 77 |
| Ny funksjonsrad (`p(x) = x^2`) | 482 | 96 |
| Ny rad som leser radene over (`x(M_3) + n_3`) | 473 | 125 |
| Ny rad med et navn uten verdi (`q(x) := a x^2`) | 701 | 245 |
| Skrive om et tall midt i (`n_500 := 7`) | 85 300 | 23 900 |
| Skrive om et punkt midt i (`P_500 := (1, 2)`) | 85 900 | 8 300 |
| Første skjerm | 370 | 374 |
| Åpne | 94 | 94 |

Raden med navn uten verdi er målt i en egen serie etter rettingsrunden (last 3 til 6). Den prøver
på en kopi av figuren om «Lag glidere» vil tegne noe. Letingen etter navnet bruker nå det
utregningen alt har lest av radene over (324 ms før rettingen, én kjøring); selve prøven med
glidere går fortsatt gjennom radene over.

Kjedene er målt mot `544a303f`, før W47 ble flettet inn:

| `bench_dokument --kjede`, ny CAS-rad | 2000 før / etter | 6000 før / etter |
|---|---|---|
| Tallkjede | 74 / 13 | 235 / 43 |
| Punktkjede | 97 / 18 | 325 / 59 |
| Uavhengige | 66 / 12 | 211 / 40 |

Målet på under 100 ms (orkestratorens forslag) er nådd for benkens `z = 5`, ligger på grensen for
en funksjonsrad (96 og 101 ms i to serier) og er ikke nådd for en rad som leser navn fra radene
over. Svarene fra motoren på den store fila og på kjeder med 2000 objekter er like før og etter,
også etter omskrivinger midt i (bare øktstemplene skiller).

Det som ble gjort:

1. Rader og objekter som legges til på slutten, regnes ut alene; radene over spilles av. En
   omskrevet rad regner ut seg selv og dem som leser den (`cas/rows/reuse.rs`). Alt annet (slette,
   flytte, endre hvilke ord raden bruker) regner fortsatt ut alle.
2. Det nederste rad og en ny rad ser av radene over, huskes fra forrige utregning
   (`cas/rows/above.rs`). Skriving og navngiving slipper da å tolke radene over på nytt, så lenge
   raden ikke leser navn derfra.
3. `sync` går gjennom radene over én gang, og bygger bare gjennomgangen på nytt når radene eller
   konstruksjonen endres. Før tolket den alle radene over for hver rad (omskriving midt i).

Det som står igjen for en rad som leser radene over (stikkprøve med `sample`): gjennomgangen av
radene over for å finne uttrykket til objektet, utregningen i `Memo` og formlene i regnearket, som
tolkes på nytt når det kommer et nytt objektnavn. Ved omskriving midt i går resten av tiden mest
til geometrimotoren: hver rad redefinerer objektet sitt, og hver redefinering går gjennom hele
konstruksjonen. Den første omskrivingen i en åpnet fil (tallet i tabellen) endrer i tillegg
definisjonen til hver tallrad etter den endrede, så gjennomgangen bygges på nytt for hver av dem.

## Store dokumenter og lange kjeder 2026-12-16

Release på Mac mini, median av tre kjøringer, før (`b33af484`) og etter annenhver gang. Maskinen
hadde andre jobber i gang (last 2 til 5). Tall i millisekunder.

| `bench_dokument --cas` (5 000 objekter, 10 000 celler) | Før | Etter |
|---|---|---|
| Ny CAS-rad (`z = 5`) | 5403 | 466 |
| Første skjerm | 3776 | 372 |
| Åpne | 95 | 95 |

Målet på under 100 ms for ny rad (orkestratorens forslag) er ikke nådd. Koden fra 13. desember
(`2ef62f35`), bygd på nytt i dag, tok 265 ms for ny rad og 219 ms for første skjerm. Gapet på
ca. 200 ms er spredt på flere poster i stikkprøvene, mest at radene over nå tolkes flere ganger
(`Groups`, `Locals`) og avrundingen som er kommet til; ingen enkeltpost med en liten retting skilte
seg ut.

`bench_dokument --kjede` åpner kjeder av tall (`a_k = a_{k-1} + 1`), kjeder av punkter
(`A_k = (x(A_{k-1}) + 1, y(A_{k-1}))`) og like mange uavhengige tall:

| 6000 objekter | Åpne før / etter | Første `ui_snapshot` | Neste `ui_snapshot` | Ny CAS-rad |
|---|---|---|---|---|
| Tallkjede | 75 / 78 | 2847 / 221 | 774 / 74 | 3549 / 232 |
| Punktkjede | 78 / 81 | 4547 / 237 | 31 / 32 | 7491 / 331 |
| Uavhengige | 67 / 70 | 2110 / 162 | 34 / 35 | 3568 / 205 |

Etter rettingen dobles tidene omtrent når antallet dobles: tallkjeden har første `ui_snapshot` på
53, 109 og 221 ms for 1500, 3000 og 6000 objekter (før: 215, 788 og 2847). I debug åpnes 6000 i
tallkjede med første `ui_snapshot` på ca. 2,1 s, mot 1,6 s for uavhengige (én kjøring; E25 meldte
16,7 mot 1,8 s).

Postene, i den rekkefølgen de ble rettet:

1. Hver rad kopierte alle svarene fra radene over for å sette inn `$n`. Kopien kom med `a79ff416`
   (15. desember). Nå slås svaret opp.
2. Parseren kopierer navnene i konteksten for hver tekst den tolker, og radene gir ett navn hver.
   Navnene ligger nå i delte bunker (`lexer/name_set.rs`).
3. Verdien til et tall vandret gjennom alle forfedrene før den sjekket hvor dypt uttrykket var.
4. Kurvepunktene og radgliderne tolket alle radene over for hver rad. Siden P25 leses punktraden
   med navnene radene over gir (en skjult kurve er fortsatt en funksjon, D357), men gliderne går
   gjennom radene én gang, og en tangent i et kurvepunkt bruker gjennomgangen som pågår (S4 F1).
5. Prøvekjøringen av en konstruksjonsrad uten objekt tolket hele regnearket på nytt. Den bruker
   nå `Construction::try_out`, som ikke holder cellene i takt (ca. 60 ms av ny rad).

Testene `a_long_chain_does_not_walk_all_ancestors_for_each_number` (teller besøk, ikke tid) og
`behaves_like_a_set_across_sealed_piles_and_copies` vokter punkt 3 og 2. Punkt 1, 4 og 5 voktes
av tellere i `session/tests/cas_incremental.rs`: `a_reference_looks_up_only_the_row_it_names`
(svarene `$n` slår opp), `curve_points_and_row_sliders_walk_the_rows_once` og
`tangent_vectors_between_curve_points_walk_the_rows_once` (gangene radene over gjennomgås,
`ABOVE_WALKS`) og `trying_out_a_row_does_not_settle_the_sheet`
(gangene regnearket holdes i takt, `setika_geo::sheet_settled`, bare i debug). Telleren for `$n`
ser bare oppslagene; en kopi som bygges utenom oppslaget, fanger den ikke. Svarene fra motoren på den
store fila og på kjeder med 2000 objekter er like før og etter (bare øktstemplene skiller).

Det som sto igjen av ny rad før rettingen over (fra stikkprøver med `sample`, avrundet): ca. 250 ms regner ut alle
radene på nytt, 70 ms navngir dem, 100 ms sjekker og viser den nye raden, og hver av de tre
tolker radene over på nytt. Et `ui_snapshot` etter en flyttet figur, der radene spilles av, tok
alene ca. 110 ms (`--bytes stor`). Se E10 i [gjenstar.md](gjenstar.md).

## Synkronisering og geometrisk sted 2026-12-13

- E10. Når én rad synkroniseres, bygger motoren fortsatt lokale definisjoner og
  radreferanser over den. Den kontrollerer grafikkuttrykket bare for raden som skal vises.
  Forsøket med direkte sammenligning av CAS-rader i `ui_snapshot` ga ingen tydelig gevinst
  (30,2 ms før og 30,8 ms i median etter for uendret dokument) og er tatt ut.
- P3. Ved ferdig tegning av et geometrisk sted fra en glider via en funksjon til et
  ekstremalpunkt eller nullpunkt kan første runde beregne midtpunktene på en egen tråd.
  Avbrytbare jobber beholder én tråd. `parallel_midpoints_match_serial_search` sammenligner
  alle punktene. Siste slipp i `bench_interaktiv g` tok 191 ms før (én måling) og
  165, 161 og 161 ms etter, avrundet. Dette er fortsatt over bildebudsjettet.

## Oppfølging 2026-12-13

Tre release-kjøringer på Mac mens andre tester kjørte. Tallene viser nivået og er
ikke en kontrollert før-og-etter-måling.

- E10. `bench_dokument --cas` tok 328, 268 og 270 ms for ny rad. Lokale definisjoner
  slås opp etter navn uten å kopiere alle tidligere uttrykk for hver funksjon.
  Rader uten egne navn trenger bare søk etter radreferanser ved flytting til rommet.
  Ved uendret ID-rekkefølge sammenlignes objektene direkte i øyeblikksbildet.
  Hele lista serialiseres fortsatt, og `sync_where` kan fortsatt gå gjennom tidligere rader flere ganger.
- P3. `bench_interaktiv f` tok 38, 35 og 31 ms for første tegning. Kryssede kanter
  representeres med fire bit per rute uten egen vektor. I siste del av g tok slipp
  204, 204 og 205 ms. Det numeriske ekstremalpunktsøket er fremdeles tregt.

## Stor fil, grafikk og angrelogg 2026-12-12

- `bench_dokument --cas` med 5 000 objekter og 10 000 celler. Ny CAS-rad tok
  512 ms før og 281 ms etter i median over tre kjøringer. `edit_latex` låner navnelista
  for rader uten referanser. Med delte rader i tillegg tok det 285 ms i en full kjøring.
- `bench_interaktiv f` måler nå første tegning separat fra glidertrekk. Fire implisitte
  kurver og tolv grafer tok 63 ms før og 41 ms etter i median over tre kjøringer.
  Rutenettet gjenbruker talluttrykk langs én akse. Halvering på kantene er uendret.
- I scenario g prøver kvadratrotberegningen primtall fra en delt tabell og beholder
  budsjettkontrollene. Slipp tok 195 ms mot 317 ms med forrige versjon.
- Angreloggen deler uendrede CAS-rader. I `bench_dokument` gikk minnet for 200 steg
  med vekselvis punktflytting og celleendring fra 93,6 til 58,1 MiB. Med 100 glidertrekk
  som endrer 9 000 celler hver, gikk det fra 142,9 til 103,6 MiB. Én måling av hver.

## Tidligere måling 2026-12-12

Én runde i Chromium med `e2e:ytelse`, scenarioene oppstart, oppgave og dokument, ga ett
`ui_snapshot`, ett `draw_list` og ett `a11y_view` i hvert tilfelle, også ved bytte til CAS-fila.
Oppstart lar `loadView` hente radene etter innstillingene. Tegning og opplesning venter på
utsnittet. Ved oppgavebytte avslutter motoren stegvisningen før den bytter oppgave.

Scenario e i `bench_interaktiv` kan kjøres igjen. Med nye verdier var p95 for UI-runden
10,68 ms og slipp 31,91 ms. Med tidligere verdier var tallene 7,71 og 0,94 ms.
I `bench_dokument` tok ny CAS-rad i stor fil 544 ms før og 556 ms etter endringene
i hver sin enkeltmåling. Det viser ingen sikker forbedring. Synkronisering gjenbruker nå
navnekontrollen fra samme gjennomgang som bygger grafikkuttrykket, og tegnevalget
tolker funksjonsraden én gang. Flere berørte rader krever fortsatt flere gjennomganger.

Scenario g avgrenser nå funksjonen til [−20, 20] før `Ekstremalpunkt(f, 1)`.
Geometrisk sted gjennom et ekstremalpunkt tok 7,16 ms p95 ved nye gliderverdier,
men 3,93 sekunder ved slipp. Profilering viste at `extract_root` laget store heltall
ved hvert forsøk på å dele ut kvadratfaktorer. Med samme prøvedivisjon i `u64` når
tallet får plass, tok slipp 370 ms med nye verdier og 620 ms ved gjentakelse under
samtidig testkjøring. Uten andre testjobber tok slipp 317 ms i begge tilfeller.
UI-runden under bevegelse hadde da p95 på 8,50 og 7,06 ms. Dette er enkeltmålinger. Den eldre målingen brukte andre argumenter.
Med 100 angresteg der 9 000 celler endret verdi tok loggen 142,9 MiB og angre tok 60 ms.
Begge ytelsestestene i `setika-geo/tests/perf.rs` besto med avgrenset sinusfunksjon.

Mål: ett steg under draing eller med en glider (endring + omregning + tegneliste for et utsnitt på
1200×800) skal holde seg innenfor **16 ms** i motoren.

## Slik måler du

```sh
cargo run --release -p setika-api --example bench_interaktiv            # alle scenariene
cargo run --release -p setika-api --example bench_interaktiv a c        # utvalgte (a–g)
cargo run --release -p setika-api --example bench_dokument              # oppstart, stor fil, minne
```

Målingene går gjennom `rpc::call`, samme kommandotolk som appen, og regner med serialisering til
JSON og oppdatering av vindustittelen. Hver bevegelse har 120 steg med nye verdier, og kjøres så
en gang til over de samme verdiene. Det rapporteres median, p95 og maks:

- **motorsteg**: endringen og tegnelisten (scenen i 3D, utsnittet i regnearket);
- **hele UI-runden**: i tillegg `objects`, `cas_rows` og `document_state`, som grensesnittet henter
  etter hver endring;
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

Merk: tidene er veggklokke. Sammenlign bare tall tatt på samme maskin, annenhver gang gammel og ny
utgave.

`bench_dokument` har også fem verktøy:

```sh
cargo run --release -p setika-api --example bench_dokument -- --skala [punkter|blandet] 50 100 200
cargo run --release -p setika-api --example bench_dokument -- --skriv <mappe>
cargo run --release -p setika-api --example bench_dokument -- --bytes <fil.setika|stor> [dybde]
cargo run --release -p setika-api --example bench_dokument -- --kjede [antall ...]
```

`--draing [runder]` drar `P_0`, `P_500` og `P_999` og glideren `a` i den store fila, med merkene
fra forrige `ui_snapshot` slik grensesnittet sender dem, og skriver ut endring, tegneliste,
`ui_snapshot` og hele runden.

`--bytes` åpner fila (`stor` er fila med 5000 objekter) og deler `ui_snapshot` og `draw_list`
opp etter felt (kB, andel og antall per sti, til den oppgitte dybden), teller kurvepunktene, og
viser hva som er nytt i øyeblikksbildet etter at punktet `P_0` er flyttet. Merk at «hele
UI-runden» i `bench_dokument` og `bench_interaktiv` henter `objects` og `cas_rows` hver for seg;
grensesnittet henter `ui_snapshot`.

`--skala` måler åpning, `cas_rows`, `ui_snapshot`, `objects` og `draw_list` for filer med så mange
objektgrupper som oppgitt (fem objekter per gruppe, så `50` gir 250 objekter; utskriften viser
antall objekter). `--skriv` lager testfilene til målingen av
grensesnittet: `middels.setika` (100 objekter og 10 000 celler) og `ark.setika` (glider `a` og
10 000 celler, der B1:B1000 bygger på `a`).

### Grensesnittet

```sh
pnpm -C ui e2e:ytelse                                         # bare ny utgave (ui/dist)
pnpm -C ui e2e:ytelse --gammel <dist> --runder 5 --steg 12    # gammel og ny annenhver gang
pnpm -C ui e2e:ytelse --scenario drag --scenario celle --profil --ut <mappe>
pnpm -C ui e2e:ytelse --scenario dokument --profil --spor --ut <mappe>    # også et spor med layout
```

`ui/e2e/ytelse-ui.mjs` går gjennom køen (`testkjor.sh --uten-gjenbruk`), bygger `e2e_server` og
`bench_dokument` med `--release`, lager testfilene og kjører scenariene i den hodeløse
nettleseren. Den måler tre lag for hvert steg: tid i motoren (`Server-Timing` fra testserveren),
transport og tolking av JSON (med antall bytes), og hovedtråden. «Hovedtråd» er resten av
tiden utenfor kallene (fra inndata til første kall, mellom kallene og fra siste svar til tegnet
bilde); det er ikke CPU-tid, og ventetid på tidtakere telles med. CPU-tiden står for seg
(`Performance.getMetrics` fra CDP). «Synlig» er tiden fram til bildet er tegnet etter siste kall
som påvirker skjermen; «ferdig» tar med de utsatte kallene for skjermleseren (`a11y_*`, ca. 600
ms senere). Lagringen av utsnittet (`set_view_state`, 200 ms etter siste endring,
`ui/src/state/prefs.ts`) telles ikke i «synlig». Første steg i hver bevegelse er oppvarming og telles
ikke. `--profil` lagrer CPU-profiler (`.cpuprofile`). Sammendraget har en andre tabell med alle
kallene i steget og antall `ui_snapshot`, `draw_list`, `set_surface`, `a11y_view` og
`a11y_speech`; i `maalinger.json` viser `commands` utsnittet for hver `draw_list` og antall
uttrykk i hvert `a11y_speech`.

Begge utgavene av grensesnittet kjører mot samme testserver, bygget fra arbeidskopien. Målingen
sammenligner derfor bare grensesnittet; motoren sammenlignes med `bench_interaktiv` og
`bench_dokument`.

En gammel utgave av grensesnittet bygges uten ny worktree:

```sh
git archive <commit> ui | tar -x -C <mappe>
(cd <mappe>/ui && pnpm install && pnpm exec vite build --outDir <dist>)
```

Begrensninger: dette er Chromium, ikke WKWebView eller WebView2, og transporten er HTTP med ett
kall om gangen, ikke kanalen i Tauri. Tallene sammenligner utgaver; de er ikke tiden i appen.
Én runde (alle scenariene, gammel og ny) tar ca. 4 min; fem runder ca. 19 min, pluss ca. 2,5 min
første gang for å lage CAS-filen med 300 rader.

## Objekter og rader som endringer (11. desember 2026)

K1 og K2 fra «Forslag som krever endring i kontrakten» er bygget: `ui_snapshot` sender `objects`
og `casRows` som endringer mot det grensesnittet har, og `subtasks` bare når de er endret. Reglene
står i `docs/ARCHITECTURE.md` («Én henting per endring») og i modulteksten i
`crates/setika-api/src/snapshot.rs`. Motoren regner fortsatt ut hele listene og sammenligner
dem med det den sendte sist; den sparer bytes og arbeidet i grensesnittet, ikke utregningen.

### Før / etter [målt]

Grensesnittet: `e2e:ytelse --runder 3` med scenariene `stor`, `drag`, `glider`, `cas`,
`dokument` og `apne`. Før er `b0179247` og `e6f1268e` (motor og grensesnitt før endringen), etter
er grenen `t3/incremental-ui-snapshots`. Synlig tid median / p95 i ms, kB per runde. Last
2–6 (andre agenter bygget samtidig).

| måling | før | etter |
|---|---|---|
| stor fil (5000 objekter): flytte punkt | 254 / 490, 4369 kB | 227 / 462, 670 kB |
| stor fil: slipp | 117 / 118, 2530 kB | 101 / 102, 668 kB |
| dra punkt (100 objekter): steg | 16,8 / 17,6, 91,1 kB | 17,0 / 18,3, 20,2 kB |
| glidertrekk: steg | 15,9 / 17,8, 5,6 kB | 16,3 / 18,3, 5,7 kB |
| CAS 300 rader: ny rad | 63,5 / 73,3, 295 kB | 60,8 / 63,4, 140 kB |
| bytte dokument: middels til CAS-fil | 166 / 168, 267 kB | 168 / 175, 267 kB |
| bytte dokument: CAS-fil til middels | 117 / 118, 92,2 kB | 114 / 116, 92,3 kB |
| åpne middels fil | 131 / 132, 92,2 kB | 130 / 132, 92,3 kB |

Drasteget og glidertrekket er bundet av bildetakten (se «Dra-steget i hovedtråden»); der sparer
endringen bare bytes. «glidertrekk: trykk» så tregere ut med 3 runder (23,0 → 31,9 ms); med 8
runder på begge er det 25,6 / 33,8 før og 29,5 / 33,9 etter. Begge hopper mellom ett og to bilder,
så forskjellen er bildetakt. Bytte og åpne sender hele lister og er uendret.

Motoren: `bench_dokument`, gammel og ny annenhver gang, seks ganger hver, median av medianene.

| måling (stor fil) | før | etter |
|---|---|---|
| `ui_snapshot` etter flytting av ett punkt (merkene fra forrige svar) | 89,6 ms, 3701 kB | 84,5 ms, 2 kB |
| første skjerm | 174,8 ms | 180,5 ms |

Første skjerm er ca. 3 % tregere: hellisten serialiseres to ganger, én gang per element for å
huske hva som ble sendt og én gang i svaret. Det merkes ikke i «åpne middels fil» eller «bytte
dokument». Samme vei går angre, gjøre om og bytte oppgave i den store fila; de er ikke målt med
`ui_snapshot`. Det motoren husker (`Host::sent`), er ca. 3,5 MB JSON i den store fila [anslått,
ikke målt; «minne etter åpning» i `bench_dokument` måles før første `ui_snapshot`]. Tidsgevinsten
i motoren er liten og delvis innenfor støyen (enkeltkjøringene overlapper); gevinsten som står
seg, er bytene og tolkingen i grensesnittet.

### Det som står igjen [målt]

- **Stor fil, flytte punkt, 227 ms:** motor 76 ms og transport 129 ms (median). Transporten var
  126 ms før, med 4369 kB; den følger altså ikke bytene [målt; årsaken er ikke undersøkt]. Det
  som står igjen av bytes, er `draw_list` (ca. 670 kB, K3 tar 240 kB av dem). `ui_snapshot`
  bygger fortsatt alle 5000 objektene og radene for å sammenligne; å spare det krever at motoren
  vet hva som er endret.

### Differensialtesten

`snapshot::differential::merged_changes_match_the_full_lists` (30 frø × 30 steg; flere med
`SNAPSHOT_DIFF_SEEDS`, kjørt med 1000 frø i `--release`): en klient som fletter som grensesnittet,
og etter hver henting er lista lik den hele. Stegene: flytte punkt (også i samme bevegelse),
glider, celle, nytt og redefinert objekt (også 3D), slette, skjule, gi nytt navn, CAS-rad ny,
slettet og vist, angre og gjøre om, bytte flate, ny og valgt oppgave, slettet og gitt tilbake oppgave, nytt og åpnet dokument,
tapt svar, fremmed kall uten merker, og hentinger som hopper over endringer. Rekkefølgen
(`order`) kommer aldri i en ekte endring, fordi objektene er sortert på id; den prøves med
syntetiske lister i `a_new_order_is_sent_and_followed`. Flettingen i TypeScript prøves i
`ui/e2e/list-changes.test.mjs`.

## Datamengden mellom motor og grensesnitt (11. desember 2026)

Grenen `t3/reduce-ui-payload`. Utsnittet er 1200 × 800 px over [-12, 12] × [-8, 8], som i
målingene ellers. Testfilene er de fra «Grensesnittet» over; CAS-fila har 300 rader (100
`k x^2 + 2x - k`, 100 `(x + k)^2`, 100 `a_k = k`).

### Hva bytene består av [målt]

`bench_dokument -- --bytes`, før rettingen:

| Svar | Fil | kB | Det meste |
|---|---|---|---|
| `draw_list` | CAS-fila | 3818 | 99 % er punktene i 221 polylinjer: 99 657 punkter, ca. 450 per graf, ca. 17 byte per tall. Bare 33 % av punktene ligger i utsnittet; resten ligger i margen på én skjermhøyde over og under som samplingen klipper til. |
| `ui_snapshot` | CAS-fila | 160 | `casRows` 102, `objects` 49, `subtasks` 9 |
| `ui_snapshot` | middels (100 objekter) | 73 | `casRows` 36, `objects` 34, `subtasks` 3 |
| `draw_list` | middels | 20 | `style` på hvert element: 24 % på punktene alene |
| `ui_snapshot` | stor (5000 objekter) | 3701 | `casRows` 1834, `objects` 1712, `subtasks` 150 |
| `draw_list` | stor | 670 | `style` på de 3000 punktene er 240 kB (36 %), samme stil gjentatt |

Per kall i grensesnittet (`e2e:ytelse`, før): ny CAS-rad er `draw_list` 3682 kB og
`ui_snapshot` 164 kB av 3866 kB. Bytte fra middels til CAS-fila er fire `draw_list` à 3656 kB og
tre `ui_snapshot` (doble hentinger, flaskehals 4). Et drasteg i middels er `ui_snapshot` 75 kB og
`draw_list` 18 kB. `objects` og `casRows` har ett element per objekt eller rad; i den store fila
står hvert objekt også som en CAS-rad, og begge har tekst, LaTeX og resultat for det. Det store
der er antallet, og at alt sendes på nytt ved hver endring (punkt 1 under).

Årsak til de store tegnelistene [kode]: samplingen (`crates/setika-num/src/sample.rs`) deler
til kurven er flat innenfor 0,25 px, men også til hvert stykke er kortere enn 8 px
(`MAX_SEGMENT_PX`), og den klipper til utsnittet med én skjermhøyde margin over og under. En bratt
parabel som `300x^2 + 2x - 300` er nesten rett gjennom hele margen og får ca. 400 punkter der tre
tegner det samme.

### Rettingen: færre punkter, samme form

`draw_list` tar ut punkter i polylinjene som ligger innenfor 0,05 px fra linjen mellom naboene
som står igjen (`draw::slim`, kalt fra `rpc.rs`; Douglas–Peucker i vinduer på 256 punkter, så
tiden vokser lineært også for kurver som svinger). Punktene som står igjen, er de samme tallene
som før. En polylinje med flere enn to punkter beholder minst tre, fordi `crisp` i
`ui/src/canvas/render.ts` legger vannrette og loddrette linjer med to punkter på pikselgitteret. Ingen
polylinje blir mer enn 0,25 px kortere (et vindu som ville gjort den kortere, beholdes helt), så
strekmønsteret står der det stod; motoren gir selv kurve nr. 2, 3 og 4 hvert sitt strekmønster.
Bare svaret på `draw_list` endres: eksporten (`export_svg`), sporet, skjermleseren og avstanden
til kurvene bruker de fulle kurvene som før. Kommandoene, DTO-ene, filformatet og angreloggen er
ikke endret.

Ser likt ut [målt, `draw::slim_tests`]: rasterert med motorens rasterer skiller bildet seg fra
det fulle på 700–5400 av 3,84 mill. fargekanaler, og høyst ett trinn i kantutjevningen (ca. 60
av 255). Det samme fulle bildet flyttet 0,05 px til siden skiller seg på 40 000–60 000 kanaler
med samme største forskjell. Testen feiler ved 0,5 px, og uten lengdegrensen: `sin(1/x)` svinger
tettere enn 0,05 px nær 0, så streken ble kortere der og prikkene etter det stedet flyttet seg
(største forskjell 225). Med grensen beholdes de punktene; vanlige kurver blir like små som uten
(CAS-fila 116 kB, scenario f 438 kB). Valgt bort (agentens forslag):
koordinater avrundet til 1/100 piksel sparte bare 24 kB etter forenklingen og må følge zoomen;
å klippe bort margen ville gitt avkuttede kurver mens grensesnittet tegner den gamle listen under
panorering.

Tid i motoren [målt]: forenklingen tar ca. 0,5 ms for 20 000 punkter. `bench_interaktiv`, før /
etter annenhver gang, to ganger: tegning i scenario a 0,42–0,51 / 0,36–0,37 ms og 90,8 / 16,0 kB;
scenario f 1,85–2,20 / 1,75–1,78 ms og 1054 / 435 kB.

Før / etter (`e2e:ytelse --runder 3 --scenario drag --scenario cas --scenario dokument`, før og
så etter på samme maskin med lastsnitt ca. 4,7; median, ms):

| Måling | Synlig | kB | Motor | Transport |
|---|---|---|---|---|
| CAS 300 rader: ny rad | 93,6 / 70,4 | 3866 / 295 | 33,7 / 31,7 | 22,8 / 14,5 |
| bytte dokument: middels til CAS-fil | 299 / 233 | 14 555 / 697 | 100 / 72 | 89 / 56 |
| bytte dokument: CAS-fil til middels | 151 / 132 | 3793 / 329 | 55 / 48 | 40 / 29 |
| dra punkt (100 objekter): steg | 32,5 / 33,5 | 91 / 91 | 5,2 / 5,3 | 3,0 / 2,8 |

Etter at `main` med «Retting av doble hentinger» er flettet inn (samme kommando, én måling):
CAS ny rad 65,0 ms og 295 kB, bytte fra middels til CAS-fila 189 ms og 267 kB (8 kall), tilbake
116 ms og 92 kB, dra punkt 33,0 ms og 91 kB per steg.

Flytte ett punkt i den store fila (`bench_dokument`, gammel og ny annenhver gang, to ganger):
motorsteg 8,6 / 8,6 ms, hel UI-runde 154,7–154,9 / 155,3–155,4 ms, 686 kB tegning og 1753 kB
`objects` i begge. Den fila har ingen grafer, så rettingen virker ikke der.

### Det som står igjen [målt]

1. **Stor fil, flytte ett punkt:** øyeblikksbildet er 3701 kB per runde, men bare 3 av 5000
   objekter og 2 av 5000 CAS-rader er endret (under 1 kB til sammen), og `subtasks` (150 kB) er
   uendret. Tiden går likevel mest til utregning, ikke bytes: rett etter en endring tar
   `ui_snapshot` 150–173 ms og `cas_rows` alene 135 ms, mot 54 og 35 ms når ingenting er endret
   imellom; `objects` (1,75 MB) tar 15 ms. De 135 ms er omtrent hele radutregningen for 5000
   objekter (`--skala`: `cas_rows` 148,6 ms første gang), så det ser ut til at alle radene regnes
   ut på nytt når ett punkt flyttes, selv om bare 2 endres [målt; årsaken i koden er ikke
   undersøkt]. Rettingen ligger i motoren og krever ingen kontraktsendring. K1 og K2 sparer
   bytene, ikke denne tiden.
   Rettet: se «Rader etter en endring (11. desember 2026)».
2. **Dra punkt i 100 objekter, 33 ms per steg:** motor 5 ms, transport 3 ms og JSON-tolking 0,2
   ms; CPU i JavaScript 4,3 ms og stil og layout under 1 ms per steg. Resten, ca. 24 ms, er
   ventetid i hovedtråden (tidtakere eller bilder), ikke data. Profilert og rettet i «Dra-steget i
   hovedtråden (11. desember 2026)».
3. **Stil på hvert tegneelement:** 240 kB av 670 kB i den store fila (K3).

### Forslag som krever endring i kontrakten

Forslag fra agenten. K1 og K2 er bygget (brukerens ja 2026-12-11), se «Objekter og rader som
endringer (11. desember 2026)». K3 er ikke bygget.

- **K1. `objects` og `casRows` som endringer.** `Known` får et merke for objektlisten (som for
  `casRows` og `tools` i dag), og svaret har bare objektene og radene som er nye eller endret
  siden merket, og id-ene som er borte. Stor fil: ca. 3,5 MB → under 1 kB per drasteg. Tid spart:
  serialiseringen av `objects` (15 ms) og radene i motoren, og transport og tolking i
  grensesnittet (ikke målt der; den store fila åpnes ikke i `e2e:ytelse`). Motoren må vite hvilke
  objekter som er endret, ellers må den fortsatt regne og sammenligne alt, og punkt 1 over står
  igjen. Berørte filer: `crates/setika-api/src/snapshot.rs` (`Known`, `Snapshot`),
  `dto.rs`, `ui/src/generated/`, `ui/src/state/snapshot.ts` (fletter endringene inn).
- **K2. Merke på `subtasks`**, som på `casRows`: 150 kB per runde i den store fila, 9 kB i
  CAS-fila. Berørte filer: `snapshot.rs`, `ui/src/generated/`, `ui/src/state/snapshot.ts`.
- **K3. Stilene som tabell i `draw_list`** (hvert element peker på en stil): 240 kB → noen få kB i
  den store fila, ca. 20 → 14 kB i middels. Berørte filer: `dto.rs` (`DrawItem`, `DrawList`),
  `draw.rs`, `ui/src/canvas/render.ts`, `ui/src/shared/a11y.ts`, og `svg.rs` og `raster.rs`, som tegner samme
  liste. Lav prioritet.

## Rader etter en endring (11. desember 2026)

Grenen `t3/reuse-unchanged-cas-rows`. Retter punkt 1 i «Det som står igjen» over.

Årsak [kode]: `cas/rows/memo.rs` (`Memo`) husket hele radlisten med konstruksjonens revisjon som nøkkel, så
enhver endring (ett punkt flyttet) regnet ut alle radene på nytt. CAS-motoren husket svarene,
men hver rad kostet likevel formatering, tolking og `wanted_sliders` (`sample` på den store
fila: 90–110 ms per gjennomgang). I tillegg regnet `name_rows` grafikkildene for alle radene ved
hvert kall, også når ingenting var endret (ca. 27 ms).

Rettingen [kode], i `cas/rows/` og `cas/names.rs` (den gang `cas_rows.rs` og `cas_names.rs`):

- `Memo` husker forrige gjennomgang (`Last`): radene, en kopi av objektene, og per rad hva den
  leste (`Trace`: navnene i teksten og uttrykket, definisjonene den slo opp, `$n`, punktene den
  la til og det den ga videre). Etter en endring finner `Reuse` objektene som er endret
  (sammenlignet med kopien) og alt som bygger på dem. Navnene en rad leser, er også alle navnene
  motoren slo opp for den, med eller uten definisjon (`cas::engine::Seen`), og navnene `$n` setter
  inn (rettingsrunde 2). En rad regnes ut på nytt når den har
  feil, leser et endret navn, en celle i regnearket, eller en `$n`-rad som er regnet ut på nytt,
  eller når raden selv er endret. De andre spilles av. Gir en ny utregning radene under noe annet
  å lese, regnes alt ut. Velg heller å regne en rad for mye enn å spille av en som er feil
  (orkestratorens valg etter Codex-review, se «Rettingsrunde 1» under).
- Objekter som leser celler (`f(x) = A1 x`), regnes alltid som endret, med alt som bygger på dem:
  cellene er ingen foreldre, og verdien kan være den samme selv om svaret er et annet.
- Alt regnes ut som før når formen er endret: et objekt eller en rad er lagt til eller tatt bort,
  et navn er endret, søkeutsnittet er endret, valgene (flate, modus, vist i grafikken) er endret,
  eller teksten i en rad er endret. Unntaket er raden til et fritt punkt eller en glider som selv
  er flyttet: teksten er den `follow_points` skriver, og før og nå er bare tallene i verdien ulike
  (`P = (1, 2)` blir `P = (1.5, 2)`, `PointRow` og `number_form`; navn, indekser, eksponenter og
  regning i verdien gir full utregning, rettingsrunde 2). Da kommer kopien
  av objektene og sporene i tillegg: første skjerm og lagring etter inntastingen tar 10–20 ms
  mer enn før (tabellen under).
- `name_rows` husker hvilke rader som følger grafikken og følgeobjektene per rad (`Names`), og
  regner bare kildene for rader som er regnet ut på nytt. Begge bygger på tekst og definisjoner,
  ikke på utsnittet; hva som vises (synlig, definert verdi), regnes ved hvert kall. Setningen i
  «Retting av cas_rows» om at `name_rows` ikke huskes, gjelder ikke lenger.
- I debug-bygg (testene og e2e) regnes alt også ut på nytt med en egen CAS-motor uten hukommelse
  og sammenlignes rad for rad med det som er spilt av (`same_as_full`), og grafikkildene sjekkes
  mot en ny utregning. Treff på samme nøkkel (ingenting endret) sjekkes ikke; de er som før.
- `cas_move_to_space` sjekker flyttetilbudet mot en ny utregning av alle radene, ikke mot de
  huskede.

Radene er de samme: låsetesten `setika-api/tests/it/cas_rows_unchanged.rs` har fått ni tilfeller som logger
radene etter hvert steg (flytte punkt, glider, endret rad med `$n` og definisjoner under, angre og
gjøre om, skjule og omdøpe, celler og følger, utsnitt flyttet før en flytting, Codex F1–F3, og
flytting i en lastet fil der objektene har rader). Fasiten for dem er laget med koden før
rettingen (`90e08e01`, i egen byggemappe); de ti tilfellene fra før er uendret.
`a_change_redoes_only_the_rows_it_touches` (`session/tests/cas.rs`) sjekker at en flytting og en
glider regner 3 av 25 rader (feilraden er én), at en endret rad regner alle, og at en endret celle
regner raden som leser den gjennom et objekt.

Stor fil (`bench_dokument`, release, gammel og ny binær annenhver gang, to kjøringer, ms,
median; før / etter; første skjerm og lagringene også fra to kjøringer til):

| Måling | Før | Etter |
|---|---|---|
| flytte ett punkt: motorsteg | 8,3 / 9,0 | 8,2 / 9,5 |
| flytte ett punkt: hel UI-runde | 170 / 186 | 68 / 82 |
| skrive én celle: hel UI-runde | 163 / 180 | 55 / 68 |
| dra ett punkt: hel UI-runde | 169 / 195 | 68 / 83 |
| glidertrekk: hel UI-runde | 149 / 172 | 61 / 74 |
| `cas_rows` rett etter en flytting (`--bytes stor`) | 147 / 135 | 49 / 47 |
| `ui_snapshot` etter en flytting (`--bytes stor`) | 157 / 158 | 65 / 70 |
| samme `ui_snapshot` igjen (`--bytes stor`) | 56 / 53 | 26 / 27 |
| første skjerm | 161 / 160 / 165 / 172 | 171 / 190 / 175 / 189 |
| lagre rett etter åpning | 64 / 64 / 63 / 71 | 40 / 42 / 38 / 46 |
| skrive én CAS-rad (`z = 5`) | 257 / 254 | 245 / 263 |
| lagre etter CAS-raden | 75 / 63 / 64 / 70 | 41 / 42 / 37 / 41 |
| skrive i inntastingsfeltet (`w = 7`) | 25 / 21 | 21 / 23 |
| lagre etter inntastingen | 179 / 178 / 175 / 190 | 191 / 215 / 187 / 212 |
| angre 200 steg | 48 / 55 | 50 / 54 |

Motorsteget er det samme: radene regnes ikke der, men når grensesnittet henter øyeblikksbildet.
Lagring etter en innskriving henger ikke lenger (hang i over 10 min før «Retting av
cas_rows»); den tar 40–215 ms. Etter inntastingen er alt regnet ut på nytt, fordi et nytt objekt
endrer formen. Minne etter åpning: 26 → 42 MiB (topp 53 → 67 MiB): kopien av objektene og sporene (ikke målt hver for seg).
Andre kjøring gikk med last 3–4 fra andre agenter.

Grensesnittet (`e2e:ytelse --runder 3 --scenario drag --scenario cas`, synlig median i ms, motor i
parentes; før med last 1,4–1,8, etter med last 3,7):

| Måling | Før | Etter |
|---|---|---|
| dra punkt (100 objekter): steg | 47,1 (7,9) | 32,6 (2,8) |
| dra punkt: slipp | 31,5 (3,0) | 31,7 (0,9) |
| CAS 300 rader: ny rad | 74,4 (35,5) | 66,3 (26,7) |
| CAS 300 rader: merke rad | 18,9 | 17,1 |

Før-målingen av drasteget var treg: «Retting av cas_rows» målte 33,3 ms for den samme koden.
Drasteget er altså ikke tregere, og motoren i det er 7,9 → 2,8 ms; den synlige gevinsten er
ikke sikker.

Igjen [målt, ikke bygget]: `cas_rows` tar fortsatt ca. 47 ms rett etter en flytting i den store
fila. Ca. 24 ms er fast arbeid per rad også når raden spilles av (navnene over raden, kopier av
radene og sporene, `Groups`), resten er `name_rows` og sammenligningen av objektene. Ny CAS-rad og
nytt objekt regner fortsatt alt (ca. 250 ms i den store fila). Begge står i `docs/gjenstar.md`.

### Rettingsrunde 1 (Codex, 11. desember 2026)

Tre feil der en rad ble spilt av med et foreldet svar, alle gjenskapt som låsetest. Alle tre gir
feil rader på `ddf7f86e` i release-bygg, og F1 stopper debug-kontrollen der [målt]:

- **F1** (`a`, `a := 2`, `1 / ($1 - 2)`, så `a := 3`): motoren ga opp på rad 3 og glemte at den
  slo opp `a`. Rettet: `run` beholder oppslagene ved feil, feilrader regnes alltid på nytt, og en
  endret radtekst gir full utregning.
- **F2** (`A1 = 1`, `f(x) = A1 x`, `Normal(0, 1, f(1), false)`, så `A1 = 2`): `f` har samme
  definisjon og verdi. Rettet: objekter som leser celler, regnes alltid som endret.
- **F3** (`u := (1, 2, 3)`, `"au"` → `au`): flyttetilbudet på rad 1 avhenger av rad 2. Rettet:
  endret radtekst gir full utregning, tilbud står bare på feilrader (som alltid regnes), og
  `cas_move_to_space` sjekker mot en ny utregning.

Andre kjeder sjekket i koden [kode]: glidere, lister og funksjoner med objekter i definisjonen
(barn i `parents()`, regnes som endret); frie navn som senere defineres (nytt objekt, full
utregning); Python-objekter (vanlige objekter); tilfeldige tall (finnes ikke i motoren);
innstillinger, språk og vinkelenhet (i `Stamp`, full utregning); søkeutsnittet (full utregning
når det er endret); utsatte symbolske svar (`derived` i objektet, sammenlignes); celler direkte i
en CAS-rad (alltid på nytt). Ikke sjekket: stil og betinget farge (ikke i radene), `Labeling`.

Tall etter rettingen (`bench_dokument`, gammel og ny binær annenhver gang, to kjøringer, ms,
median, last 2,7–5): flytte ett punkt, hel UI-runde 176 / 176 → 92 / 93 (maks 186–188 når alt
regnes ut, trolig når et fortegn skifter); dra 176 / 183 → 93 / 93; glider 154 / 157 → 63 / 64;
skrive én celle 169 / 169 → 78 / 79; `cas_rows` rett etter en flytting 132 / 131 → 47 / 49.
`e2e:ytelse` (last 2,1–2,4): dra punkt steg 46,8 ms (motor 5,2), ny CAS-rad 74,9 ms (motor 34,4),
som før rettingen av radene (47,1 / 74,4).

### Rettingsrunde 2 (Codex, 11. desember 2026)

- **F4** (`a`, `a := 1 / (k - 2)`, `$1 + 1` med glider `k = 2`, så `k = 3`; det samme med
  `P := (2, 2)` skrevet om til `P := (3, 2)`): rad 3 ser `a` først etter at `$1` er satt inn, og
  motoren regnet bare navn med definisjon som lest. Release spilte av `a + 1`, riktig er `2`.
  Rettet [kode]: motoren logger alle oppslag på tråden mens en rad regnes, også uten definisjon og i
  utregninger som ikke blir svaret (`cas::engine::Seen`), og de frie navnene etter innsetting av
  `$n` leses også. `used` (til «Fra figuren») er som før.
- **F5**: tallunntaket (`shape`) likestilte `A_{1}` og `A_{2}` og slapp gjennom endrede
  eksponenter. Rettet [kode]: unntaket gjelder bare raden til et fritt punkt eller en glider som
  selv er flyttet, teksten må være den `follow_points` skriver, og før og nå må ha samme form med
  bare tall i verdien (`number_form`). Ingen synlig feil rad funnet på `d92fc816`; låst med antall
  rader som regnes (`P := (2^2, 3)` → `P := (2^3, 3)` regnet 2 rader, nå alle).

Rotårsak: hullene ble funnet ett og ett av en reviewer. Differensialtest
(`session/tests/cas_differential.rs`, orkestratorens krav): tilfeldige dokumenter med frie navn,
`:=`, `$n`, `#n`, feil, glider, punkter fra CAS-radene, lister, følger, celler,
funksjoner som leser celler, deloppgaver og numerisk modus, halvparten lagret og lastet inn igjen
(objektene har rader, som i en åpnet fil); tilfeldige steg (flytte punkt, også til negative
tall, glider, celle, skrive, legge til og slette rad, vise, snu, angre og gjøre
om), og en tredjedel av gangene to steg før radene hentes. Etter hvert steg sammenlignes radene
med en full utregning med egen motor og egne grafikknavn, også i release (`cargo nextest run
--release -p setika-api cas_differential`; flere frø med `CAS_DIFF_SEEDS`). 40 frø × 25 steg i
den vanlige kjøringen (6,5 s i debug, under 1 s i release) [målt]. Den fant F4-klassen av seg
selv på koden før rettingen, og fanger F2 når den rettingen slås av [målt]. Slås regelen om
feilrader (F1) av, finner den ingenting så lenge F4-rettingen står (oppslagene dekker det samme;
regelen er beholdt som ekstra vern); med begge av finner den feilen [målt]. Etter rettingen,
med den siste generatoren: 6 300 frø, ca. 96 000 sammenligninger i release, ingen avvik; 85 % av
dem regnet bare noen av radene, og 29 % prøvde tallunntaket (en radtekst skrevet om, ikke alt
regnet) [målt]. Ikke med i testen: rommet og 3D-punkter, draing innen én gest, valgene,
omdøping og skjuling.

`with_functions` (vinkelsvar med funksjoner satt inn) slår også opp i definisjonene utenom
`evaluate_tracked`; de oppslagene logges også [kode].

Tall (`bench_dokument`, runde 1 og runde 2 annenhver gang, to kjøringer, last 1,6–2,6, ms,
median): flytte ett punkt 90 / 91 → 91 / 92, maks 184–185 → 98–99 (fortegnsskifte gir ikke
lenger full utregning, låst i `only_the_numbers_of_a_moved_point_may_change_without_a_full_evaluation`);
dra 92 / 92 → 91 / 92; glider 63 / 63 → 63 / 63; skrive én celle 76 / 77 → 77 / 78. `cas_rows`
rett etter en flytting er ikke målt på nytt. `e2e:ytelse` etter flettingen av `main`: dra punkt
steg 16,9 ms (motor 4,5), ny CAS-rad 63,6 ms (motor 34,4).

## Dra-steget i hovedtråden (11. desember 2026)

Grenen `t3/drag-step-main-thread`. Bare `ui/src/` er endret; kommandoene, DTO-ene og motoren er
som før, og hvert steg gir fortsatt `move_point`, `ui_snapshot` og `draw_list`
(`e2e/ytelse.test.mjs`).

### Hvor de 33 ms gikk [målt]

Spor (`--profil --spor`) av «dra punkt (100 objekter): steg» før rettingen, regnet fra når
`pointermove` kjøres:

| Fra | Til | ms |
|---|---|---|
| inndataens tidsstempel | Chromium leverer `pointermove` ved starten av neste bilde | ca. 15,6 |
| `pointermove` | svar på `move_point` | 1,5 |
| | svar på `ui_snapshot` (motor ca. 4) | 5,6 |
| | Solid tar imot bildet (`flush`), med en tvungen layout i `components/common/Clip.tsx` | 5,1 + 0,4 |
| | svar på `draw_list`, tegningen på lerretet | 0,9 + 0,3 |
| ferdig tegnet (13,9) | neste bilde | ca. 3,5 |

Den største posten er ikke grensesnittets kode: Chromium holder `pointermove` tilbake til starten
av neste bilde. Målingen gir inndataen rett etter et bilde, så ventetiden er nesten
et helt bilde. Et lite Playwright-skript (ikke i repoet) bekreftet det: i hodeløs Chromium kom
`pointermove` 12–18 ms etter tidsstempelet og `pointerrawupdate` 0–0,2 ms etter; i WebKit kom
`pointermove` 0–2 ms etter, og `pointerrawupdate` finnes ikke. Ingen tidtaker eller
`requestAnimationFrame` i grensesnittet la til et bilde. Av kandidatene i oppdraget stemte
avstemmingen av `objects` og effektene per rad: hvert øyeblikksbilde var nye objekter, så alle 100
CAS-radene ble regnet ut på nytt (CPU-profil: 3,7 ms per steg i `flush`, mest KaTeX, radene og
Solid selv). Regnearket var ikke med i profilen, og tegningen tok 0,5 ms.

### Rettingen

1. **`pointerrawupdate`** (`ui/src/graphics/pointer.ts`, `components/view/GraphicsView.tsx`): draing som sendes
   til motoren (punkt, objekt, gliderknott, gliderfelt), følger `pointerrawupdate` der den finnes,
   og steget sendes straks. `pointermove` som kommer etterpå med samme sted, sender ingenting nytt.
   Panorering, klyp og pekerstedet følger `pointermove` som før. WKWebView har ikke hendelsen
   [målt i `e2e:app`: `"onpointerrawupdate" in window` er `false`], så Mac-appen bruker
   `pointermove` som før; der leverer WebKit den uten å vente på bildet [målt i Playwright-WebKit,
   ikke i appen]. WebView2 er Chromium, men er ikke målt.
2. **Tegnelisten samtidig med øyeblikksbildet** (`state/snapshot.ts`, `graphics/content.ts`): tegnelistene
   følger `drawRevision`. Når noe bare flyttes (draing, animasjon), øker den før `ui_snapshot`
   sendes, så `draw_list` går rett etter, mens grensesnittet tar imot bildet. Motoren svarer i
   rekkefølge, så listen gjelder samme innhold. Ved andre hentinger (der flaten eller dokumentet kan
   byttes) øker den etter bildet, som før.
3. **Uendrede elementer beholdes** (`state/snapshot.ts`, `kept`): objekter, CAS-rader, oppgavelisten og
   deloppgavene som har samme innhold som i forrige bilde, beholder referansen, så signalene ikke
   varsler om dem. Under draing regnes da bare de endrede radene ut på nytt.
4. **`components/common/Clip.tsx`** måler ikke lenger med en gang etter en endring (det tvang fram layout); en
   `ResizeObserver` melder de nye elementene etter layout i samme bilde. Det ga ingen målbar
   forskjell alene (se slipp under).

Steg for steg, «dra punkt: steg», 2–3 runder × 12 steg, median / p95 (ms): før 33,2 / 34,5; med 1:
32,0, men 7 av 24 steg på ett bilde (17 ms); med 1 og 2: 16,7 / 31,5; med 1–4: 17,0 / 18,4.
`flush` per steg 3,7 → 1,9 ms (CPU-profil), og kjeden er ferdig ca. 10 ms etter inndataen mot 14
før.

### Før / etter [målt]

`e2e:ytelse --gammel <main 90e08e01> --runder 5 --steg 12 --scenario drag --scenario glider
--scenario celle --scenario rulle --scenario cas`, begge minifisert, annenhver gang, lastsnitt
1,7–2,8. Synlig median / p95 / maks i ms; skript er CPU i JavaScript per steg.

| Måling | Før | Etter | Motor før / etter | Skript før / etter |
|---|---|---|---|---|
| dra punkt (100 objekter): steg | 48,5 / 50,1 / 50,9 | **17,0** / 30,5 / 32,7 | 8,3 / 7,0 | 6,0 / 2,5 |
| dra punkt: trykk | 7,0 / 14,7 / 14,7 | 5,6 / 16,0 / 16,0 | | 0,8 / 0,8 |
| dra punkt: slipp | 31,1 / 32,5 / 32,5 | 32,1 / 32,7 / 32,7 | 3,2 / 3,0 | 4,6 / 3,1 |
| glidertrekk: steg | 31,3 / 33,9 / 47,2 | **15,8** / 17,3 / 18,1 | 8,7 / 6,3 | 1,6 / 1,2 |
| glidertrekk: slipp | 31,1 / 32,0 / 32,0 | 32,8 / 33,5 / 33,5 | 1,2 / 1,0 | 2,7 / 2,1 |
| skrive én celle | 32,9 / 35,2 / 48,0 | 33,5 / 35,0 / 49,3 | 2,9 / 2,9 | 7,0 / 7,0 |
| rulle i regnearket | 15,8 / 86,3 / 87,1 | 15,8 / 77,6 / 88,0 | | 0,4 / 0,4 |
| CAS 300 rader: ny rad | 75,0 / 76,9 / 77,5 | 64,8 / 75,3 / 75,6 | 36,3 / 36,2 | 15,0 / 7,6 |
| CAS 300 rader: merke rad | 18,8 / 20,0 / 20,4 | 19,4 / 20,1 / 20,5 | | 3,6 / 3,5 |

Hovedtallet er **33 → 17 ms** (to bilder → ett): 33 ms er utgangspunktet i oppdraget og i
profilmålingen over. I denne kjøringen, med mer last, trengte før-utgaven tre bilder (48,5 ms). Glidertrekket går gjennom samme vei (gliderknotten i grafikkfeltet) og fikk samme
gevinst. Antall kall og bytes er uendret i alle målingene.

**Median under 16 ms er ikke noe arbeid kan sikre i denne målingen**, uansett kontrakt: inndataen
kommer rett etter et bilde, og alt som trenger et svar fra motoren, kan tidligst vises i neste
bilde. Når steget vises der, leser medianen 15,8–17,1 ms etter fasen mot bildet, ikke etter
arbeidet (glidertrekk 15,8 og drasteg 16,7–17,1 i ulike kjøringer; «rulle», uten kall, 15,8). Etter rettingen lander
drasteget i det første mulige bildet i 92–100 % av stegene (56 av 60, 33 av 36, 35 av 36 og 36 av
36 i fire kjøringer; før: 0 av 60). K1 (objektene
som endringer) ville spart bytes og sammenligningen i `kept`, ikke et bilde. Rettingen av
`cas_rows` i motoren (en annen gren) gir mer margin: `ui_snapshot` er ca. 4–5 av de 10 ms.

**Slipp** er 1–1,7 ms senere i median, også med 12 runder (dra 31,4 → 32,6, glider 30,9 → 32,6),
men i samme bilde (to bilder i begge), med lik tid i hovedtråden og mindre CPU i skript. Sporet av
et glider-slipp i begge utgavene viser samme kall og samme arbeid i grensesnittet (ca. 2 ms fra
første til siste svar). Svaret på første kall og en tidtaker med 0 ms satt ved `pointerup` leveres
begge først like etter neste bilde (17,4 og 15,2 ms), med hovedtråden ledig imellom: Chromium
holder dem til bildet etter `pointerup`. «Transport» for slipp (15–18 ms) er derfor ventetid til
bildet, ikke testserveren, og forskjellen i median er fasen mot bildet, ikke mer arbeid [målt i
sporet].
«Skrive én celle» (+0,6 ms, lik CPU) og «merke rad» (+0,6) er innenfor samme støy.

Ikke verifisert: tiden i den ekte appen (WKWebView og WebView2); målingen er Chromium over HTTP.
At svaret på `draw_list` kommer etter øyeblikksbildet, er bare sjekket over HTTP med ett kall om
gangen. Hva `kept` koster i den store fila (dyp sammenligning av ca. 3,7 MB per steg) er ikke
målt; den fila åpnes ikke i `e2e:ytelse`.

## Retting av cas_rows (11. desember 2026)

Retter flaskehals 1–3 under (grenen `t3/optimize-cas-rows`). Radene som sendes til grensesnittet
er de samme som før: `crates/setika-api/tests/it/cas_rows_unchanged.rs` låser svarene og radene
(plan og rom) for mangekanter, skjæringer, like kall, merker og R-a, avvist omskriving, flyttet
utsnitt, grafikkvalg, lastet fil, referanser og rommet mot `tests/data/cas_rows_golden.json`,
laget med koden før rettingen. Formatet, angreloggen og DTO-ene er ikke endret.

Årsaker [kode], funnet med `sample` på `bench_dokument --skala`:

- `companions` gikk gjennom alle objekter og alle rader for hvert kall, og ble kalt for hver rad
  fra `Locals::start`, `compute`, `removal` og `give_rows`. Nå bygges ett oppslag (`Groups` i
  `cas/rows/groups.rs`: hjørner per foreldre, like kall per kommando, sider per mangekant) én gang per
  gjennomgang.
- `name_rows` kalte `follows_text` → `graphics_source` → `Locals::start` for hver rad. Nå regnes
  grafikkilden for alle radene i én gjennomgang (`graphics_sources`), og bare når en rad viser
  noe.
- Hver radtolking bygde konstruksjonens tolkekontekst på nytt (`Construction::parse_context`). Nå
  bygges den én gang per gjennomgang, og radenes lokale navn legges i et lag over den
  (`ParseContext::over`, `Locals::context`). `wanted_sliders` bruker samme lag
  (`Construction::parse_over`).

Ikke endret (forslag fra rådgiveren, ikke brukerens valg): `name_rows` huskes fortsatt ikke
sammen med radene, fordi svaret avhenger av utsnittet; `Host::snapshot` regner fortsatt radene før
den sammenligner (`snapshot.rs`). `withdraw`, `set_shown`, `sync_where` og `session/rows.rs`
bygger fortsatt oppslaget én gang per kall til `companions`. `sync_where` (etter en endret rad med
`$n` eller vist grafikk) kaller `locals_before`, `graphics_source` og `companions` for hver rad
som berøres, og vokser derfor fortsatt med kvadratet av antall slike rader; det måles ikke av
`--skala` [kode, ikke målt].

Skalering (`bench_dokument -- --skala`, ms, før / etter):

| Objekter | åpne | `cas_rows` | `ui_snapshot` | Øyeblikksbilde |
|---|---|---|---|---|
| 50 blandet | 25,6 / 24,5 | 33,1 / 3,3 | 25,3 / 0,7 | 35 kB |
| 100 blandet | 17,7 / 21,6 | 136,5 / 3,5 | 126,9 / 1,1 | 73 kB |
| 200 blandet | 20,2 / 18,8 | 845 / 6,2 | 823 / 2,0 | 147 kB |
| 500 blandet | 38,7 / 22,6 | 12 504 / 14,3 | 12 258 / 5,1 | 359 kB |
| 1000 blandet | 116 / 30,4 | 111 517 / 29,4 | 122 346 / 10,3 | 743 kB |
| 2000 blandet | – / 43,6 | – / 58,3 | – / 20,9 | 1471 kB |
| 5000 blandet | – / 87,3 | – / 148,6 | – / 54,0 | 3701 kB |
| 1000 punkter | 28,2 / 28,4 | 78 205 / 24,6 | 77 813 / 8,0 | 659 kB |

`cas_rows` vokser nå lineært (ca. 0,03 ms per objekt). 1000-målingene før gikk samtidig med bygg.

Stor fil (5000 objekter, 10 000 celler, `bench_dokument` uten argumenter, to kjøringer), etter:
åpne 91–96 ms (før 6,1–6,6 s), første skjerm 177–196 ms (før ikke innen 90 s), minne 26 MiB
(topp 53 MiB). Lagre rett etter åpning tar 70–76 ms; lagring etter en innskriving, som hang i over
10 min før, er ikke målt på nytt. Flytte ett punkt: motorsteg 9–10 ms i median, hel UI-runde
157–184 ms. At `objects` (1,75 MB per runde) var det meste, stemmer ikke: `objects` tar 15 ms og
`cas_rows` 135 ms rett etter en endring (se «Datamengden mellom motor og grensesnitt»). Angre
200 steg: 49–50 ms.

Grensesnittet (`e2e:ytelse --runder 3 --scenario drag --scenario cas --scenario dokument
--scenario apne`, synlig median i ms, før / etter; motor i parentes):

| Måling | Før | Etter |
|---|---|---|
| dra punkt (100 objekter): steg | 182 (147) | 33,3 (4,0) |
| dra punkt: slipp | 168 (140) | 32,5 (2,9) |
| CAS 300 rader: ny rad | 2722 (2660) | 102 (42) |
| bytte dokument: middels til CAS-fil | 1484 (1345) | 267 (88) |
| bytte dokument: CAS-fil til middels | 1565 (1482) | 149 (56) |
| åpne middels fil | 399 (331) | 130 (41) |
| åpne regneark | 215 (182) | 80 (36) |

Én runde av før-målingen gikk samtidig med en annen måling. Hele kjøringen tok 356 s før og 96 s
etter.

Igjen etter rettingen [målt]: ny CAS-rad i dokumentet med 300 rader sendte fortsatt ca. 3,9 MB, og
bytte til CAS-fila ca. 14,6 MB. Det var punktene i grafene; se «Datamengden mellom motor og
grensesnitt».

## Resultater (11. desember 2026)

Målt etter stack-oppdateringen: «gammel» er `ed7e5753` (Solid 1.9, Vite 7, TypeScript 5, Rust
før oppdateringen), «ny» er `main` (`683d7e6f`). Gammel og ny ble kjørt annenhver gang på samme
maskin, uten andre tunge jobber (lastsnitt 1,1–2,6). I grensesnittet kjørte begge mot samme
testserver (`main`, `--release`); motoren gammel mot ny er målt med benkene.

**Konklusjon:** motoren er like rask i begge. I grensesnittet er én ting tregere: **oppstart til
første skjerm tar 74 ms mot 60 ms (+15 ms, +25 %)**, stabilt over 40 målinger. Ellers er
veggklokketiden lik. Å skrive én celle bruker ca. 15 % mer CPU i JavaScript (ca. 2,7 ms per
steg, Solid 2), men det synes ikke i veggklokketiden. Det som er tregt ellers, var like tregt i
`ed7e5753`.

### Grensesnittet (ms, 5 runder × 12 steg, `e2e:ytelse`)

Synlig er median / p95 / maks. Motor, transport og hovedtråd er median per steg (hovedtråd er
tiden utenfor kallene, se «Slik måler du»). Skript er CPU-tid i JavaScript per steg fra CDP
(`ScriptDuration`), gammel / ny. Oppstart, åpne og bytte er målt på nytt etter at
`set_view_state` ble tatt ut av «synlig»; oppstart og dra punkt er målt med 20 runder.

| Måling | Synlig gammel | Synlig ny | Motor | Transport | Hovedtråd | Skript g / n | kB | Kall | Ferdig |
|---|---|---|---|---|---|---|---|---|---|
| **oppstart til første skjerm** (n = 40) | **59,5 / 63,3 / 65,0** | **74,3 / 76,2 / 78,3** | 0,4 | 22 | 37 / 51 | | 21–25 | 12–13 | 676 |
| åpne middels fil | 379 / 383 / 383 | 382 / 383 / 383 | 307 | 25 / 30 | 43 | 3,9 / 31 | 170–188 | 12–13 | 982 |
| åpne regneark | 214 / 215 / 215 | 215 / 215 / 215 | 176 | 8 | 30 | 2,0 / 8,7 | 67 | 11 | 814 |
| dra punkt: trykk (n = 20) | 7,5 / 13,8 / 16,1 | 6,4 / 15,3 / 16,2 | | | 7 | 0,8 / 0,8 | | 0 | 7 |
| dra punkt (100 objekter): steg | 182 / 184 / 185 | 182 / 184 / 185 | 145 | 3,3 | 33 | 0,3 / 4,0 | 91 | 3 | 182 |
| dra punkt: slipp | 166 / 167 / 168 | 166 / 167 / 168 | 138 | 18 | 10 | 1,7 / 3,6 | 55 | 3 | 766 |
| glidertrekk (1000 celler endres): steg | 32,0 / 47,1 / 49,2 | 31,4 / 47,7 / 48,1 | 9 | 4,3 | 19 | 0,5 / 1,7 | 5,6 | 3 | 32 |
| skrive én celle | 33,1 / 35,4 / 48,0 | 32,9 / 34,8 / 49,6 | 3 | 20 | 10 | 3,9 / 7,5 | 72 | 8 | 631 |
| rulle i regnearket | 16,0 / 101 / 104 | 15,7 / 76 / 87 | | | 16 | 0,6 / 0,5 | | 0 | 16 |
| CAS 300 rader: ny rad | 2393 / 2508 / 2541 | 2409 / 2655 / 2813 | 2340 | 24 | 31 | 2,2 / 22 | 3866 | 4 | 2970 |
| CAS 300 rader: merke rad | 29,0 / 31,8 / 32,7 | 28,7 / 31,3 / 32,6 | | | 29 | 8,3 / 8,8 | | 0 | 29 |
| bytte oppgave: til middels | 334 / 348 / 348 | 333 / 350 / 350 | 276 | 10 / 14 | 48 | 2,1 / 18 | 183 | 9 | 935 |
| bytte oppgave: til tom | 48,5 / 51,0 / 65,4 | 48,9 / 65,8 / 67,0 | 0,6 | 9 | 39 | 2,2 / 8,3 | 20 | 9 | 649 |
| bytte dokument: middels til CAS-fil | 1375 / 1435 / 1435 | 1364 / 1377 / 1377 | 1240 | 27 / 35 | 97 / 92 | 3,5 / 73 | 7356 | 9 | 3020 |
| bytte dokument: CAS-fil til middels | 1419 / 1482 / 1482 | 1415 / 1416 / 1416 | 1334 | 27 | 58 / 50 | 2,5 / 37 | 3800 | 12–13 | 2020 |

Oppstart: hovedtråden (tiden utenfor kallene) er 37 ms gammel og 51 ms ny; kallene koster det
samme. Hovedbunten er 1052 kB mot 981 kB, og ny utgave har i tillegg en egen
`rolldown-runtime`-bit (Vite 8). Hva de 15 ms går til, er ikke profilert; skriptet profilerer
ikke oppstarten.

Skript-tiden fra CDP er 2–20 ganger høyere i ny utgave, men CPU-profilene (`--profil`, én runde)
viser nesten samme samlede tid i JavaScript: åpne 72 / 71 ms, CAS ny rad 370 / 343, bytte dokument
653 / 648, dra 53 / 48, bytte oppgave 187 / 202, skrive celle 104 / 120 (Solid 2 bruker ca. 2,7 ms
mer per celle, `core.js:950` og `:122` mot `solid.js:632` og `:808`). Hvorfor CDP teller så
forskjellig, er ikke avklart.

«CAS 300 rader: ny rad» har høyere p95 og maks i ny utgave (2655 / 2813 mot 2508 / 2541), men
medianen og motortiden er nesten lik; det er ikke målt nok til å skille fra støy.

### Motoren (`bench_interaktiv` og `bench_dokument`, gammel og ny annenhver gang)

`bench_interaktiv` a, b, c, d, f og g ga samme tall i gammel og ny utgave, innenfor 0,01 ms i
median (motorsteg a 1,08 / 1,09, b 0,24, c 2,41, d 0,87, f 1,66, g 0,10–0,30 ms). Scenario e og
siste del av g stopper med `cas.usage` på `Ekstremalpunkt(f, 1, -20, 20)` i begge utgavene.
(Prøvd 2026-12-17: scenario e går nå gjennom, og ingen benk bruker lenger det kallet.)

`bench_dokument`: `Host::new` ca. 0,2 ms, første skjerm av tomt dokument ca. 0,1 ms, lese og pakke
ut den store filen ca. 9 ms. Å åpne den store filen (5000 objekter, 10 000 celler) tar 6,1–6,6 s i
begge utgavene (49 ms 3. desember). Første skjerm etter åpning kommer ikke innen 90 s, så tallene
fra 3. desember for stor fil kan ikke gjentas med dagens kode.

Skalering i `main` (`bench_dokument -- --skala`, ms):

| Objekter | `cas_rows` (blandet) | `cas_rows` (bare punkter) | `objects` | Øyeblikksbilde |
|---|---|---|---|---|
| 50 | 28 | | 0,1 | 35 kB |
| 100 | 137 | | | 72 kB |
| 200 | 850 | | | 143 kB |
| 250 | 1 638 | 1 405 | | |
| 500 | 12 884 | | | |
| 1000 | 117 322 | 76 680 | 2,9 | 732 kB |

`ui_snapshot` koster det samme som `cas_rows`. Åpning tar 17–120 ms og `draw_list` under 1 ms i
alle størrelsene. Kostnaden vokser omtrent med kuben av antall objekter.

### Flaskehalser (alle fantes i `ed7e5753`, ingen er regresjoner fra stack-oppdateringen)

Tall er gammel / ny der begge er målt. Punkt 1 og 3 er rettet, og punkt 2 i hovedsak (102 ms); se
«Retting av cas_rows» over.

1. **`cas_rows` vokser med kuben av antall objekter** og regnes ved hver endring og ved hver
   henting av øyeblikksbildet. Dra punkt i 100 objekter: 182 / 182 ms per steg, 145 ms av det i
   motoren; 1000 objekter: 117 s (bare `main`). [målt] Årsak [kode]: `name_rows` regnes utenfor minnet i `rows_of`
   (`crates/setika-api/src/session/rows.rs:38`); for hver rad kaller den `follows_text`
   (`cas_rows.rs:2033`, før delingen i `cas/rows/`) → `graphics_source` (`:1929`) → `Locals::start` (`:104`), som kaller
   `companions` (`:2103`) for hver rad. `companions` går gjennom alle objekter, søker gjennom alle
   rader for hvert objekt og tolker definisjonen av hvert objekt. I tillegg regner
   `Host::snapshot` ut radene før den sammenligner med det grensesnittet alt har
   (`snapshot.rs:51`). Kom inn med `d446e169` (9. desember) og `70944754` (10. desember).
   Forslag: lag `Locals` én gang per kall, slå opp radenes grafikk i et `HashSet`, tolk hver rad
   én gang, husk `name_rows` sammen med resten av radene, og sjekk stempelet før radene regnes.
2. **Ny CAS-rad i et dokument med 300 rader tar 2,4 s** (2393 / 2409 ms; `cas_eval` ca. 1,1 s og
   `ui_snapshot` ca. 1,0 s), og hver endring sender 3,6 MB tegneliste. [målt] Årsak [kode]: `cas_eval` tolker alle
   radene på nytt (`locals_before`, `cas_rows.rs:657`, nå i `cas/rows/`), og samme kjede som i punkt 1. Forslag:
   som punkt 1. Tegnelisten var punktene i grafene; rettet, se «Datamengden mellom motor og
   grensesnitt».
3. **En fil med 5000 objekter tar 6,3 s å åpne og kommer ikke til første skjerm** (åpning 6,1–6,6
   s i begge utgavene). [målt] Årsak
   [kode]: `companions` og `definition_expr` under lasting (kvadratisk), og deretter punkt 1. Å
   lagre etter en endring i en slik fil hang i over 10 min i `bench_dokument --skriv` (ikke
   undersøkt nærmere). Forslag: som punkt 1.
4. **Doble kall ved åpning og bytte.** Rettet, se «Retting av doble hentinger» under. [målt] Åpne og bytte oppgave henter `ui_snapshot` to ganger
   (75 og 38 kB, ca. 130 ms hver, fordi den andre også regner radene, se punkt 1); bytte oppgave
   til middels tar 334 / 333 ms, 276 ms av det i motoren. Bytte dokument med en CAS-fil henter
   `ui_snapshot` to ganger à ca. 1 s og `draw_list` fire ganger à 3,5 MB (1375 / 1364 ms). Å åpne
   den middels fila gir ca. 100 kall til `a11y_speech`. Årsak [kode]: to veier ber hver om en ny
   henting: `switching` i `ui/src/document/tasks.ts:75` (`refresh()` etter `loadView`) og flatebyttet i
   `ui/src/state/layout.ts:188` (`change(set_surface)`, som også kaller `refresh`). `refresh`
   (`ui/src/state/snapshot.ts`) slår sammen kall som kommer mens en henting pågår, men til én ny
   henting, ikke ingen. Hver henting ber om to `draw_list`, derav fire (hvorfor to, er ikke sporet). Kilden
   til de mange `a11y_speech`-kallene er ikke sporet. Forslag: én henting per bytte (vent på
   flatebyttet før `refresh`, eller hopp over hentingen når ingenting er endret siden forrige), og
   `a11y_speech` samlet i ett kall.
5. **Tvungen layout i CAS-lista ved bytte.** Rettet i `Formula`, se «Oppstart og layout i
   CAS-lista» under; årsaken var formler som ble satt på nytt, ikke `Clip`. [målt] Bytte dokument til CAS-fila bruker ca. 24 ms i
   layout per bytte (CDP). I CPU-profilen (én runde, fire bytter) står lesingen av `scrollWidth`
   for 189 ms i gammel utgave og `components/common/Clip.tsx:10` for 90 ms i ny (og `getPropertyValue` 90 ms, kalleren
   ikke sporet), altså ca. 20–50 ms per bytte. Årsak [kode]: `ui/src/components/common/Clip.tsx:10` leser
   `scrollWidth` for hver rad. Forslag: mål `Clip` med `ResizeObserver`. Fan-ut i regnearket (hver
   celle leser `view.cellAt` og `view.area()`, `components/sheet/SheetGrid.tsx:135-150`, `HUGE_FAN_OUT` i
   `SheetPanel`) koster høyst 1–3 ms per steg [målt]: skrive én celle 33,1 / 32,9 ms, rulle
   16,0 / 15,7 ms i median.

**Regresjon fra stack-oppdateringen:** oppstart til første skjerm, 59,5 / 74,3 ms [målt]. Årsak
ikke funnet; kandidater er større bunt (+71 kB) og oppstarten i Solid 2 [ikke verifisert].
Forslag: profiler `reload` med CDP i begge utgavene. Målt på nytt: forskjellen er borte, se
«Oppstart og layout i CAS-lista».

`objects` sendes nå i `ui_snapshot` ved hver endring, ca. 0,73 kB per objekt; for 5000 objekter
gir det rundt 3,6 MB (regnet ut). Etter rettingen av `cas_rows` er det målt: øyeblikksbildet for
5000 objekter er 3,7 MB, og `objects` alene 1,75 MB per UI-runde.

## Retting av doble hentinger (11. desember 2026)

Flaskehals 4 over. «Gammel» er `dcf2103c` (før rettingen), «ny» er grenen
`t3/dedupe-view-load-requests`; begge mot samme testserver, annenhver gang, 3 runder (oppstart 8
runder, målt etter at grafikken også venter på første henting ved oppstart; den endringen rører
ikke de andre målingene). Synlig er median / p95 / maks i ms. Kallene er median per steg over alle kallene, også
opplesningen etter «synlig» (andre tabell i `sammendrag.txt`).

| Måling | Synlig gammel | Synlig ny | Motor g / n | `ui_snapshot` g / n | `draw_list` g / n | `a11y_speech` g / n | Alle kall g / n | kB g / n | Ferdig g / n |
|---|---|---|---|---|---|---|---|---|---|
| oppstart til første skjerm (n = 16) | 54,7 / 57,2 / 77,0 | 55,1 / 57,3 / 59,1 | 0,5 / 0,3 | 2 / 2 | 5 / 2 | 0 / 0 | 15 / 12 | 25,6 / 12,2 | 656 / 655 |
| åpne middels fil | 384 / 396 / 396 | 282 / 366 / 366 | 313 / 191 | 3 / 1 | 4 / 1 | 90 / 1 | 104 / 11 | 191 / 113 | 984 / 868 |
| åpne regneark | 214 / 215 / 215 | 83 / 99 / 99 | 174 / 36 | 3 / 1 | 3 / 1 | 1 / 1 | 14 / 11 | 67 / 7,1 | 815 / 683 |
| bytte oppgave: til middels | 347 / 351 / 352 | 216 / 315 / 319 | 283 / 151 | 2 / 1 | 4 / 1 | 0 / 0 | 12 / 8 | 201 / 110 | 948 / 816 |
| bytte oppgave: til tom | 49,7 / 50,9 / 66,1 | 49,3 / 51,0 / 51,4 | 0,3 / 0,2 | 2 / 1 | 3 / 1 | 0 / 0 | 11 / 8 | 15,7 / 6,4 | 650 / 649 |
| bytte dokument: middels til CAS-fil | 1471 / 1606 / 1606 | 1289 / 1609 / 1609 | 1336 / 1154 | 3 / 1 | 5 / 1 | 300 / 1 første gang | 18 / 12 | 14 671 / 3809 | 3181 / 1901 |
| bytte dokument: CAS-fil til middels | 1515 / 1835 / 1835 | 265 / 267 / 267 | 1430 / 180 | 3 / 1 | 4 / 1 | 0 / 0 | 14 / 10 | 3811 / 110 | 2116 / 863 |

`a11y_speech` for CAS-fila: 300 kall med ett uttrykk hver første gang den vises, mot ett kall med
300 uttrykk; ved senere bytter kommer opplesningen fra minnet i begge utgavene. Spredningen i «til
middels» (p95 315 ms) er motortiden i det ene `ui_snapshot` (135–259 ms), ikke flere kall.

Hva som var galt [kode, sporet med utsnittet i `draw_list` i `commands`]:

- **To hentinger per bytte.** `loadView` → `restoreLayout`/`showDefaultApp` → `setApp` →
  `syncSurface` sendte `set_surface` og hentet så selv, uten at noen ventet, og den som lastet
  (`document/tasks.ts`, `files.ts`, `RecoveryDialog`, `PythonSendDialog`), hentet i tillegg. Nå samler
  `restoringSurface` (`ui/src/state/layout.ts`) flatebyttene under `loadView`, og `loadView` henter én
  gang når de er utført; den som kaller, henter ikke selv. Et flatebytte som feiler, rettes opp
  etterpå som før (`confirmSurface`).
- **Et øyeblikksbilde bare for å lese `dirty`.** Før «Åpne» hentet `replacing` (`ui/src/document/files.ts`)
  hele øyeblikksbildet av dokumentet som forlates, for å spørre om lagring; for CAS-fila ca. 1 s
  (`cas_rows`, flaskehals 1). Nå holder `document_state`, og innholdet hentes bare hvis
  sendingen av det halvskrevne endret noe som ikke vises.
- **Tegnelister for det gamle innholdet.** Mens `loadView` satte innstillinger, kamera og
  lagret utsnitt, ba den gamle grafikkvisningen om tegnelister (to like), før arbeidsflaten ble
  bygget på nytt og ba om sin egen. Nå venter grafikken fra `loadView` starter til innholdet er
  hentet (`drawingHeld` i `ui/src/state/held.ts`, også ved oppstart til første henting), og samme
  innhold og utsnitt bes ikke om to ganger (`ui/src/graphics/content.ts`).
- **Ett `a11y_speech`-kall per formel.** Hver formel hadde sin egen tidtaker på 150 ms, og hver
  tidtaker sendte sitt eget kall, så samlingen i `flush` fikk aldri mer enn ett uttrykk. Nå
  samler én felles tidtaker alt som ber om opplesning innen 150 ms (`requestSpeech` i
  `ui/src/shared/a11y.ts`). Ingen endring i kontrakten. Forskjell: før ble et uttrykk sendt 150 ms
  etter sin egen siste endring, nå 150 ms etter første forespørsel i vinduet. Uttrykk i
  bevegelse venter fortsatt til de står stille (`inMotion`), og ingen `Formula` får tekst som
  endres per tastetrykk [kode, sjekket i kallstedene].

Igjen [målt]: oppstart henter fortsatt to `ui_snapshot` (ett for første skjerm, ett etter at
dokumentets oppsett er lest); begge er små. Bytte til CAS-fila henter `a11y_view` to ganger
(ikke sporet). Bytte til CAS-fila tok her fortsatt ca. 1,3 s; det var det ene `ui_snapshot` med
`cas_rows` (flaskehals 1) og tegnelisten på 3,6 MB (flaskehals 2). Med begge rettet tar det 189
ms og 267 kB (se «Datamengden mellom motor og grensesnitt»).

`e2e/ytelse.test.mjs` («henter innholdet og tegnelisten én gang når dokument og oppgave byttes»)
låser én `ui_snapshot`, én `draw_list` og høyst ett `a11y_speech` for åpne og bytte oppgave.

## Oppstart og layout i CAS-lista (11. desember 2026)

Regresjonen ved oppstart og flaskehals 5 over. Grenen `t3/startup-cas-layout`.

**Oppstart: ingen regresjon igjen** [målt]. `ed7e5753` (Solid 1.9, Vite 7) mot `main`
(`e76bb532`), samme testserver, annenhver gang, 15 runder (n = 30): synlig median / p95 55,3 / 73,0
mot 55,5 / 63,4 ms i første kjøring og 57,8 / 60,4 mot 55,6 / 75,6 ms i andre; hovedtråden 33,5 /
35,7 og 35,9 / 36,7 ms. Forskjellen i median er under 3 ms begge ganger, så det er ikke profilert
videre. Lastsnittet var ca. 12 i første og ca. 6 i andre kjøring (andre agenter bygget), så p95 er
støyete. Hva som tok bort de 15 ms fra «Resultater» er ikke sporet; de var alt borte i `dcf2103c`
(54,7 ms, «Retting av doble hentinger»), så rettingen av hentingene forklarer det ikke. «Synlig» for
oppstart regnes fra navigeringen startet (siden er ny, så `t0` er 0), altså med lasting og kjøring
av buntene [kode]. `--profil` profilerer nå også oppstarten (den tredje), men CPU-tallene fra
`Performance.getMetrics` følger ikke med over `reload` og står ikke for oppstart.

**Layout i CAS-lista: årsaken var `Formula`, ikke `Clip`.** Sporet (`--spor`, ny i
`e2e:ytelse`, kategorien `devtools.timeline` med stakk) viste per bytte til CAS-fila to fulle,
tvungne layoutomganger [målt]:

1. `painter` i `ui/src/canvas/render.ts:49` (grafikken tegner etter at radene er bygget):
   `getComputedStyle(canvas).getPropertyValue("--font-mono")` tvinger stil (ca. 8 ms) og layout
   av hele siden (ca. 15 ms, 17 525 av 17 607 objekter). Dette er kalleren av `getPropertyValue`
   i CPU-profilen. At det blir layout og ikke bare stil, kommer trolig av at lerretet ligger i
   `.graphics { container-type: inline-size }` [ikke verifisert].
2. `check` i `Clip` (`ui/src/components/common/Clip.tsx:10`), kalt fra `MutationObserver`: ca. 4 ms stil
   og 11 ms layout (10 359 objekter skitne). Bare én omgang per bytte, ikke én per rad: de andre
   299 lesingene treffer en ren layout.

Mellom de to ble alle formlene satt på nytt [kode]: `useSpeech` (`ui/src/shared/a11y.ts`) setter den
opplest etiketten i en effekt etter første tegning, også når den ligger i minnet, og `html` i
`ui/src/components/common/Formula.tsx` avhang av etiketten (for `aria-hidden` på `<math>`). Hver formel
kjørte derfor KaTeX og byttet `innerHTML` to ganger, og hele CAS-lista måtte legges ut på nytt.
Rettingen: MathML-en lages uten etiketten, og en effekt setter eller fjerner bare `aria-hidden`
på `<math>` (inne i KaTeX sitt `span.katex`). Det som vises og leses opp er det samme;
`e2e/a11y.test.mjs` sjekker at MathML under en etikett er `aria-hidden`, og feiler uten
rettingen. Tallene under er målt med `f7acd2cd`; `0f2d825d` flytter bare attributtet fra
`span.katex` til `<math>`.

`Clip` er ikke endret. Etter rettingen koster den tvungne layouten i `check` 0,5 ms over 6 bytter
(sporet), så en `ResizeObserver` ville ikke gitt noe å måle. Den tvungne layouten i `painter` er
igjen, men er nå den eneste fulle layouten per bytte (layouten i bildet etterpå er under 1 ms);
å flytte den ville trolig bare flyttet tiden [ikke verifisert].

Før er `e76bb532`, etter er grenen; samme testserver, annenhver gang, 8 runder, lastsnitt 1,5–3,8.
Synlig er median / p95 / maks i ms; layout og stil er CPU-tid fra CDP (`Performance.getMetrics`),
median per steg.

| Måling | n | Synlig før | Synlig etter | Hovedtråd før / etter | Skript før / etter | Stil før / etter | Layout før / etter |
|---|---|---|---|---|---|---|---|
| oppstart til første skjerm | 16 | 59,4 / 64,3 / 76,8 | 59,7 / 75,5 / 75,8 | 39,1 / 39,3 | | | |
| bytte dokument: middels til CAS-fil | 16 | 223 / 229 / 229 | **183 / 188 / 192** | 121 / 80 | 68,5 / 45,6 | 13,3 / 9,5 | **28,9 / 15,6** |
| bytte dokument: CAS-fil til middels | 16 | 133 / 134 / 134 | **116 / 133 / 133** | 50,5 / 36,2 | 28,8 / 24,3 | 4,4 / 3,5 | 7,7 / 5,3 |
| CAS 300 rader: ny rad | 88 | 102 / 105 / 108 | 103 / 105 / 106 | 31,9 / 33,0 | 22,5 / 22,8 | 0,5 / 0,4 | 1,4 / 0,9 |
| CAS 300 rader: merke rad | 88 | 28,9 / 31,5 / 32,4 | 28,7 / 31,3 / 33,2 | 28,9 / 28,7 | 8,8 / 8,4 | 0,1 / 0,1 | 0,0 / 0,0 |

Sporet (én runde, 3 bytter hver vei, alle omganger): layout 108,9 → 73,5 ms (30 → 24 omganger),
stil 50,7 → 40,8 ms. Kallene og bytene er de samme. «Merke rad» og «ny rad» rører ikke
layouten i lista og er uendret. Motoren er raskere enn i tabellene over (bytte til CAS-fila
66 ms i motoren mot 1154 ms i «Retting av doble hentinger»), fordi `cas_rows` er rettet i mellomtiden.

## Resultater (3. desember 2026)

Tallene for stor fil under kunne ikke gjentas 11. desember før `cas_rows` ble rettet (se «Retting
av cas_rows»).

«Før» er motoren slik den var i `93583bf` (målt med målefilene i `79d7593`). Maskinen hadde høy
last fra andre prosesser (lastsnitt 50–70) under målingen, så tallene er høyere enn på en ledig
maskin. Før og etter ble kjørt annenhver gang, og tabellen viser medianen over fem kjøringer
(tre for stor fil).

### Bildebudsjettet (motorsteg, ms)

| Scenario | Før: median / p95 / maks | Etter: median / p95 / maks | Slipp etter |
|---|---|---|---|
| a, nye verdier | 2,1 / 2,3 / 2,6 | 1,4 / 1,7 / 2,0 | 0,2 |
| a, verdiene sett før | 2,1 / 5,3 / 14,0 | 1,1 / 1,2 / 2,2 | 0,2 |
| b, punkt alt bygger på | 0,3 / 0,4 / 0,5 | 0,3 / 0,3 / 0,6 | 0,7 |
| b, punkt i én gruppe | 0,3 / 0,3 / 0,5 | 0,2 / 0,3 / 0,4 | 0,7 |
| c, nye verdier | 8,7 / 20,9 / 30,3 | 3,7 / 7,8 / 17,1 | 0,7 |
| c, verdiene sett før | 9,7 / 22,8 / 34,7 | 4,1 / 12,3 / 25,6 | 0,6 |
| d, nye verdier | 1,6 / 1,9 / 2,3 | 1,6 / 1,8 / 2,2 | 1,8 |
| d, verdiene sett før | 1,6 / 2,0 / 8,4 | 1,6 / 2,6 / 9,8 | 1,9 |
| e, nye verdier | 58 / 191 / 294 | 4,1 / **20** / 33 | 87 |
| e, verdiene sett før | 59 / 206 / 304 | 4,7 / **26** / 38 | 0,5 |
| f, nye verdier | 111 / 125 / 138 | 2,2 / 3,7 / 81 (første tegning) | 1,2 |
| f, verdiene sett før | 111 / 127 / 142 | 2,3 / 7,5 / 20 | 1,2 |

Scenario a–d lå innenfor budsjettet i median også før; c var over i p95. I c, d og a er enkelte
maksverdier preget av lasten på maskinen.

### Oppstart, stor fil og minne (5000 objekter og 10 000 celler)

| Måling | Før | Etter |
|---|---|---|
| `Host::new` og første skjerm av tomt dokument | under 1 ms | under 1 ms |
| åpne `.setika` (112 KiB) | 18,0 s (11,6 s ved lavere last) | 49 ms |
| toppforbruk av minne under åpning | 900 MiB | 28 MiB |
| første skjerm etter åpning | 37 ms | 26 ms |
| angreloggen etter 200 steg (punktflytting og celleendring) | 1563 MiB | 33 MiB |
| angreloggen etter 100 glidertrekk der 9000 celler endres | 1146 MiB | 52 MiB (ca. 0,5 MiB per steg) |
| angre / gjøre om 200 steg | 225 / 205 ms | 0,4 / 0,1 ms |

| Steg i den store filen (ms, median / p95) | Motorsteg før | Motorsteg etter | UI-runde før (median) | UI-runde etter |
|---|---|---|---|---|
| flytte ett punkt | 11,3 / 23,5 | 5,2 / 14,8 | 39 | 29 |
| skrive én celle | 8,1 / 19,8 | 1,5 / 3,7 | 33 | 25 |
| draing av ett punkt | 10,1 / 20,5 | 5,3 / 17,0 | 38 | 31 |
| glidertrekk der 9000 celler endres | 14,7 / 29,7 | 6,2 / 17,0 | 43 | 32 |

### Geometriske steder (scenario g, ms)

Målt 3. desember 2026 på samme maskin, lastsnitt 7–8.

| Bevegelse | Motorsteg: median / p95 / maks | Slipp (fin kurve) |
|---|---|---|
| to steder, draing av et punkt de bygger på | 0,11 / 0,14 / 0,19 | 1,0 |
| to steder, draing av driveren (kurven regnes ikke ut på nytt) | 0,23 / 0,24 / 0,27 | 0,1 |
| to steder, glider som endrer sirkelen | 0,09 / 0,12 / 0,14 | 0,8 |
| to steder i konstruksjonen med 196 objekter | 0,32 / 0,40 / 0,53 | 1,0 |
| sted gjennom et numerisk ekstremalpunktsøk (verste slag) | 7,5 / 8,4 / 9,1 | 106 |

Under en bevegelse samples stedet grovt med et tak på 6 ms; rekker ikke første runde det, står forrige
kurve til slippet. Den fine samplingen har et tak på 5 s.

## Hva som er gjort

- **Omregning**: bare objektene som bygger på det endrede, sorteres og regnes ut (det var allerede
  slik for utregningen; sorteringen gikk gjennom hele konstruksjonen).
- **Delt tilstand**: objektene ligger bak `Arc`, og et objekt kopieres først når det endres.
  Regnearket deler celleinnhold og avhengighetsgraf mellom kopier.
- **Angreloggen**: et steg deler uendrede objekter med nabostegene, og regnearket lagres som en lapp
  (`SheetPatch`) med endrede celler; for celler der bare verdien er ny, bare verdien.
- **Lasting**: ingen angrelogg eller tilbakerulling per objekt, og navnekonteksten kopieres ikke
  lenger for hver tolkning og hver formel (`ParseContext::over`).
- **Symbolske svar** huskes med nøkkel av definisjonen og alt motoren kan slå opp
  (`setika-geo/src/memo.rs`).
- **Utsettelse**: under en interaktiv bevegelse får symbolske utregninger 4 ms per steg. Det som
  ikke får plass, beholder forrige svar, merkes `pending` (dempet i CAS-raden) og regnes ut når
  grensesnittet sender `end_gesture`. En animasjon slippes ikke av seg selv, så den sender
  `refresh_pending` en gang i sekundet. Reglene er på i `Host` (appen og testserveren) og av i
  `Session::new`.
- **Grafsøk**: punktene `Nullpunkt`/`Ekstremalpunkt`/skjæring på samme graf deler ett numerisk søk
  per omregning.
- **Tegnecache**: punktene i grafer, kurver og ulikheter regnes bare ut på nytt når utsnittet eller
  noe de leser er endret (`setika-api/src/perf.rs`).
- **Kø i skallet**: ligger motoren etter, hoppes en eldre `set_slider`, `drag_slider`, `move_point`, `drag_object`,
  `space_move_point` eller `move_slider` over når en nyere for samme objekt og bevegelse venter; den
  får samme svar. Andre endringer krysses aldri (`src-tauri/src/coalesce.rs`). Grensesnittet sender
  allerede høyst ett slikt kall av gangen per kontroll, så dette er en sikring. På samme måte hoppes
  en eldre `draw_list` over når en nyere for samme visning venter og bare lesinger står imellom
  (`SUPERSEDABLE_READS`), så panorering ikke legger tunge tegninger i kø.
- **Kallhukommelse** (2026-12-08, brukerens valg): `GeoEnv` husker verdien av hvert funksjonskall
  inne i et annet kall (nøkkel: funksjon og argumentene som bitmønstre) så lenge miljøet lever, så
  `a_n(x) = a_{n-1}(x) + a_{n-1}(x)` koster n kall og ikke 2^n. Verdier regnet ut mens taket ble
  nådd, huskes ikke, og hvert husket kall har med hvor dypt det gikk, så dybdetaket slår til likt
  med og uten hukommelse. Treff teller ikke mot kalltaket. Delte forskrifter med grenser
  (`p(x) := 7, x > 0; …`) huskes ikke, fordi grensene ikke typesjekkes som kroppen og kan måle et
  objekt med tidsgrense (Codex-review 2026-12-08). Målt med
  `cargo run --release -p setika-api --example bench_kjede` (a_0 … a_40, 500×500 px):
  `draw_list` 2,73 s → 0,12 s, `objects()` 26 ms → 0,7 ms, innskriving av de 41 objektene 38 ms →
  5 ms. a_14 … a_40 får nå verdi og tegnes (før: «vet ikke»). `bench_interaktiv a b`, tre
  kjøringer før og etter: motorsteget har samme median (høyst 0,06 ms forskjell) og p95 innen
  støyen; `d` og `f`, én kjøring: samme median.
- **Kalltaket**: når en utregning når taket for dybde eller antall funksjonskall
  (`setika-geo/src/expression/`), merker `GeoEnv` det. Grafsamplingen stopper da og tegner ikke
  objektet. Sjekken av funksjoner av én variabel (`flow::no_graph`) stopper ved første punkt som
  når taket, i stedet for å prøve alle, og raden får `too_heavy` («For tung å regne ut,
  dobbeltsjekk oppgaven.») i stedet for `no_values`.

## Områder i regnearket og CAS-radene

Formler med områder deler det de leser gjennom en omregning (`setika-sheet/src/aggregate.rs`):
radene deles i strekk, summer og kvadratsummer holdes nøyaktige til de rundes av, og median,
kvartiler og `AntallHvis` slås opp i sorterte strekk. Målt 4. desember 2026 med 9999 rader
(`CARGO_PROFILE_DEV_OPT_LEVEL=2`, samme maskin før og etter):

| Formel i hver rad | Før | Etter |
|---|---|---|
| `Median(A$1:An)` | 1,06 s | 26 ms |
| `Q1(A$1:An)` | 1,09 s | 38 ms |
| `Stdav(A$1:An)` / `Varians(A$1:An)` | 0,41 / 0,43 s | 21 / 19 ms |
| `AntallHvis(A$1:An; ">0")` / `x > 0` | 0,35 / 0,93 s | 14 / 14 ms |
| `AntallHvis(A$1:An; x > An)` | 1,88 s | 15 ms |
| `Sum` over de neste 5000 radene | 231 ms | 20 ms |
| `Sum(A$1:An)` | 9 ms | 15 ms |

`AntallHvis` med et sammensatt vilkår (`x > 2 && x < 5`, `sqrt(x) > 1`) prøver fortsatt hvert tall
i hver formel, siden vilkåret kan være hva som helst.

Svarene på CAS-radene huskes per endring (svar, øyeblikksbilde og sikkerhetskopi deler dem), og
den symbolske motoren husker svar til en definisjon den slo opp, endrer seg. Med 100 objekter og
300 rader gikk sikkerhetskopien fra 34 til 0,2 ms.

## Det som gjenstår

- Tunge grafsøk og første tegning kan fortsatt overskride bildebudsjettet. Se målingene øverst.
- Ved endring av en tidlig CAS-rad kan mange senere rader trenge ny tolkning.
  Motoren bygger også hele objektlista før den skiller ut endringene for `ui_snapshot`.
- Oppdatert 2026-12-12. Både e og g kjører. Den siste delen av g har fortsatt tregt slipp. Se målingen øverst.
- Oppstart til første skjerm er ca. 15 ms tregere etter stack-oppdateringen (60 mot 74 ms i
  Chromium); årsaken er ikke funnet.
- Tegnelisten sendes fortsatt som JSON. Den kostet lite nok i målingene til at et eget format ikke
  er innført.
- Angreloggen deler uendrede objekter, men endres tusenvis av objekter i hvert steg, tar hvert
  steg vare på alle de gamle utgavene.
- Verste fall for regnearket (9000 celler endret i hvert av 200 steg) vil gi rundt 100 MiB.
