# Plan for langkjøringen 2026-12-18

Eier av fila: prosjektlederen (PL). Mandatet står øverst i `CLAUDE.md`. Valg og begrunnelser står i `logg.md`.

Utgangspunkt for «Ferdig når» punkt 1: «Neste byggerunde» i `docs/gjenstar.md` ved commit `103309e3`: D338–D347 i
`docs/beslutninger.md` og T34–T38. Rekkefølge (C4): T35 før Tangent i Graf (D344); T37 inngår i D338.

## Avhengigheter

```
motor (T38 → T35 → T36, T34, D345, D344 K1) ──┐
                                               ├─→ flate (D344 uten K1) ──┐
deloppgave del A (bokstavlista + D347) ────────┤                          │
   └─ del B (D343 Python)                      └─→ sannsynlighet (D340, D346, bildeposten fra D341)
besvarelse (D341, besvarelsesdelen av D347 og D343) ─────────────────────────┴─→ klikk (D342)
data (D338 + T37, D339) står fritt og fyller første ledige plass.
```

## Sporene

Høyst 3 spor samtidig. Hvert spor: én hovedagent (Opus 5.5, effort `medium`) i egen worktree via `delegate_task`
(`isolation: worktree`). Sporet fører `kjoring/spor/<spor>.md`. Et spor starter når forgjengerne det trenger, er
flettet i `main`; da lager `delegate_task` worktreen fra siste `main`.

### Bølge 1 (start nå)

| Spor | Punkter, i denne rekkefølgen | Eier (filer og mapper) |
|---|---|---|
| `motor` | T38 (minustegn foran brøken, også i definisjoner, C3); T35 (`t(x):=Tangent(4,f)`), lever hashen straks; T36 (kjeglesnitt på standardform); T34 (melding ved henvisning til deloppgavemerke); D345 (H1 definisjon som skrevet, hull i grafen, «Ikke definert for x = …», B1 fjern `cas.domainLost`, B2 beholdes); D344 K1 (uttrykk i én variabel uten navn og graf) | `crates/setika-cas/` med `LIMITATIONS.md`, `crates/setika-expr/` med `commands.rs`, `crates/setika-num/`, `crates/setika-geo/` (utenom `sheet.rs`), `crates/setika-api/src/cas/`, `command/`, `result.rs`, `format.rs`, `solve_note.rs`, `dto.rs`, `errors.rs`, `render/draw.rs` og `render/shapes.rs` (hullet i figuren), `ui/src/canvas/` og `ui/src/graphics/` (hullet), `ui/src/components/math/` utenom `Komponist.tsx`, feilkodene `ui/src/i18n/errors/` (endre og fjerne), `ui/src/generated/`, `docs/inntasting.md`, `docs/en-flate.md` |
| `deloppgave` | **Del A:** felles bokstavliste-komponent (D343, D346, D347 bruker den, C1 «i bruk» per flate), D347 i CAS («Start deloppgave ▾», markert neste bokstav, Enter, Alt+D, `d)` på rad virker fortsatt). Del A meldes til PL som egen leveranse og flettes før del B er ferdig. **Del B:** D343 (T28) Python-program og deloppgaver, ▶/■ i kodepanelet, «Slett programmet» med «Angre», eksportnavn | Del A: ny komponent i `ui/src/components/common/`, `ui/src/components/cas/CasComposer.tsx`, `CasController.ts` (til del A er flettet), `ui/src/components/math/Komponist.tsx`, `ui/src/cas/keyboard.ts` (til del A er flettet). Del B: `ui/src/python/`, `ui/src/components/python/`, `crates/setika-api/src/panels/python.rs`, `python_graphics.rs`, `crates/setika-doc/src/python.rs`. Hele bølgen: designsystemet (`ui/src/design/*.css`, `ui/src/components/common/Icon.tsx`, `docs/design/system/`) |
| `besvarelse` | D341 (T18) hele, utenom bildeposten fra Sannsynlighet (sporet `sannsynlighet`) og klikk i tekstsvar (D342); fra D347: besvarelsen og PDF-en viser bare deloppgaver med merke, «Ingen deloppgaver ennå.»; fra D343: program uten bokstav under oppgaveoverskriften; Q28 (R² ikke med ved regresjon) | `ui/src/answers/`, `ui/src/components/answers/`, `crates/setika-api/src/assignments/` (deloppgavekoden), `crates/setika-api/src/render/` utenom `draw.rs` og `shapes.rs`, `crates/setika-doc/` utenom `python.rs`, `ui/src/components/app/` (`TaskTabs.tsx`, `Workspace.tsx`), `ui/src/App.tsx`, `ui/src/document/`, `ui/src/web/pageImages.ts` |

### Bølge 2 (startes etter hvert som plass og forgjengere er klare)

