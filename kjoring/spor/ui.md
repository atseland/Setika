# Spor ui (bølge 2)

Gren `t3/ui-accessibility-graphics-fixes`. Punkter: S11; E80 rest; E48; E84; E85 (2)–(4); E40; E38 (23); E47; E74; E67.

## Ferdig

- S11, verktøyet: `pnpm -C ui e2e:dev e2e/<fil>.test.mjs …` bygger utviklingsbygget (`build:dev`, umasert, `dist-dev/`)
  og kjører e2e med `E2E_SOLID_DEV=1`: Solid-diagnoser (`[KODE] …` i `console.warn`) regnes som feil i konsollen,
  med stakk (`ui/e2e/harness.mjs`). Vakta (`.claude/hooks/agent-guard.sh`) godtar `e2e:dev` med filnavn, som `e2e:web`.
- S11, rettede kilder (runde 1–2): `patterned`/`patternMarks`/`patternLookup` i `shared/a11y.ts` (2D og 3D leser merkene i
  beregningen), køarbeid i `backend/transport.ts` kjøres `untrack`, Toasts, CasController-utkast, GraphicsView-kamera,
  MathField `known`, innstillingsdialogene (øyeblikksbilder ved åpning), ContextMenu, RenameDialog, Panelhode, Header,
  `snapshot.ts` (`calm`), `layout.ts` `setApp`, `prefs.ts` `saveAppSettings`, SpaceView-teksten for valgt objekt.

## Pågår

- S11: Python-filene (`components/python/`, eies av `fil`) gir fortsatt advarsler; spurt `fil` 2026-12-17.
- Ny dev-runde over flere flyter.

## Valg

- Lesing som er et bevisst øyeblikksbilde (dialog som åpnes, kø-oppgave som sendes senere), pakkes i `untrack` med
  kommentar. Lesing som skal følge kilden, flyttes til effektens beregning. (sporets forslag)

## Neste

E-punktene etter S11.
