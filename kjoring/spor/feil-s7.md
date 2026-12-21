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

## Pågår
- Berørte e2e på 06ecd699.
- Måle 672 kB over Tauri-kanalen i den ekte appen.
- Prøve `content-visibility` på CAS-radene ved å injisere CSS i måleskriptet (designsystemet er en
  delt fil; meldes til PL før endring).

## Forkastet
- Ingenting ennå.
