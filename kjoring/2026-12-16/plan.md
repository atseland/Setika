# Plan for langkjøringen 2026-12-16

Eier av fila: prosjektlederen (PL). Mandatet står øverst i `CLAUDE.md`. Valg og begrunnelser står i `logg.md`.

Utgangspunkt for «Ferdig når» punkt 1: E-seksjonen i `docs/gjenstar.md` ved commit `8a0dd1c9` (lik `c4d563e1`
for E). Planen går på delpunkter, ikke bare E-koder: et E-punkt er ferdig først når alle delpunktene er rettet
med test, har en omvei, eller stedfortrederen har godtatt begrunnelsen i `logg.md`.

## Sporene og bølgene

Høyst 3 spor samtidig. Hvert spor: én hovedagent (Opus 5.5, effort `medium`) i egen worktree via
`delegate_task`. Sporet fører `kjoring/spor/<spor>.md`.

### Bølge 1 (gale svar først)

| Spor | Delpunkter | Eier (filer og mapper) |
|---|---|---|
| `cas` | E65 (1)–(3); E43; E35 (1), (2), (5), (6), (7); E85 (1); E42; E38 (7), (16), (20), (27), (29); E62 (6) | `crates/setika-cas/`, `crates/setika-geo/src/symbolic/`, `crates/setika-geo/src/lists.rs`, `crates/setika-expr/` inkl. `commands.rs`, `crates/setika-api/src/cas/` (utenom `cas/rows/measure.rs`), `ui/src/generated/` |
| `stat` | E24 (alle ledd, også `Binomisk` med fire argumenter og de utelatte: binomisk test som valg, `Histogram(rådata, grenser)`, ikke-heltall k); E37 (1)–(5); E44 (1)–(4); E56; E38 (15), (19), (25); E80; E81; E82 | `crates/setika-num/`, `crates/setika-sheet/`, `crates/setika-geo/src/sheet.rs`, `crates/setika-api/src/panels/sheet/`, `crates/setika-api/src/probability/`, `ui/src/sheet/`, `ui/src/probability/` |
| `geo` | E34 (1)–(6) (siste ledd i (6) er galt svar); E61 (1)–(11), særlig (9b); E22; E21; E57; E64 (6); E38 (18); E83 | `crates/setika-geo/` (utenom `sheet.rs`, `symbolic/`, `lists.rs`), `crates/setika-space/`, `crates/setika-api/src/cas/rows/measure.rs`, `ui/src/graphics/`, `ui/src/space/`, `ui/src/canvas/` |

`geo` startes først når `target` i de to første er målt (se Ressurser).

### Bølge 2

| Spor | Delpunkter | Eier |
|---|---|---|
| `cas2` | E90 (galt svar, først); E85 (3), E40 (1), (2), (7), E38 (23) (fra `ui`, sist); E21 (2), (3); E92; E20a; E20b; E33; E45; E46 (N4); E55; E58; E59; E63; E64 (1)–(5), (7); E62 (2)–(5), (7); E61 (3), (5), (7)–(11); E51; B33 (koden og `en-flate.md`) | `crates/setika-cas/`, `crates/setika-expr/` med `commands.rs`, `crates/setika-geo/` (utenom `sheet.rs`), `crates/setika-num/`, `crates/setika-api/src/cas/`, `ui/src/generated/`, feilkodene (endre og fjerne), `docs/inntasting.md`, `docs/en-flate.md`, `crates/setika-cas/LIMITATIONS.md` |
| `fil` | E26; E36; E60; E86; E87; E89; E38 (4), (21), (22); E73 (1)–(3) | `src-tauri/`, `crates/setika-doc/`, `crates/setika-web/`, `crates/setika-api/src/storage/` og `render/`, `ui/src/web/`, `ui/src/python/`, `ui/src/components/python/`, `ui/e2e-app/` utenom `skjermleser/`; får bruke `ui/e2e-app/linux/kjor.sh` (hermes) for E73 |
| `ui` | S11; E26 (1), E36 (4), E60 F8 (fra `fil`); E80 (resten, etter stedfortrederens prinsipp 02:15); E38 (23); E40; E47; E74; E84; E85 (2)–(4); E67; E48 | `ui/src/` utenom `generated/`, `web/`, `python/` og `components/python/`; `crates/setika-api/src/panels/` (med `sheet/graphics.rs`) og `assignments/answers.rs`; `crates/setika-sheet/`; `ui/e2e-app/skjermleser/`; `ui/src/i18n/{nb,nn,en}.json` |

