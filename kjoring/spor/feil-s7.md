# Spor feil-s7 «ytelse» (bølge 2 av feilrunden)

Oppdrag (PL): E10, et dra-steg i den store fila (5 000 objekter) fra ca. 105 ms mot ca. 50 ms i
`e2e:ytelse`, uten at vanlige filer blir tregere. Gren `t3/feil-s7`.

**Utenfor fillista i briefen (meldt til PL):** `ui/src/components/cas/CasController.ts`,
`ui/src/components/cas/CasRowObject.ts` og `ui/unit/row-object.test.ts` (commit 06ecd699, egen
commit så den kan tas ut). Ingen andre spor eier dem i bølgen. Grunn: Solid-oppdateringen av de
5 000 radene var den største posten i hovedtråden (punkt 3 i E10).

## Målt før [kjørt]
`e2e:ytelse --runder 3 --scenario drag --scenario glider --scenario stor` på main db98897e, last
2,5–7. Synlig median / p95 / maks (ms):
- dra punkt: steg 18,3 / 19,8 / 20,5
- glidertrekk: steg 17,0 / 28,8 / 32,1
- stor fil, flytte punkt: 103 / 105 / 107; motor 39,5, skript (cpu) 26,7 per steg

Tidslinje per kall i stor fil (ny kolonne `timeline` i `maalinger.json`, ms fra inndataen):
`move_point` 0–6, `ui_snapshot` 6–36 (motor 27–29), `draw_list` 36–73 (motor 5,5, 672 kB), bilde ved
ca. 90. Testserveren sender neste kall først når det forrige er besvart (`posts = serial()` i
`transport.ts`), så `draw_list` ventet på hovedtråden.

Profil av hovedtråden per steg (CPU-profil og spor):
- To canvas-tegninger per steg (ca. 14 og 5,5 ms). Den første kom fra øyeblikksbildet: `marks` i
  `shared/a11y.ts` ga et nytt kart for hvert nytt objekt-array (mønstrene står på som standard), og
  tegneeffekten tegnet da den gamle tegnelista på nytt.
- Solid-oppdateringen etter øyeblikksbildet ca. 15–20 ms: `rowObjectMemo` regnet om for alle 5 000
  rader (4,8 ms), `editing()` for alle rader fordi `current()`/`count()` leste `casRows()` (3,4 ms),
  og inntastingsfeltets effekt (2,2 ms).
- Layout over hele dokumentet: ca. 424 000 layout-objekter (CAS-radene med KaTeX), 7,7 ms selv
  med 122 endrede; maling 5,5 ms per bilde.

Motoren (`bench_dokument --draing 400`, release, `sample`): `ui_snapshot` 26–27 ms, og over 90 % av
det er `Session::shared_rows_of` → `cas/rows/` (Memo::get, compute::pass, Start::new). Det eier S5.
`Start::new` er ca. en fjerdedel; huskingen av den ble fjernet 2026-12-19 etter orkestratorens
oppdrag. JSON-koding og sammenligning i `snapshot.rs` er liten.

## Ferdig
- 441a1cd1: `marks` (`shared/a11y.ts`) har likhet på innhold (`sameMarks`), så kartet står når
  merkene er like. Én canvas-tegning per steg i stedet for to. `e2e:ytelse` skriver tidslinjen per
  kall (`timeline`).
- 06ecd699: radobjektet per id (`CasRowObject.ts`: ett signal per id som varsler bare når objektet
  er byttet ut), og `count` i `CasController.ts` som memo. Enhetstest i `ui/unit/row-object.test.ts`
  feiler på main-koden (lista lest 2 ganger for 2 rader, skal være 1).
- A/B mot main-bygget (`--gammel`, samme last, 3 runder): stor fil 117 / 130 → 75,5 / 91,3 ms,
  skript per steg 29,9 → 8,3 ms; dra punkt 18,1 → 17,3, glider 16,8 → 16,1 (median).

- Berørte e2e (`pnpm -C ui affected`: a11y-axe, a11y, cas-review, cas-row-sliders, cas-rows, cas,
  klikk-svar, oppstart-fokus, pupil-ux): 157 ok / 0 feil, også etter flettingen. Grafikk og mønstre:
  layout-ux, settings, space, ytelse, graph-search, to-flater 107 ok / 0 feil. `smoke` 11 ok.
  `e2e:app` 53 / 53 ok. `unit` 255 ok, `pnpm build` og clippy grønne.
- Tauri-kanalen [kjørt, appen i debug, skript i scratchpad]: `draw_list` 644 kB tar 33 ms fra kall
  til svar i siden; `bench_dokument --draing` i debug bruker 30,2 ms på samme kall med serialisering.
  Kanal og tolking ca. 3 ms per steg; `JSON.parse` 1 ms i WKWebView.
- Sluttmåling (`--runder 4`, `--gammel` = main-UI 72ad9c1e, last 2,3–4,1): stor fil 104 / 112 →
  74,1 / 84,7 ms; dra punkt 18,4 / 19,9 → 17,7 / 19,1; glider 17,0 / 30,1 → 16,2 / 18,0; steg over
  22 ms i små filer 3 / 96 → 0 / 96. Ført i `docs/ytelse.md` og E10.
- Main 72ad9c1e flettet inn (bare docs).

## Pågår
- Ingenting. Venter på PL.

## Forkastet
- `content-visibility: auto; contain-intrinsic-size: auto 120px` på `.casrad` (injisert CSS i
  måleskriptet, samme bygg med og uten): layout-cpu 4,7 → 2,7 ms, men median 81 → 76 og p95 87 →
  101 ms, innenfor støyen og bildekvantiseringen. Krever også endring i designsystemet (delt fil) og
  sjekk i WKWebView. Ikke tatt inn.
- Endringer i motoren: `ui_snapshot` er radgjennomgangen i `cas/rows/` (S5). Ikke rørt.
- Be om `draw_list` før `ui_snapshot` (punktet synes tidligere, radene etter): ikke prøvd. Det endrer
  rekkefølgen `state/snapshot.ts` bygger på (tegnelista gjelder samme innhold som bildet), og den
  forrige trinnvise tegnelista ga steg ett bilde for sent i små filer.
