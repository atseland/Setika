# Klager på testoppsettet (ui/e2e, e2e-app, scripts, unit, hooks, workflows, Rust-tester)

Skrivebeskyttet gjennomgang 2026-12-14. Alt er sett i koden ([kode]) med mindre annet står. Ingenting er kjørt.
Allerede gjennomgått 2026-12-08 (`docs/review/2026-12-08/tester/`, B16): dubletter mellom lag, faste pauser og matematikk i nettlesertester. Funnene under er det som står igjen eller ikke ble tatt.

## Funn (rangert etter gevinst for vedlikehold)

### F1 [H] [kode] Rust-integrasjonstestene i skolecas-api har ingen felles hjelpere: ca. 40 kopier av `put/row/answer/input/run/rpc`
- Filer: `crates/skolecas-api/tests/*.rs` (71 filer, 17 760 linjer). Det finnes ingen `tests/common/` der (cas-cratet har en: `skolecas-cas/tests/common/mod.rs`).
- Telt med `grep '^fn '`: `fn run` 13 steder, `row` 10, `answer` 10, `put` 9, `input` 9, `eval` 8, `rpc` 4 (identisk `call(...).unwrap_or_else(|e| panic!("{command}: {e:?}"))` i answers, delivery, subtasks, tasks), `refused` 2. `fn run(rows: &[&str]) -> String` står nesten likt i `domain.rs`, `g5_decimals.rs`, `periodic_k.rs`, `extreme_points.rs`, `cas_matrix_series.rs`.
- Forslag: `tests/common/mod.rs` med `put`, `row`, `answer`, `run_rows`, `rpc`, `refused`, `input`; hver fil gjør `mod common;`. Ses sammen med F2.
- Gevinst: grovt anslått 600-1000 linjer og én plass å endre når `CasRowDto`/`Session` endres (i dag må opptil ca. 40 filer røres). Høy.

### F2 [H] [kode] 163 separate integrasjonstest-binærer, og filnavn etter bølge i stedet for funksjon (delvis kjent)
- `tests/*.rs`-filer: api 71, geo 36, cas 33, expr 11, space 5, sheet 4, doc 2, num 1. Hver fil er en egen binær som linkes for seg.
- Navn som `beta_r1_cas.rs`, `beta_r2_cas.rs`, `beta_r2_geo.rs`, `beta_r3_cas.rs`, `beta_r3_statgeo.rs`, `g5_decimals.rs`, `g7_series.rs`, `g1_bounds.rs`, `g10_limits.rs`, `en_flate_review.rs` sier hvilken runde som skrev dem, ikke hva de beskytter. `beta_r3_cas.rs` (254 linjer) og `beta_r2_cas.rs` (216) blander områder.
- Samme filnavn på to lag: `display_order.rs`, `periodic_k.rs`, `g7_series.rs` finnes både i `skolecas-api/tests/` og `skolecas-cas/tests/` (api via `Session`, cas via `eval_command`). Lagdelingen er sannsynligvis bevisst, men navnet sier ikke hvilket lag man står i.
- (kjent delvis) T3 «én integrasjonstest-binær per crate» står som forslag i `docs/TESTING.md` («måles først»). Omdøping etter område er ikke tatt.
- Forslag: mål lenketid for `cargo nextest run -p skolecas-api`; slå så sammen til `tests/main.rs` + undermoduler per område (`cas/`, `geo/`, `files/`) og døp om `beta_r*`/`g*` etter område. Kommentar øverst i de tre dupliserte filene om hvorfor de finnes i begge lag.
- Gevinst: raskere rebygg i hver worktree (diskplass og bygg er allerede flaskehalser i CLAUDE.md), lettere å finne hvor en test hører hjemme. Høy/middels.