E51 og B33 er flyttet fra `ui` til `cas2` (koden ligger i `setika-api/src/cas/`). Trenger `ui` en endring i
CAS-laget (E40 (7), E38 (23)), ber det PL, som legger det til `cas2` eller gir fila når `cas2` er ferdig med den.
Nye feilkoder: `fil` og `ui` legger bare til nøkler med eget prefiks.

### Bølge 3

| Spor | Delpunkter |
|---|---|
| `ytelse` | E10. Eier `setika-api/src/cas/rows/` utenom `figure_answer.rs`, `cas/engine.rs`, `cas/mod.rs`, `session/`, `setika-geo/src/sheet.rs` og `construction/`, `examples/bench_*`, `docs/ytelse.md`. Startet midt i bølge 2. |
| `cas3` | E20a, E20b, E61 (10), E63 (4), E93, E94, E58 (6), E40 (9). Eier `setika-cas/` med `LIMITATIONS.md`, `setika-expr/` med `commands.rs`, `setika-num/`, `setika-api/src/cas/{names,points,sequences}.rs`, `cas/rows/figure_answer.rs`, `result.rs`, DTO-ene, `ui/src/generated/`, feilkodene og `docs/inntasting.md`. Startet midt i bølge 2 (PLs valg). Flettet 07:2x (2d2c486f), pushet 5c134df8. |
| `cas4` | E62 (1), E101, E100, E61 (12), E102, E99, E97. Eier som `cas3`, pluss `setika-api/src/command/`, `solve_note.rs` og `ui/src/components/cas/CalculatorPanel.tsx`; `setika-num/src/sample.rs` er `vektor`s. Får `crates/setika-sheet/` når `ytelse` er flettet. Startet etter `cas3` (PLs valg). Flettet 08:1x (cd0c6323), pushet d44acd18. |
| `rest` | E62 (1) regnearkets `MODE`, E98, E103, regler i `ui/e2e/affected.mjs`. Eier `setika-expr`, `setika-sheet/src/functions.rs`, `statistics.rs`, `aggregate.rs`, `cas/rows/figure_answer.rs`, `result.rs`, `setika-cas`, feilkodene, DTO-ene, `ui/src/App.tsx`, `ui/src/cas/keyboard.ts`, `ui/src/components/cas/`, `ui/e2e/affected.mjs`, `docs/inntasting.md`. Startet 08:2x etter `cas4` (PLs valg). Flettet 595db9a0, pushet 65221bd2. |
| `rest2` | E106, E40 (9); etter `ytelse`: E98 del 2, E105, E104. Eier `setika-cas` med `LIMITATIONS.md`, `setika-expr`, `setika-num` utenom `sample.rs`, `cas/rows/figure_answer.rs`, `cas/names.rs`, `cas/points.rs`, `command/`, `solve_note.rs`, `result.rs`, feilkodene, DTO-ene, `ui/src/components/cas/`, `docs/inntasting.md`; `cas/rows/parse.rs`, `compute.rs` og radnavnene etter `ytelse`. Startet 09:2x (PLs valg). Flettet 02a67d95 (10:44) etter PLs retting av regresjonen fra kontrollen (46ce28db). |
| `draing` | Siste del av E10: hel runde per bilde under draing av punkt og glider i fila med 5 000 objekter (`ui_snapshot` 78 ms median). Eier `snapshot.rs`, `snapshot/`, `ui_snapshot`-delene av `storage/host.rs`, `cas/rows/` utenom `vektor`s og `rest2`s filer, `session/` utenom `tools.rs`, `examples/bench_*`, `docs/ytelse.md`, `ui/src/state/snapshot.ts`, `listChanges.ts`, `ui/e2e/ytelse*`. Startet 10:0x etter stedfortrederens krav (PLs valg). Del 1 (motoren) flettet c250c8d8. Del 2 (CAS-radene og E116) flettet 3241cc01. Tegnelista ble tilbakeført etter måling. |
| `grader` | E114 (gradmodus i `PunktPå`) og E115 (`=` blir `:=` ved draing), med retningen fra stedfortrederen. Eier `setika-geo` `command.rs`, `inline.rs`, `space/command.rs`, `construction/drag.rs`, `cas/rows/point_rows.rs`, `object_rows.rs` og nye testfiler. Startet 12:1x etter stedfortrederens krav. Fristen er ca. 14:05, og blir sporet ikke ferdig, går sluttserien uten det. Flettet 7104e897. |
| `vektor` | E88, E61 (6), E21 (2) punkt på implisitt kurve, E34 rest, E91, E95, E96 (E103 flyttet til `rest` 08:2x). Eier `setika-geo` (utenom `sheet.rs` og `construction/`, men med `construction/drag.rs` og `state.rs`), `setika-space`, `setika-doc`, `setika-num/src/sample.rs`, `cas/rows/curve_points.rs`, `panels/`, `props.rs`, `ui/src` utenom `generated/`, `App.tsx`, `cas/keyboard.ts` og `components/cas/`, designdocs; smal endring i `own_call` i `run.rs`; `cas/rows/source.rs` etter at `ytelse` er flettet. Startet etter `ui`. Review ecd26b99: rettingsrunde F1–F4 startet 10:44. Flettet f6b636f4 etter kontrollen (nei) og PLs retting av F1b (d6203ced). |
| `smaa` | Mindre funn i vanlig bruk etter stedfortrederens råd: E111 (radtekst ved draing av `PunktPå`), E113 (`Vinkel` i radianmodus), E108 (rett-knapp, bare hvis lite). Eier `cas/rows/object_rows.rs`, `curve_points.rs`, `cas/rows/surface.rs`, `sync.rs`, `setika-geo/`, `setika-cas/`, feilkodene og egne tester; `draing`s filer bare etter avtale med PL. Ca. én time; sluttserien venter ikke. Flettet eda97975. Startet 11:07 (PLs valg). |
| PL | B5 (Windows-VM, 100/125/150 %, filvelgeren, E26 (4) «endret på disk» og sikkerhetskopier, E38 (4) NSIS på norsk), sluttserien (punkt 5) |

