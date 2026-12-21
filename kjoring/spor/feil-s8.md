# Spor S8 «linjenavn» (D362, 2026-12-21)

Gren `t3/line-auto-name-l`. Eier D362 (E144a): navnevalget i `setika-geo/src/naming.rs` og testene, hjelpen og docs
som nevner linjenavn.

## Ferdig

- **D362** (cebc12bb): `naming.rs::auto_name` gir `Line`, `Ray` og `Line3` navn fra rekka `LINES` = `l`, `m`, `n`,
  `p`, `q`, så `l_1`, `m_1` osv. `Function` starter fortsatt på `f`. Rekka er implementerens valg: uten `o` (ligner
  `0`), `r`, `s`, `t` (parametre i parameterlinjer) og `u`, `v`, `w` (vektorer). Ført i `docs/inntasting.md` (ny rad
  «Navn på linjer uten navn», og `g` → `l` i raden «Linje og plan i rommet»).
- Andre steder som velger linjenavn: ingen. Alle automatiske navn går gjennom `auto_name` (`construction/edit.rs`,
  `construction/mod.rs::free_name`, `input/shape.rs` for funksjoner); CAS-radene (`cas/rows/sync.rs`) bruker
  `free_name(object.kind, …)`, og `row_sliders.rs` ber om `Function`. Lest og uten linjenavn: `assignments/tasks.rs::next_name`
  (oppgavenavn), `ui/src/components/common/letters.ts` (bokstavlista for deloppgaver), `ui/src/cas/liveSpeech.ts`,
  `setika-geo/src/space.rs`; makroer og egne verktøy lager objekter gjennom `Construction` og dermed `auto_name`. [kode]
- Tester: `setika-geo` `naming::tests::lines_start_at_l_and_functions_at_f` (rekka og omløpet) og
  `setika-api::it line_names` (`Tangent(2, x^2)`, `Linje(…)`, `y = 2x + 3` heter `l`, og `f(x) := x^3` gir ingen
  feil etterpå; linje i rommet heter `l`; tre linjer heter `l`, `m`, `n`). De 31 testene som feilet på navnet, er rettet per påstand (eksplisitte navn som `g := Tangent(…)` står), golden-fila
  (`UPDATE_GOLDEN=1`, bare navn endret), registeret (13 eksempler) og hjelpesidene (`grafikk`, `tangent`,
  `uttrykk-eller-funksjon`, `vektorer-rommet`, `verktoy-graf`, `verktoy-linje`, sju kommandosider),
  `ui/src/generated/hjelp.json` (`UPDATE_HJELP=1`), `ui/e2e/cas-tools.test.mjs`. Prosaen om tangentverktøyet
  (`hjelp/tangent.md`, `hjelp/verktoy-graf.md`) sier nå `l := Tangent(A, f)`.
- Kjørt: `cargo nextest run --workspace` (2978 tester, grønn etter rettingene), doc-tester for `setika-geo` og
  `setika-api`, clippy `-D warnings`, fmt, `pnpm -C ui build`, `e2e:files` for de 10 filene `affected.mjs` ga
  (110/110), 16 e2e-filer til som lager linjer (a11y, app, cas-review, custom-tools, layout-ux, lists-vectors,
  probability, pupil-ux, python-*, regresjon, sheet, space, to-flater: 278 ok, 0 feil, 3 hoppet over), `pnpm -C ui smoke`
  (bestått) og `pnpm -C ui e2e:app` (52 ok, 0 feil). `rad_runner`: `Tangent(2, x^2)` → `l: y = 4*x - 4`, `Linje(A, B)` →
  `l: y = 2*x`, `y = 2x + 3` → `l`, `(1, -2, 3) + t*[2, 0, 1]` i rommet → `l = …`, og `f(x) := …` virker etter hver.

## Funn

- [kode] Et automatisk linjenavn kan ta et navn eleven skriver senere: to rader uten navn gir `l` og `m`, og en
  senere `m := …` gir `cas.alreadyDefined` (tre tester skrev `m`/`n` etter linjer uten navn og ble endret til andre
  navn). `rad_runner`: tre linjer uten navn, så `n := 5`, gir «n er alt definert i rad 3.»; `Løs(n^2 = 4)` gir
  `n = -2 ∨ n = 2` (linjen `n` brukes ikke). Samme slags kollisjon fantes før med `f`, `g`, `h`. Ikke rettet; hører til resten av E144 (et automatisk
  navn som tar et navn eleven skriver senere, også `(1, 2)` fulgt av `A := (5, 5)`).
- [kode] `docs/gjenstar.md` E144: D362-delen er bygget; resten (punktnavn, se over) står. PL eier fila og er ikke
  endret her.

## Veier prøvd og forkastet

- Rekka `l, m, n, o, p, …` (dagens `LOWER` fra `l`): ga `o` (ligner `0`) og etter hvert `r`, `s`, `t`, `u`, `v`,
  `w`, som kolliderer med parametre og vektorer.

## Neste

Ingenting; klar for fletting.
