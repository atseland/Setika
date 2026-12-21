# Spor S9 «automatiske navn viker» (D363, 2026-12-21)

Gren `t3/rename-auto-cas-objects`. Eier D363 (resten av E144): et navn eleven skriver, går foran et navn motoren har
valgt.

## Ferdig

- **D363** (8fd09adb): `cas::rows::give_way` (`crates/setika-api/src/cas/rows/object_rows.rs`) kjøres først i
  `write_row` (`session/rows.rs`), i samme `change_rows`-transaksjon (ett angresteg). Definerer raden et navn
  (`defined_name`: `A := …`, `A = …`, `f(x) := …`) som et objekt med automatisk navn har, og raden eier ikke objektet,
  får objektet `free_name(kind, defined_names(rows))` med `Construction::rename_automatic`. Radene som brukte
  navnet, følger med (`rename_rows`). Raden som eier objektet uten navn, og andre rader som selv definerer navnet,
  beholder teksten sin. Det som er husket om radene over (`above`), kastes etter et bytte. [kode]
- Skillet mellom automatisk navn og navn eleven har valgt fantes ikke (`named` gjelder bare likninger). Nytt merke
  `GeoObject::auto_named` (`setika-geo`, `construction/state.rs`, lesbart med `auto_named()`): satt når
  `insert_object` får `None` som navn, fjernet av `rename_one` («Gi nytt navn», Egenskaper) og av
  `Construction::mark_written`. Den kalles fra `cas::rows::mark_written` på slutten av `write_row` når raden eleven
  skrev, definerer navnet objektet har (`(1, 2)` skrevet om til `A := (1, 2)`). `rename_automatic` beholder merket
  og `named` (brukes også av E104-omdøpingen i `sync.rs`). Lagres i fila som `auto_name` i verktøydefinisjonen
  (`storage/document.rs`, `Record::auto_named`), fordi navn ellers blir elevens etter åpning. Ingen
  bakoverkompatibilitet: eldre filer åpnes med alle navn som elevens. [kode]
- Valgene er ført i `docs/inntasting.md` (raden «Automatiske navn viker», merket som implementerens forslag): rader
  som brukte det gamle navnet, følger objektet; `=`-formen tar også navnet; en verktøyrad (`A := (1, 1)`) følger
  objektet (`B := (1, 1)`), siden navnet var motorens; ett angresteg. `hjelp/grafikk.md` har fått én setning
  («Skriver du selv et navn Setika har valgt, som `l := 3`, får du navnet, og linjen får et nytt.»).
- Tester: `setika-api::it auto_names` (10 tester: punktet med `:=` og `=`, linjene og `n := 5`, rader som viser til
  objektet (`x(A)`, `Linje(A, (3, 4))`), angring i ett steg, skrevet navn nektes (`:=` og `=`), omskrevet rad
  beholder navnet, «Gi nytt navn» nektes også etter åpning, omdøpt løsning i `Nullpunkt(f)` nektes, verktøyraden
  følger, lagring og åpning i begge retninger) og `setika-geo::construction
  an_automatic_name_is_marked_until_the_pupil_names_the_object`. Hver test er prøvd mot en ødelagt versjon (byttet
  av, merket av, merket ikke lest fra fila) og feiler der. `session::tests::typed_input_never_takes_over_constructed_objects`
  er endret: `l(x) = x^2` etter linjeverktøyet gir nå funksjonen `l`, og linjen heter `m` (D363). [kjørt]
- Kjørt på 8fd09adb: `cargo fmt --all`, `pnpm -C ui format`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo nextest run --workspace` (2989 ok, 5 hoppet over), `cargo test --doc` for `setika-geo` og `setika-api`,
  `UPDATE_HJELP=1 cargo test -p setika-api --test hjelp` (ingen endring i `hjelp.json`), `cargo test -p setika-api
  --test contract` (ingen DTO-endring), `pnpm -C ui build`, `pnpm -C ui e2e:files` for de 11 filene
  `affected.mjs` ga (cas-review, cas-row-sliders, cas-rows, cas-tools, cas, document-state, files,
  geometry-dynamics, hjelp, pupil-ux, tasks: 152 ok, 0 feil), `pnpm -C ui smoke` (bestått). [kjørt]
- `rad_runner`: `(1, 2)`, `A := (5, 5)`, `A`, `B` gir `A = (5, 5)`, `(5, 5)`, `(1, 2)`; det samme med `A = (5, 5)`.
  Tre linjer, `n := 5`, `n^2`, `p` gir `n = 5`, `25`, `y = 4 - x`. `A := (1, 2)` eller `A = (1, 2)` fulgt av
  `A := (5, 5)` gir `cas.alreadyDefined`. [kjørt]

## Funn og utelatt

- [kode] Bare en CAS-rad tar navnet. «Gi nytt navn» eller Egenskaper til et navn et annet objekt har fått
  automatisk, nektes som før (`NameInUse`). Ikke i briefen.
- [kode] Punktet `curve_point_click` lager (`A := Punkt(r(a))`) får navnet fra `free_name`, men skrevet i raden, så
  merket er ikke satt og navnet viker ikke. Det samme gjelder andre steder motoren skriver et valgt navn inn i
  teksten før raden regnes (`row_sliders.rs` `fresh`). Ikke rettet.
- [kode] En rad som definerer navnet og samtidig bruker det automatiske objektet (`A := A + [1, 1]`), viser etter
  byttet til seg selv og feiler. Kanttilfelle, ikke rettet.
- [kode] En eldre fil der en rad `A := (5, 5)` står med `cas.alreadyDefined` under `(1, 2)`, rettes først når eleven
  skriver raden på nytt (merket mangler i eldre filer uansett).
- `docs/gjenstar.md` E144 eies av PL og er ikke endret: resten av E144 er bygget her.
- `e2e:app` (som `affected.mjs` nevner) er ikke kjørt: endringen gjelder ikke `src-tauri/` eller WKWebView.

## Neste

Ingenting; klar for fletting.