### F3 [H] [kode] `harness.mjs` er en 1057-linjers gud-closure med seks ansvar
- `ui/e2e/harness.mjs`: `start()` (fra linje 141) rommer servervalg (webmodus mot statisk server eller Rust-server), nettleserstart, trace-opptak (`settle`, `live`, `traceFile`), nedlastingsspørsmål i webmodus (`chosen`, `downloads`, `answerDownloads`), konsollfeil-innsamling og 40+ testhjelpere. `WEB`/`webSkip`/`NO_RELOAD` fletter webmodus inn i alle.
- Konsekvens: en endring i webmodus eller trace berører alle 53 testfiler. `affected.mjs` sender ved endring i `harness.mjs` bare til `smoke`, så en feil i en hjelper som bare noen filer bruker, fanges ikke av de berørte filene.
- Forslag: del i `harness/server.mjs`, `harness/trace.mjs`, `harness/web-files.mjs`; behold `harness.mjs` som tynn sammensetning. Ikke endre API-et testene bruker.
- Gevinst: lesbarhet og mindre sjanse for feil i delte hjelpere. Ren omorganisering, lav risiko. Høy for vedlikehold.

### F4 [M] [kode] Oppsettet `before/after/beforeEach` kopiert i ~50 filer, og `{ timeout: 600_000 }` 36 ganger
- `ui/e2e/*.test.mjs`: `before(async () => (t = await start()), { timeout: 600_000 })` 31 ganger (pluss 5 med `{ args: GL }`), `after(() => t?.stop())` 36, `beforeEach(() => t.reset())` 33. `afterEach` med `await t.idle(); assert.deepEqual(t.errors, [])` gjentas i flere filer. `600_000` står 36 ganger; 48 treff totalt på hardkodede timeouter.
- Forslag: eksporter `useApp({ args, reset = true, noErrors = true })` fra harness som registrerer krokene og returnerer `t`; navngi `START_TIMEOUT` ett sted.
- Gevinst: 6-8 linjer × 50 filer og én plass for oppstartstid (600 s er langt; en hengende oppstart blir stående i ti minutter). Middels.

### F5 [M] [kode] `ui/e2e-app`: samme hjelpere kopiert i alle testfilene (`until`, `tab`, `output`)
- `const until = (what, check, timeout = 30_000) => b.waitUntil(...)` står i `aksenavn`, `oppgaver`, `gjennomgang`, `smoke`, `vindusbytte`, `pdf` (60_000) og `ui-review.mjs` = 7 kopier. `const tab = (name) => b.$(...)` står i 6 filer i to XPath-varianter (én med `@aria-label="Arbeidsområde"`, én uten). `app.mjs` (221 linjer) eksporterer allerede `casField/casValue/casSet`.
- Forslag: `until`/`tab` fra `app.mjs`; én XPath-variant, så en endring i fanelisten rettes ett sted.
- Gevinst: ca. 40 linjer og færre avvik. Filene kjøres også i Windows-VM-en, der avvik koster ekstra å feilsøke. Middels.

### F6 [M] [kode] `affected.mjs` (T1) mangler regler for 27 av 77 e2e-filer, og hull er stille når en regel treffer delvis
- `ui/e2e/affected.mjs`: tabellen på 20 regex-regler nevner 30 filnavn. Aldri foreslått (regnet ut mot regeltabellen): `besvarelse`, `besvarelse-pdf`, `to-flater`, `touch`, `vindusbytte`, `cas-review`, `cas-subtasks`, `custom-tools`, `list-changes`, `lists-vectors`, `ode`, `ytelse`, og 13 `python-*`-filer (regelen `/python/i` gir bare `python-ui python-runtime`). `web.test` er dekket av egen WEB_ONLY-gren. En endring i `ui/src/python/...` foreslår dermed aldri `python-sandbox`, `python-packages`, `python-save`, `python-files` m.fl.
- «Mangler regel» skrives bare når ingen regel treffer; en delvis treff tier. Regexene er brede (`/language/i`, `/graph|curve|draw/i`).
- Forslag: en enhetstest i `ui/unit` som feiler for hver `*.test.mjs` som ikke står i noen regel (eller en `dekker:`-linje i testfilens topp som `affected.mjs` leser). Billigst: regel `python-*` for `/python/i`.
- Gevinst: «berørt» er grunnlaget for hele regimet (agentene kjører aldri full suite); hull gir falsk trygghet. Middels/høy.

