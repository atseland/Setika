# Spor draing (bølge 3)

Oppdrag: siste del av E10, øyeblikksbilder under draing i fila med 5 000 objekter. Mål (stedfortrederen):
hel runde (endring + `ui_snapshot` + tegneliste) rundt ett skjermbilde, 16–33 ms.

## Ferdig
- `bench_dokument --draing [runder]`: drar `P_0`, `P_500` og `P_999` og glideren `a` i den store fila
  med merkene fra forrige `ui_snapshot`, som grensesnittet. `Step::snapshot` skiller ut `ui_snapshot`.
  (cbdd5baa, 0ed390d9)
- Objektene huskes per objekt (`session/object_dtos.rs`): bygges på nytt når objektet eller noe det
  bygger på er endret, når det leser celler, har fargeregel, venter på et symbolsk svar, eller leter i
  søkeutsnittet og utsnittet er nytt. Alle bygges på nytt når et objekt kommer til eller går, og når
  valgene (`Key`) eller gliderne radene eier (`Display`) er andre. Debug: `same_as_built`. (62b2c739,
  c216357c)
- Starten på radgjennomgangen (Groups/Locals/eierskap/følgeobjekter) huskes (`cas/rows/start.rs`,
  `Starts`) til navn, slag, foreldre, kall, rader eller deloppgavemerker endres. Debug: `same_as_new`.
  (62b2c739)
- Navnene per rad huskes (`Names::named`); debug sammenligner med ny navngiving. (62b2c739)
- Navngivingen finner kilden til en omregnet rad midt i med det gjennomgangen så (`Pass::seen_by`, høyst
  16 rader), i stedet for å gå gjennom alle radene over (ca. 18 µs per rad; derfor vokste prisen med
  plassen i fila). (0ed390d9)
- Radene og sporene går som `Arc` gjennom `Pass`, `Last`, `slider_rows` og `name_rows`;
  `ui_snapshot` gjenbruker JSON-en til en rad med samme `Arc`. (71c457d7)
- `Locals::pass` kopierer ikke navnene raden eier. (b6f4820f)
- Figurdefinisjonene bygges fra forrige gjennomgang for objektene som ikke er endret
  (`Reuse::figure_definitions`, debug sammenligner med alle), `sequential` filtreres før kopien.
  (9ea2d73c)
- Test: `session::tests::draing::dragging_a_point_in_the_middle_rebuilds_only_what_reads_it`. Feiler
  når `seen_by`, `Starts` eller `ObjectDtos` slås av (prøvd ved å mutere hver). (bcf68af0)
- Kontroller på bcf68af0: `cargo clippy --workspace --all-targets -D warnings` ren,
  `cargo nextest run -p setika-api` 1407 bestått, `cargo test --doc -p setika-api` ok,
  `cargo check --workspace --all-targets` ok.

- Nytt søkeutsnitt gir ikke lenger full utregning av radene (`Reuse::new`); memoet gir de huskede
  radene bare med samme utsnitt (`Memo::get`), så `x(A)` følger et nullpunkt etter panorering (fantes
  på main). Første dra-steg etter åpning i stor fil: `ui_snapshot` 297–327 → 24–26 ms. Tester:
  `draing::a_new_search_view_keeps_rows_that_do_not_search` (feiler med gammel regel) og
  `draing::rows_that_search_follow_the_search_view` (feiler uten utsnittet i memoet). (5e16c1d6)
- `ui/e2e/ytelse-ui.mjs`: instrumenteringen fanger svar lest med `text()`; før talte den 0 kall.
  (c0304751)
- Dratt `PunktPå`-punkt (E111, ny parameter i raden hvert steg) beholder starten: `start::same_call`
  ser bort fra verdien av siste tallargument, `groups::written_args` eier det `Groups` leser i
  teksten. Hel runde 42 → 28,1 / 28,7 ms (`bench_dokument --draing 40`, last 3,5). Test:
  `draing::dragging_a_point_on_an_object_keeps_the_start` (feiler når hver av de to delene tas bort).
  Main 5e29c156 (vektor, smaa) flettet inn uten konflikter; nextest setika-api 1435 bestått.
- Main flettet inn (c0498f34, uten konflikter). Etter flettingen: nextest setika-api 1428, e2e:files
  121/121, smoke 11/11, e2e:app 45/45 (logger i «Sluttrapport» til PL).

