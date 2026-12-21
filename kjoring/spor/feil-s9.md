# Spor S9 «automatiske navn viker» (D363, 2026-12-21)

Gren `t3/rename-auto-cas-objects`. Eier D363 (resten av E144): et navn eleven skriver, går foran et navn motoren har
valgt.

## Ferdig

- **D363** (8fd09adb, 550d6878): `cas::rows::give_way` (`crates/setika-api/src/cas/rows/object_rows.rs`) kjøres først i
  `write_row` (`session/rows.rs`), i samme `change_rows`-transaksjon (ett angresteg). Definerer raden et navn
  (`defined_name`: `A := …`, `A = …`, `f(x) := …`, og ikke med en kommandoknapp som Løs, som i `locals::defines`) som et objekt med automatisk navn har, og raden eier ikke objektet,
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
  som brukte det gamle navnet, følger objektet; (etter rettingsrunden tar bare en rad som leses som definisjon, navnet); en verktøyrad (`A := (1, 1)`) følger
  objektet (`B := (1, 1)`), siden navnet var motorens; ett angresteg. `hjelp/grafikk.md` har fått én setning
  («Skriver du selv et navn Setika har valgt, som `l := 3`, får du navnet, og linjen får et nytt.»).
- Tester: `setika-api::it auto_names` (11 tester: punktet med `:=` og `=`, linjene og `n := 5`, rader som viser til
  objektet (`x(A)`, `Linje(A, (3, 4))`), angring i ett steg, skrevet navn nektes (`:=` og `=`), omskrevet rad
  beholder navnet, «Gi nytt navn» nektes også etter åpning, omdøpt løsning i `Nullpunkt(f)` nektes, verktøyraden
  følger, lagring og åpning i begge retninger, `n = 5` med Løs eller Forenkle tar ikke navnet) og `setika-geo::construction
  an_automatic_name_is_marked_until_the_pupil_names_the_object`. Testene er prøvd mot ødelagte versjoner: uten byttet feiler punkt-, linje-, rad-, angre- og
  filtestene; uten merket (eller uten «skrevet»-merkingen) feiler de tre testene for navn eleven har gitt eller
  skrevet om; uten merket i fila feiler filtesten; uten vernet for kommandoknapper feiler den testen. Testene
  `a_name_the_pupil_wrote_is_still_refused` og `a_point_from_the_point_tool_gives_way_and_its_row_follows` er vern og
  feiler ikke uten endringen. `session::tests::typed_input_never_takes_over_constructed_objects`
  er endret: `l(x) = x^2` etter linjeverktøyet gir nå funksjonen `l`, og linjen heter `m` (D363). [kjørt]