| Spor | Punkter | Starter når | Eier |
|---|---|---|---|
| `flate` | D344 utenom K1: K2 radmenyen (høyreklikk, Shift+F10, langt trykk, punkter etter radtype), C2 to menyer, K4, «Neste steg» fjernes, Skjæring med y-aksen, vektorgruppa og -verktøyene (planet og rommet), verktøylinja (rekkefølge, Graf-gruppa, Tangent fra Graf med ett klikk, Regresjon ved Vis grafikken, Steg for steg til «Visning», kompakt form under 1024 px), bryteren «Vis med sentrum og radius» i Innstillinger | `motor` (T35) og `deloppgave` del A er flettet | `ui/src/toolbox/`, `ui/src/components/toolbar/`, `ui/src/components/cas/` og `ui/src/cas/` (utenom det `klikk` får senere), `ui/src/components/settings/`, `ui/src/components/view/`, `ui/src/graphics/`, `ui/src/space/`, `ui/src/canvas/`, `crates/setika-api/src/toolbox.rs`, `session/tools.rs`, `settings.rs`, `crates/setika-geo/` og `crates/setika-space/` (verktøyene), `commands.rs`, feilkodene og DTO-ene når `motor` er flettet |
| `sannsynlighet` | D340 (T29), D346, og bildeposten fra D341 (grafikkfeltet erstatter posten fra «Sett inn i besvarelsen») | `deloppgave` del A er flettet | `ui/src/components/probability/`, `ui/src/probability/`, `crates/setika-api/src/probability/` med `post.rs`, `probability.rs`, `hypothesis.rs`; `crates/setika-doc/src/model.rs` for tilstanden per deloppgave når `besvarelse` er flettet (før det: be PL) |
| `data` | D338 (T20) regresjon i tre steg med T37; D339 (T24, T25) regnearkets verktøylinje og diagramgalleri | første ledige plass | `ui/src/components/sheet/`, `ui/src/sheet/`, `crates/setika-api/src/panels/regression.rs`, `panels/sheet/`, `sheet.rs`, `stats.rs`, `table.rs`, `crates/setika-sheet/`, `crates/setika-geo/src/sheet.rs` |

### Bølge 3

| Spor | Punkter | Starter når | Eier |
|---|---|---|---|
| `klikk` | D342 (T7) klikk på svar: motoren sender delene av svaret, klikkflater i CAS-svar, tastaturet (Alt+↑ osv.), skjermleserteksten, også i tekstsvar som ferdig formel | `motor`, `besvarelse` og `flate` er flettet | `crates/setika-api/src/cas/` og `result.rs` (svardelene), DTO-ene, `ui/src/generated/`, `ui/src/components/cas/ResultLines.tsx`, `CasRow.tsx`, `ui/src/cas/keyboard.ts`, formeldelen av tekstsvaret i `ui/src/components/answers/` |

## Delte filer

- **Kommandoer, DTO-er og genererte filer:** `commands.rs`, `dto.rs`, feilkodene og `ui/src/generated/` eies av `motor` i bølge 1 og av `flate` eller `klikk` etterpå. Et spor kan endre DTO-er i filer det eier selv; `ui/src/generated/` lages alltid på nytt med `UPDATE_TS=1 cargo test -p setika-api --test contract` etter fletting, aldri flettet for hånd.
- **Nye feilkoder:** alle spor kan legge til nye nøkler med eget prefiks i `ui/src/i18n/errors/{nb,nn,en}.json`. Bare eieren endrer eller fjerner.
- **Tekstene `ui/src/i18n/{nb,nn,en}.json`:** nøklene har prefiks per område. Hvert spor endrer og legger til nøkler bare under prefiksene for sitt område (`motor`: `cas.*` om svar og definisjoner; `deloppgave`: `python.*`, `subtask.*`, deloppgavenøkler under `cas.*`; `besvarelse`: `answers.*`, `delivery.*`, `exam.*`; `sannsynlighet`: `probability.*`, `hypothesis.*`; `data`: `sheet.*`, `regression.*`; `flate`: `toolbar.*`, `tool.*`, `settings.*`, øvrige `cas.*`). PL tar flettekonflikter. Se logg (avvik fra «én eier per bølge»).
- **Designsystemet** (`ui/src/design/*.css`, `Icon.tsx`, `docs/design/system/`): `deloppgave` eier i bølge 1. Andre spor kan legge til nye ikoner og nye klasser og skrive README for egne komponenter, men ikke endre det som finnes.
- **Bokstavlista** bygges én gang av `deloppgave` (del A). De andre bruker den og endrer den ikke; trenger de en endring, ber de PL.
- **Deloppgavekoden** `crates/setika-api/src/assignments/`: `besvarelse` i bølge 1. Trenger `deloppgave` en endring der, ber det PL.
- `docs/gjenstar.md`, `kjoring/plan.md`, `kjoring/logg.md`: bare PL. `kjoring/spor/<spor>.md` og `kjoring/skjermbilder/<punkt>/`: sporet.

## Ressurser per spor

- Worktree og gren lages av `delegate_task`. Ingen faste porter: e2e og skjermbilder går gjennom køen
  (`pnpm -C ui e2e:files …`, `e2e:app`, `skjermbilder:app`, `e2e:web`), som tar to kjøringer samtidig.
- Disk: 62 GB ledig ved start, `target` på `main` 13 GB. Vakta nekter nye worktrees under 40 GB. Forrige kjøring
  målte 6,5–8,5 GB `target` per spor etter 25 min, mer med `e2e:app`-bygg. Hvert spor kjører `cargo clean` i
  worktreen når det har committet og meldt ferdig.
- Den ekte appen (`e2e:app`, `skjermbilder:app`): alle UI-spor trenger den for skjermbilder; køen styrer tilgangen.
- Windows-VM-en og hermes: bare PL (sluttserien). Windows krever pushet gren.

## Flyt per spor

1. Les beslutningen og utkastet. Det som er merket «ikke sjekket» i beslutningen, sjekkes i koden først.
2. Test på laveste lag som feiler uten endringen; e2e for nye brukerflyter.
3. Testene i «Tester» i `CLAUDE.md`, skjermbilder (lyst tema) i `kjoring/skjermbilder/<punkt>/` sammenlignet med utkastet, flett inn `main`, meld ferdig med hash.
4. PL: Astra-review av differansen (codex-review), triage, én rettingsrunde, kontroll, utelatt mot briefen, fletting, contract på nytt.
5. PL fører «TIL STEDFORTREDEREN: <punkt>» i loggen for UI-godkjenning og fjerner raden i «Neste byggerunde» når punktet er flettet og godkjent.
6. Etter fletting: G3 og push av `main` (minst etter hver bølge).
