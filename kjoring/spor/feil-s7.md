# Spor feil-s7 «ytelse» (bølge 2 av feilrunden)

Oppdrag (PL): E10, et dra-steg i den store fila (5 000 objekter) fra ca. 105 ms mot ca. 50 ms i
`e2e:ytelse`, uten at vanlige filer blir tregere. Gren `t3/feil-s7`.

**Utenfor fillista i briefen (meldes til PL i rapporten):** `ui/src/components/cas/CasController.ts`,
`ui/src/components/cas/CasRowObject.ts` og `ui/unit/row-object.test.ts` (commit 06ecd699, egen
commit så den kan tas ut). Briefen gir dem ikke til S5 eller S6, og `kjoring/plan.md` dekker ikke
feilrunden, så om et annet spor eier dem, er ukontrollert. Grunn: Solid-oppdateringen av de 5 000
radene var den største posten i hovedtråden (punkt 3 i E10).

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
  til svar i siden. Motoren alene i debug: 30,2 ms (`bench_dokument --draing`, med flytting før) og
  36,9 ms (testserveren, samme kall og utsnitt uten flytting). Kanal og tolking kan ikke skilles fra
  støyen: høyst noen få ms. `JSON.parse` 1 ms i WKWebView. Kontrollen med utsnitt langt unna ga like
  stort svar (645 kB) og skilte ikke motor fra kanal.
- Sluttmåling (`--runder 4`, `--gammel` = main-UI 72ad9c1e, last 2,3–4,1): stor fil 104 / 112 →
  74,1 / 84,7 ms; dra punkt 18,4 / 19,9 → 17,7 / 19,1; glider 17,0 / 30,1 → 16,2 / 18,0; steg over
  22 ms i små filer 3 / 96 → 0 / 96. Kjøringen før (last 5–11) ga stor fil 118 / 137 → 87,2 / 124
  (maks 320) og trege steg 0 / 96 → 3 / 96; de trege stegene hadde motortid 5–7,6 ms (vanlig 3,5) og
  skript 1,3–1,7 ms, altså last. Den er ikke brukt i docs; til sammen er det ingen forskjell i trege
  steg. Ført i `docs/ytelse.md` og E10.
- Release-bygg: `e2e:ytelse` bygger testserveren og benken i release selv; benken ble også kjørt i
  release for `sample`. Appen ble målt i debug (`e2e:app`-bygget).
- Main 72ad9c1e flettet inn (bare docs).
- Main 98a2d2c3 flettet inn (S6, Rust i `setika-geo` og `setika-api`, ingen `ui/`; konflikt bare i E10-raden):
  berørte e2e 157 / 157 på 829d53f4 [kjørt].

## Pågår
- Ingenting. Venter på PL.

## Forkastet
- `content-visibility: auto; contain-intrinsic-size: auto 120px` på `.casrad` (injisert CSS i
  måleskriptet, samme bygg med og uten): layout-cpu 4,7 → 2,7 ms, men median 81 → 76 og p95 87 →
  101 ms, innenfor støyen og bildekvantiseringen. Krever også endring i designsystemet (delt fil) og
  sjekk i WKWebView. Ikke tatt inn.
- Endringer i motoren: `ui_snapshot` er radgjennomgangen i `cas/rows/` (S5). Ikke rørt.

## Utelatt
- Be om `draw_list` før `ui_snapshot` (punktet synes tidligere, radene etter): ikke prøvd. Det endrer
  rekkefølgen `state/snapshot.ts` bygger på (tegnelista gjelder samme innhold som bildet).
  `e2e:ytelse` måler «synlig» etter alle kallene, så den ville ikke sett endringen.
- Lagdelt canvas: ikke prøvd. Canvas-tegningen er ca. 5–6 ms per steg etter rettingen.