### F7 [M] [kode] ~550 linjer skjermbildeskript uten oppføring i package.json, utenfor køen
- `ui/e2e/screenshot.mjs` (52), `space-screenshot.mjs` (40), `probability-screenshot.mjs` (33), `skjermbilder.mjs` (144), `skjermbilder-dialoger.mjs` (140), `skjermbilder-python.mjs` (89), `skjermbilder-lettlest.mjs` (51). Ingen står i `package.json`; alle startes med `node` direkte. `skjermbilder-lettlest.mjs` er ikke referert fra noe annet sted (`lettlest-cases.mjs` deles med en test).
- Brukerens valg 2026-12-11 (CLAUDE.md, [docs]): skjermbilder fra den ekte appen, `pnpm skjermbilder:app` (`e2e-app/ui-review.mjs`, 526 linjer). `docs/design/system/README.md` linje 120 [docs] peker likevel på de hodeløse skriptene som kilde. To parallelle veier med ulik dekning.
- Forslag: avgjør én vei. Er `ui-review.mjs` den, slett eller flytt de hodeløse til `ui/e2e/doc-shots/` med ett `pnpm shots`-skript, og rett design-README.
- Gevinst: ca. 500 linjer som ikke kjøres i noe regime og brekker stille når UI endres. Middels.

### F8 [M] [kode] Faste ventetider i e2e: 19 treff, 9 av dem i `web.test.mjs`
- `ui/e2e/web.test.mjs` linje 82, 87, 102, 169, 191, 613, 635, 706, 732: `await t.page.waitForTimeout(600)`, begrunnet i linje 86 med «kopien tas 300 ms etter siste endring». Altså et håndkoblet tall mot en intern debounce i webappen.
- Andre: `regresjon.test.mjs:248,328` (500 ms), `cas-review.test.mjs:54,69` (500), `python-sandbox.test.mjs:58` (`sleep(250)`), `python-packages.test.mjs:16` (3000), `a11y.test.mjs:467` (50), `mattefelt.test.mjs:42` (100).
- Forslag: la webkopien melde «kopien er skrevet» (på linje med `__skolecasIdle`) og vent på det med `t.until`; eksporter 300 ms-konstanten som både appen og testen bruker.
- Gevinst: færre ustabile tester (CLAUDE.md: en ustabil test stopper flettingen). Stabilitet, ikke tid. Middels.

### F9 [M] [kode] Norske UI-tekster og CSS-klasser som selektorer, spredt
- 614 `name: "…"`-treff (294 unike) i `ui/e2e/*.test.mjs`: «Lukk» 19, «Avbryt» 16, «Ferdig» 14, «Bruk» 13, «Ny oppgave» 12. Pluss 344 klasse-locatorer: `.cm-content` 26, `.space[data-quality]` 15, `.cas-row` 15 (17 filer), `.cas-row.marked` 9, `.verktoyhode` 7.
- Tilgjengelighetsnavn er en riktig selektor, så dette er ikke «bytt til test-id». Poenget er at teksten står spredt, mens i18n-nøklene finnes i `ui/src/i18n/nb.json`.
- Forslag: `e2e/labels.mjs` for de ca. 20 mest brukte navnene, lest fra `nb.json`; og navngitte hjelpere i harness for `.cas-row`/`.cm-content`.
- Gevinst: en tekstendring (hyppig i a11y- og språkrunder) blir én rettelse i stedet for dusinvis. Middels. Ta bare de 20 mest brukte.

