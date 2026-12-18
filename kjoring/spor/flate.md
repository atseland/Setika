# Spor `flate` (langkjøringen 2026-12-18)

Gren: `t3/revise-toolbox-row-menus`. Punkter i rekkefølge: (1) radmenyen og menyene (K2, C2, K4,
F2, F3), (2) Skjæring med y-aksen og Vinkel med to vektorer, (3) verktøylinja, (4) vektorgruppa
(Q57, F1), (5) Q60-bryteren. Tillegg fra PL: S1 (ekte minustegn i `cas.undefinedAt` o.l.), S2
(ikke overstreket øye på rader som ikke kan ha graf).

## Ferdig (commit «flate: radmeny, Flere, S1, S2, Q60, y-aksen og Vinkel»)
- Punkt 1: «Neste steg» fjernet (`CasNextSteps.tsx` slettet). Radmenyen (`casRowMenuItems` i
  `CasRowExtras.tsx`, `ContextMenu` i `CasPanel.tsx`) åpnes med høyreklikk, Shift+F10 og langt
  trykk (`CasRow.tsx`). Hjelpeknappene ved inntastingen i `CasComposerHelpers.tsx`, «Flere» =
  Forenkle, Utvid, Deriver, Bytt. Forslag, Dupliser og Kopier som tekst fjernet i UI, API, RPC og
  kontrakten. E2e skrevet om (subagent), ikke kjørt ennå.
- S1: `setika_expr::display_text` (ekte minus) i `cas.undefinedAt`, `dist.notWhole` og
  `cas.inequalityParameterSign`. Tester: `display_text_uses_a_true_minus`,
  `domain::undefined_at_shows_a_true_minus`, `written_definition::an_undefined_value_says_where`.
- S2: DTO-feltet `no_graph` (var `number_only`); test `rows_without_a_graph_have_nothing_to_show`.
- Q60: bryteren «Vis med sentrum og radius» i `SettingsProperties.tsx`.
- Punkt 2: Vinkel tar to vektorer (`slots.rs`, test `the_angle_tool_takes_two_vectors`).
  Skjæring tar y-aksen før/etter grafen eller ved klikk på skjæringspunktet (`pointer.ts`
  `onYAxis`, `CasTools.ts` `chooseGraph`), gir `SkjæringYAkse(f)`. E2e i `cas-tools.test.mjs`.
- Kontroller: nextest for api/geo/num/cas/expr grønn, clippy workspace, check, doc, build, unit.

## Pågår
- E2e-filene for punkt 1 og 2 (se `pnpm -C ui affected`).

## Avtaler med PL
- Q1: en rad uten objekt åpner ingen meny (PLs valg, i CASrad-README).
- Q2: halen flyttes til `ui/src/components/toolbar/`; i `Workspace.tsx` bare `trailing` ut og
  `SharedActions`, `DrillButton`, `ICON` fjernet. `ui/src/state/layout.ts` (`PRESETS`) er min.

## Forkastet
- Statustekst for y-aksen i «work.function»/«work.second»: står i `Workspace.tsx` (ikke min), og
  dagens tekster passer.

## Utelatt (til rapporten)
- Geo-motorens `suggest.rs`, `Construction::duplicate` står igjen, bare brukt av geo-tester.
- x-aksen i Skjæring (Nullpunkter dekker det).

## Neste handling
Kjør e2e for punkt 1–2, så punkt 3 (verktøylinja).
