# Spor draing (bølge 3)

Oppdrag: siste del av E10, øyeblikksbilder under draing i fila med 5 000 objekter. Mål (stedfortrederen):
hel runde (endring + `ui_snapshot` + tegneliste) rundt ett skjermbilde, 16–33 ms.

## Ferdig
- `bench_dokument --draing [runder]`: drar `P_0` og `P_500` og glideren `a` i den store fila med merkene
  fra forrige `ui_snapshot`, som grensesnittet. `Step::snapshot` skiller ut `ui_snapshot`.

## Målt [kjørt]
- Grunnlinje (main `0f11223f`, last 6,6): `ui_snapshot` median 83 / 103 / 88 ms (P_0 / P_500 / glider),
  hel runde 92 / 112 / 101 ms.
- Profil (`sample`): JSON-koding og sammenligning ca. 5 %. `Session::rows_of` 76 % (`compute::pass` 37 %,
  `names::name_rows` 28 %, kloning i `Memo::get` ca. 10 %), `Session::objects`/`dto_with` 18 %.

## Avtaler med PL
- Spurt 10:2x om `compute.rs` (gjenbruksgrenen), `cas/names.rs` (`name_rows`), `object.rs`, `cas/engine.rs`.

## Pågår
- Billigere gjenbrukt gjennomgang i egne filer.

## Forkastet