### F10 [M] [kode] To e2e-hierarkier med overlappende navn: `vindusbytte`, `pdf`, `smoke` i både `e2e/` og `e2e-app/`
- `ui/e2e/vindusbytte.test.mjs` (202) og `ui/e2e-app/vindusbytte.test.mjs` (129) simulerer samme hendelsesrekkefølge; `besvarelse-pdf.test.mjs` (369) og `e2e-app/pdf.test.mjs` (341) tester begge PDF-en; `e2e/smoke.mjs` og `e2e-app/smoke.test.mjs` har samme navn og ulikt mål.
- Skillet står i filhodene (webview vs hodeløs), så det er bevisst. Faren er at en atferdsendring må skrives to steder, og at `smoke` betyr to ting.
- Forslag: døp `e2e-app/smoke.test.mjs` til `app-smoke.test.mjs`; legg en tabell «hva e2e-app dekker som e2e ikke kan» (WKWebView-fokus, ekte utskrift, ekte filvelger) i `TESTING.md`.
- Gevinst: lav/middels, billig.

### F11 [M] [kode] Tre testløpere for tester uten nettleser, og testfiler blandet med byggverktøy i `ui/scripts/`
- `ui/unit/*.test.mjs` bruker Vitest (`pnpm unit`); `ui/scripts/python-core.test.mjs` og `python-sandbox.test.mjs` bruker `node:test` (`pnpm python:core`); `ui/e2e*` bruker `node:test` + Playwright. `scripts/` har samtidig `build-web.mjs`, `fetch-pyodide.mjs`, `serve-web.mjs`, `licenses.py`.
- `scripts/python-sandbox.test.mjs` (18 linjer) står i egen prosess fordi `lockDown` endrer globaler. `python-core.test.mjs` importerer fra `../e2e/python-examples.mjs` (test i `scripts/` som henter data fra `e2e/`).
- Forslag: flytt LP-testene til `ui/unit/python/` og kjør dem med Vitest (`pool: forks` gir isolasjon), slå sammen `unit` og `python:core` til ett pre-push-steg. Ikke et rammeverksbytte, bare samme løper som LU allerede bruker.
- Gevinst: færre kommandoer og en tydelig grense mellom verktøy og tester. Lav/middels.

### F12 [M] [kode] `package.json`: `build` og `build:web` er kopier, og tre e2e-skript gjentar samme kommandolinje
- `ui/package.json` linje 13-14: `build` og `build:web` har samme fem første ledd (`check-design`, `biome format`, `lint`, `pyodide`, `tsc`) og skiller seg bare på `vite build`. `lint`, `typecheck`, `check:format`, `check:design` finnes også separat.
- `e2e`, `e2e:files` og `e2e:web` (linje 21, 22, 24) gjentar `testkjor.sh --bygg … node --test --test-concurrency=5 --test-global-setup=e2e/global-setup.mjs`. 13 skript for test og kjøring. `e2e:webkit` (`webkit.mjs`, 31 linjer) og `shard.mjs` (82) gjør «alle filer med annen nettleser/del» med egen kode for filfinning og `run`.
- Forslag: `"verify"` som både `build` og `build:web` kaller; `e2e:webkit` blir `E2E_BROWSER=webkit …` via samme testkjor-kall, hvis køen tåler det.
- Gevinst: en ny lint-regel eller sjekk må i dag legges inn to steder. Lav/middels.

### F13 [M] [kode] Deaktivert CI vedlikeholdes likevel: `shard.mjs`, `ci.yml`, `slow-tests.yml` og vaktgrener (kjent)
- (kjent) CLAUDE.md: «CI er slått av til lansering». `ui/e2e/shard.mjs` har en `SECONDS`-tabell (kjøretid per fil, «2026-12-06, de største oppdatert 2026-12-08») som ikke er målt etter at filer er lagt til; filer som ikke står der «regnes som middels tung». `agent-guard.sh` har egne grener for `shard.mjs` (linje 73, 115, 133).
- Forslag: la `ci.yml` stå, men fjern `shard.mjs` og vaktgrenene til CI skrus på, eller generer `SECONDS` fra køens lagrede tider. En kommentar i `ci.yml` om at den er av.
- Gevinst: ca. 90 linjer og noen vaktlinjer mindre å holde i takt med en råtnende tabell. Lav/middels.

