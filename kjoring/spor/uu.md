# Spor `uu` (KR7)

Gren `t3/wcag-accessibility-review`, worktree fra `main` a08798c7. Eier: raden `uu` i `kjoring/plan.md`.

## Ferdig
- **Kartlegging** (2026-12-19): `a11y-axe` + `a11y` i Chromium 69/69; i webmodus grønne bortsett fra
  scenariet «Dialog gjenoppretting», som bruker `test_restart` (finnes ikke i webappen; hoppes nå over
  der og dekkes av `a11y-web`). Bruddlista B1–B11 står i `docs/universell-utforming.md`.
- **Rettet med test:** B1 (rolle på CAS-rader, `CasRow.tsx`), B2 (SSML-merker i feltnavnet,
  `ui/src/cas/mathlive.ts`), B3 (fokus etter eksamensvarselet, `ExamBanner.tsx`), B4 (fokus i
  gjenopprettingen, `TabRecoveryDialog.tsx`). Ny fil `ui/e2e/a11y-web.test.mjs`; `check` eksportert fra
  `a11y-scenarios.mjs`; 320 px-testen dekker nå også Regneark og Python.
- **Tester grønne:** `pnpm -C ui e2e:files e2e/a11y.test.mjs` 29/29; `e2e:files` a11y-axe, app, cas-review,
  cas-row-sliders, cas-rows, cas, files, pupil-ux, shell, mattefelt 136/136 (1 hoppet over);
  `e2e:web e2e/a11y-web.test.mjs e2e/web-profil.test.mjs e2e/a11y-axe.test.mjs` 47/47 (4 hoppet over);
  `pnpm -C ui build` grønn.
- **NVDA** 2026.3.2 (flyttbar kopi) i Windows-VM-en mot `https://cas.lektorseland.no/app/` og
  `?profil=matematikk` i Edge, med ekte QEMU-tastetrykk og talen lest fra NVDAs logg (nivå 12). Det som
  ble prøvd: hopplenken, CAS-feltet, `1+1` og svaret, kandidatnummerdialogen, toppfeltet. Funnet B2 kom
  derfra. Skriptene ligger utenfor repoet (`/private/tmp/claude-501/uu/nvda/`). Prøvd mot den utrullede
  `main` (før rettingene her).

## Forkastet
- `focusMainInput()` med blur/focus for MathLive: MathLive tror feltet har fokus etter et (syntetisk)
  fokustap i vinduet, og `focus()` gjør da ingenting. Løst i stedet med banneret som reserve.

## Neste
- VoiceOver-sjekklisten (`a11y:voiceover`), tilgjengelighetserklæringen, skjermbilder i
  `kjoring/skjermbilder/KR7/`, flette inn `main`, `cargo clean`.