## Målt [kjørt]
- Grunnlinje (main `0f11223f`, last 6,6): `ui_snapshot` median 83 / 103 / 88 ms (P_0 / P_500 / glider),
  hel runde 92 / 112 / 101 ms.
- Profil (`sample`): JSON-koding og sammenligning ca. 5 %. `Session::rows_of` 76 % (`compute::pass` 37 %,
  `names::name_rows` 28 %, kloning i `Memo::get` ca. 10 %), `Session::objects`/`dto_with` 18 %.
- Veksling (`bench_main` fra `0f11223f` med samme benk, `bench_gren` fra 9ea2d73c), `--draing 60`, tre
  runder annenhver, last 3,5–6,8. Hel runde median / p95 (ms):
  - main: P_0 79–85 / 86–90, P_500 98–102 / 106, P_999 122–129 / 146, glider 75–78 / 88.
  - gren: P_0 28,5–29,6 / 30,4, P_500 29,4–30,0 / 30,8, P_999 30,1–30,9 / 31,6,
    glider 29,3–30,1 / 33,1.
  - Rådata: scratchpad `veksel2.txt` (ikke i repoet).

## Avtaler med PL
- `compute.rs`: først bare gjenbruksgrenen og oppsettet; etter rest2-flettingen (main 344d31e4) er hele
  filen min. `cas/names.rs` (`name_rows`, `is_stale_point`), `object.rs` (`dto_with`),
  `cas/engine.rs` (`definitions`) er mine. vektor eier `sync.rs`, `source.rs`, `curve_points.rs` og
  `round_parameter` i `object_rows.rs`.
- Strukturell omlegging (indeks fra navn til radene som leser det): bare hvis de billige grepene ikke
  gir hel runde ≤ 33 ms ved lav last (PLs valg). Vilkår da: dice-test mot full rebuild, indirekte
  lesing (funksjon, glider, deloppgavemerker), billige grep committet først. **Ikke startet: porten
  holdt** (median og p95 ≤ 33 ms ved last 3,5–6,8).
- Sluttmåling ved lav last eller main og gren annenhver gang, ført her.

- `e2e:ytelse --runder 3 --scenario drag --scenario glider --scenario stor` (5e16c1d6, last 3,3–6,8):
  dra punkt 18,5 / 26,3, glider 16,7 / 17,8, stor fil flytte punkt 231 / 358 ms synlig. Motor i stor
  fil 35–48 ms per steg; resten er tegnelista (672 kB per steg, ca. 135 ms skript). Se
  `docs/ytelse.md`. `a11y_speech` (9 500 uttrykk) tar 22–28 s etter åpning og slipp i stor fil; én av
  tre `stor`-runder feiler på ventegrensen.

## Rettingsrunde (Astra, PLs brief)
- D1: objektbufferen legger celleleserne (og det som leter i et nytt søkeutsnitt) til de endrede
  før utvidelsen med etterkommere, så `g(x) = 1/f(x)` med `f(x) = A1*x` følger cellen. Test:
  `draing::what_builds_on_a_cell_reader_follows_the_cell`. Andre innganger sjekket [kode]: glidere
  endrer objektet; vinkelmodus, innstillinger, språk og dokument er i `Key`; hver oppgave har sin
  egen buffer (`Surface`). Fargeregel gir bare objektet selv ny farge.
- D2: et objekt som ventet sist, bygges på nytt (`dto.pending`), også når svaret kom med samme verdi.
  Test: `draing::a_deferred_answer_that_arrives_unchanged_is_no_longer_pending`.
- Testene sammenligner bufferen med full bygging (tom buffer); begge feilet før rettingen.
  (0b78d2da, flettet main 395a33f2, clippy-retting etter.) nextest setika-api 1437, e2e:files
  129/129, smoke 11/11.

## Pågår
- Neste oppdrag (ikke startet før D1/D2 er flettet): trinnvis tegneliste, under ca. 50 ms synlig steg
  i stor fil i `e2e:ytelse`, differensialtest trinnvis mot full; sjekk om `a11y_speech` blokkerer UI
  etter åpning. Brief med eierskap kommer fra PL.

## Forkastet
- Bytte `Definitions` (BTreeMap) til et persistent kart: typen går gjennom mange funksjoner i
  omregningsgrenen; ikke nødvendig da porten holdt.
- Hoppe over `define_*` i `Locals::pass`: konteksten bygges rad for rad og trengs (setika-expr er
  rest2s).