### F14 [L] [kode] `agent-guard.sh` e2e-grind (ca. linje 69-135) er en regex-labyrint uten test
- `.claude/hooks/agent-guard.sh` er 248 linjer. `e2e_gate()` stripper anførselstegn med `sed`, bygger fire sammensatte regexer og går to `while`-løkker over `grep -oE`-treff. Hver tilleggsregel har en dato- og godkjenningskommentar («implementerens forslag 2026-12-13, godtatt av orkestratoren»), så filen er blitt historikk. `*e2e:web*)`-grenen trenger en egen helregex for å skille `e2e:web` fra `e2e:webkit`. Jeg opplevde selv at vakta nektet en heredoc som bare inneholdt teksten om kommandoene (støtte for at anførselsstripping ikke dekker alt).
- Ingen test finnes for vakta.
- Forslag: `.claude/hooks/agent-guard.test.sh` med 25-30 kommandolinjer og forventet nekt/tillat, før neste endring. Flytt historikken til docs.
- Gevinst: vakta er sikkerhetsnettet for agentregimet; uten test kan en rettelse brekke en annen regel. Lav/middels.

### F15 [L] [kode] Samme bygg og smoke-flyter kan kjøres flere ganger i pre-push
- `.githooks/pre-push` (linje 83-91): steget «ui build» er `pnpm -C ui build`; `smoke` har `--bygg 'pnpm build'`; `e2e:app` har `--bygg 'sh e2e-app/bygg.sh'` som kjører `pnpm build` (`ui/e2e-app/bygg.sh:9`). Hvert kjører format-sjekk, oxlint, `tsc` og vite om køen ikke hopper over. De elleve smoke-flytene er også en del av full e2e.
- Forslag: la e2e-`--bygg` være bare `vite build` (lint og tsc er dekket av steget før), eller sjekk at køen hopper over når `dist/` er nyere enn kilden.
- Gevinst: ikke målt (jeg har ikke lest `maskin/bin/testkjor.py`, som kan gjenbruke). Lav; tatt med så det kan måles.

## Ikke undersøkt / ikke verifisert

- Ingen tester eller bygg er kjørt. Alle tall er `grep`/`wc`/`ls`. Lenketid per testbinær (F2) og om `testkjor.py` hopper over `pnpm build` ved uendret kode (F15) er ikke målt; `testkjor.py` (utenfor repoet) er ikke lest.
- Ikke sjekket om tester i en `describe` avhenger av rekkefølge (delt `let` mellom `it`-blokker) i de ca. 50 filene. `gjennomgang.test.mjs` sier selv at hvert punkt har egen app.
- Rust `#[cfg(test)]`-moduler: bare telt (api 44 filer med `cfg(test)`, geo 23, expr 17, num 17), ikke lest. Om samme ting testes i både `src/**/tests.rs` og `tests/*.rs` er sjekket bare for de tre filnavnene i F2. `docs/review/2026-12-08/tester/inventar.tsv` [docs] (1743 tester) kan brukes til å lete etter dubletter.
- `ui/e2e/ytelse-ui.mjs` (654 linjer) og `stress.mjs` (126) er ikke lest i detalj.
- `.github/workflows/windows-installer.yml`, `python-selftest.yml` og `ui/e2e-app/windows/*` er ikke lest.
- Rangeringen mellom F3, F4 og F6 er skjønn; F1/F2 er høyest fordi de er størst i linjer og påvirker bygg i hver worktree.
- Kjent fra docs (ikke gjentatt som funn): `layout-ux.test.mjs` og `sheet.test.mjs` har 11 feil i webmodus (E36 punkt 6 i `docs/gjenstar.md`).