Fordelingen i bølge 2 og 3 justeres etter bølge 1. Starter et spor i bølge 2 før hele bølge 1 er flettet,
eier det bare filer ingen aktive spor eier.

## Delte filer

- `crates/setika-expr/src/commands.rs` og `ui/src/generated/`: eies av `cas` i bølge 1. Andre spor som trenger
  en ny kommando eller DTO-endring, ber PL; PL legger det inn i rekkefølge. Genererte filer lages alltid på nytt
  med `UPDATE_TS=1 cargo test -p setika-api --test contract` etter fletting, aldri flettet for hånd.
- Feilkodene `ui/src/i18n/errors/{nb,nn,en}.json`: eies av `cas` i bølge 1 (endre og fjerne). De andre sporene
  kan bare legge til nye nøkler med eget prefiks, og PL tar begge sider ved flettekonflikt. Se logg.
- `docs/gjenstar.md`: bare PL. Sporene leverer delpunkt, testnavn og commit-hash; PL fjerner punktet.
- `kjoring/plan.md`, `kjoring/logg.md`: bare PL. `kjoring/spor/<spor>.md`: bare sporet.

## Ressurser per spor

- Worktree og gren: lages av `delegate_task` (`isolation: worktree`). Ingen faste porter: e2e går gjennom køen
  (`pnpm -C ui e2e:files …`, `e2e:app`, `e2e:web`), som tar to kjøringer samtidig.
- Disk: 86 GB ledig etter `cargo clean` på `main` 22:10. Vakta nekter nye worktrees under 40 GB. Hvert spor
  kjører `cargo clean` i worktreen når det har committet og meldt ferdig. Målt `target` per spor etter 25 min: 6,5 og 8,5 GB (uten `e2e:app`-bygg); 71 GB ledig 23:05.
- `e2e:app` (ekte app): høyst ett spor i bølge 1 trenger den jevnlig (`geo`, 3D).
- Windows-VM-en og hermes: bare PL (B5, sluttserien). Windows krever pushet gren.

## Flyt per spor

1. Gjenskap feilen (`gap_runner` eller test) før retting.
2. Rett årsaken, ikke eksempelet. Test på laveste lag som feiler uten rettingen.
3. Testene i «Tester» i `CLAUDE.md`, flett inn `main`, meld ferdig med hash.
4. PL: Astra-review av differansen (codex-review), triage, én rettingsrunde, kontroll, utelatt mot briefen, fletting.
5. Etter siste fletting i bølgen: G3 (pre-push) og push av `main`.