- Kjørt på 550d6878: `cargo fmt --all`, `pnpm -C ui format`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo nextest run --workspace` (2990 ok, 5 hoppet over), `cargo test --doc` for `setika-geo` og `setika-api`,
  `UPDATE_HJELP=1 cargo test -p setika-api --test hjelp` (ingen endring i `hjelp.json`), `cargo test -p setika-api
  --test contract` (ingen DTO-endring), `pnpm -C ui build`, `pnpm -C ui e2e:files` for de 11 filene
  `affected.mjs` ga (cas-review, cas-row-sliders, cas-rows, cas-tools, cas, document-state, files,
  geometry-dynamics, hjelp, pupil-ux, tasks: 152 ok, 0 feil). `pnpm -C ui smoke` er bestått på 8fd09adb. [kjørt]
- Sett i grensesnittet (en midlertidig e2e-fil mot testserveren, ikke beholdt): `(1, 2)`, `x(A)`, `A := (5, 5)` viser
  rad 1 `(1, 2) → B = (1, 2)`, rad 2 `x(B) = 1`, rad 3 `A = (5, 5)`, og grafikken A og B; Ctrl+Z gir `(1, 2) → A =
  (1, 2)` og `x(A) = 1` i ett steg. [kjørt]
- `pnpm -C ui e2e:app` på 550d6878: 51 ok, 2 feil: `tekstsvar.test.mjs` «⌘M lager en formel» (ventet på formel) og
  `vektorfunksjon-3d.test.mjs` (`requestAnimationFrame` tidsavbrudd). Ingen av de 11 forrige `e2e:app`-kjøringene i
  køen hadde dem. Skjermen var ikke låst, men et annet program (Vivaldi) var foran mens kjøringen gikk, som passer
  med fokus på ⌘M og strupet tegning. Ikke bevist; køen gir samme resultat uten `--på-nytt`. [kjørt, årsak
  uverifisert]
- `rad_runner`: `(1, 2)`, `A := (5, 5)`, `A`, `B` gir `A = (5, 5)`, `(5, 5)`, `(1, 2)`; det samme med `A = (5, 5)`.
  Tre linjer, `n := 5`, `n^2`, `p` gir `n = 5`, `25`, `y = 4 - x`. `A := (1, 2)` eller `A = (1, 2)` fulgt av
  `A := (5, 5)` gir `cas.alreadyDefined`. [kjørt]

- **Rettingsrunde** (d6b59619, Codex-funn F1–F4 fra PL). Raden avgjøres nå med samme tolkning som den får ellers:
  `row_defines` i `object_rows.rs` leser raden med `locals_for` og `parse_row` (med `$n`) og spør `locals::defines`,
  i stedet for en egen parse uten plassholdere (`defined_name`). Brukes av både `give_way` og `mark_written`. [kode]
  - F1: `A == (1, 2)` er en sjekk (D38) og tar ikke navnet (`a_check_takes_no_name`).
  - F2: `=` over et definert navn er påstand eller likning som på main (Q13, H2): `A = (5, 5)` gir `cas.nameTaken`
    (`a_row_with_equals_over_the_automatic_name_is_read_as_before`), og `f(x) = 4` og `f(x) = x^3` over grafens `f`
    er likninger (`an_equation_with_the_automatic_function_stays_an_equation`). Bare `:=` tar navnet.
    `session::tests::typed_input_never_takes_over_constructed_objects` er tilbake til mains versjon (`l(x) = x^2`
    over linjen `l` gir feil).
  - F3: `5`, `(1, 2)`, `A := ($1, 5)` gir A = (5, 5) og B = (1, 2); `A := ($1, 2)` merker A som elevens
    (`a_row_with_a_reference_takes_the_name`).
  - F4: `write_row` kaller `mark_written` bare når teksten er endret, så en uendret rad (eller ✓ som bytter svarform)
    gjør ikke verktøyets navn til elevens (`a_row_entered_again_unchanged_keeps_the_name_automatic`).
  - Mot koden før rettingen feiler F1-, F2 (`=`)-, F3- og F4-testene. F2-testen for `f(x) = …` består også på den
    gamle koden: `defined_name` ga ingen navn for en likning med `f(x)` til venstre, så den saken var aldri byttet.
    Den er beholdt som vern. [kjørt]
  - Kjørt på d6b59619: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo nextest
    run -p setika-api -p setika-geo` (2130 ok, 3 hoppet over), `pnpm -C ui e2e:files` for de 10 filene (cas-review,
    cas-row-sliders, cas-rows, cas, document-state, files, pupil-ux, tasks, geometry-dynamics, cas-tools: 145 ok, 0
    feil, med `pnpm build`). `rad_runner`: F1 `(1, 2) = (1, 2)` uten feil, `A = (5, 5)` gir `cas.nameTaken`,
    `A := (5, 5)` og `A := ($1, 5)` gir `A = (5, 5)`. `e2e:app` er ikke kjørt (PL tar den i G3). [kjørt]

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
- `=`-formen tar ikke navnet etter rettingsrunden (F2); se over.
- [kode] Et valg «likning» på en rad nullstilles når teksten endres (`write_row`), så det er ikke sjekket i
  `give_way`. Velger eleven «likning» på `n = 5` etter byttet, står linjen med det nye navnet.

## Neste

Ingenting; klar for fletting.
