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

- **VoiceOver** (`pnpm -C ui a11y:voiceover`, ekte app): 13/13 2026-12-19 (12/12 før Løs-flyten). Nytt: Innstillinger (tittel,
  fokus tilbake med Escape) og sjekk av at feltnavnet ikke har SSML-merker (B2). Feilmeldingsflyten
  godtar nå «Ikke definert» (teksten var endret på `main`). Sjekklista i `docs/universell-utforming.md`
  er krysset av for det som er kjørt, og et NVDA-avsnitt er lagt til.
- **`pnpm -C ui e2e:app`** grønn etter rettingene.
- **Skjermbilder** (lyst tema, webappen): `kjoring/skjermbilder/KR7/profil-320px.png`,
  `gjenoppretting-fokus-paa-forkast.png` (`SKJERMBILDER=1 pnpm -C ui e2e:web e2e/a11y-web.test.mjs`).

- **Tilgjengelighetserklæring:** utkast i `docs/tilgjengelighetserklaering.md` (kildene: uutilsynet.no,
  forskriften § 2 og § 4e). Plikten ligger hos skolen/kommunen; Setika kan levere en
  leverandørvurdering i Tilsynets leverandørportal (krever eierens org.nr. og ID-porten).
- **Flettet inn `main`** (bygg, f00bb151) uten konflikter. Etter flettingen grønt:
  `e2e:files` a11y, a11y-axe, cas-rows, cas, mattefelt 121/121; `e2e:web` a11y-web, web-profil 9/9;
  `pnpm -C ui unit` 210/210; `pnpm -C ui build`. `a11y-web` er rutet i `affected.mjs` (web-linja) og
  `NOT_ROUTED`.
- **Sluttkjøring etter e73a18ff** (B2-test i skyggetreet, fokus når én av flere kopier forkastes,
  WCAG-tabell per kriterium, B12): `e2e:files` a11y-axe, a11y, app, cas-review, cas-row-sliders,
  cas-rows, cas, files, pupil-ux, shell, mattefelt 165 ok/0 feil; `smoke:web` 11/0;
  `SKJERMBILDER=1 e2e:web` web, web-lagring, web-pyodide, web-profil, web-domene, a11y-web, a11y-axe,
  a11y 154/0; `pnpm -C ui e2e:app` 51/0; `pnpm -C ui a11y:voiceover` 13/13 (ny flyt: Løs(x^2 = 4));
  `e2e:files e2e/a11y.test.mjs` 29/29 etter at debug-utskriften ble fjernet.
  Skjermbildene for KR10/KR11 ble skrevet på nytt av samme kjøring; de er ikke mine og er ikke committet.
- **Flettet inn `main` (f83cbd16)**: motoren (riktighet), feilkoder, Caddy, ⌘M-testen. Etterpå:
  `pnpm -C ui build` grønn; `e2e:files` a11y-axe, a11y, cas, cas-rows 117/0; `pnpm -C ui e2e:app`
  51 ok/1 feil: `tekstsvar.test.mjs` «⌘M … minimerer ikke vinduet» (System Events: «Can't get window 1»
  rett etter at `count of windows` var ulik 0, altså fortsatt kappløp etter a1e5a61a). Testen og
  rettingen er fra `main`, ikke fra dette sporet; meldt til PL. Før flettingen var `e2e:app` 51/0.

- **Rettingsrunden (PL, review fra Astra)**, flettet inn `main` 8e0f83d8 først:
  - F1: «Behold» får fokus etter «Forkast …», så gjentatt Enter ikke forkaster (`TabRecoveryDialog.tsx`).
  - F2: MathLive har bare engelske taleregler; 3.1.2 er merket ikke oppfylt (B13) i bruddlista og erklæringen.
  - F3: VoiceOver-flyten for Innstillinger sjekker at dialogen er åpen med fokus, og hvor fokus går etter Escape.
  - F4: gjenopprettingen og bekreftelsen kjøres med axe i begge temaer; påstanden i erklæringen og B5 er avgrenset.
  - B6: statusområdene står fast (7 komponenter), `[role="status"]:empty` er visuelt skjult (`styles.css`).
  - B10: test av tekstavstand i alle seks visninger, ingen brudd. B14 (1.4.13): tipsene kan holdes og lukkes med Escape fra hvor som helst (`tips.ts`, `components.css`).
  - B12: kandidatfeilen knyttet til feltet. Lenke til erklæringen i «Om Setika» via `NOTICE`. `affected.mjs`: TabRecoveryDialog og ExamProfile rutes også til webappen.
  - Kjørt: `e2e:files` (21 berørte filer) 329 ok/1 feil (settings: lenken matchet to adresser, rettet; settings alene 24/24 etterpå),
    `a11y` + `cas-tools` 62/62, `a11y:voiceover` 13/13, `e2e:app` 52/52, `smoke:web` 11/0, `e2e:web` (6 berørte filer) 90/90.

## Forkastet
- `focusMainInput()` med blur/focus for MathLive: MathLive tror feltet har fokus etter et (syntetisk)
  fokustap i vinduet, og `focus()` gjør da ingenting. Løst i stedet med banneret som reserve.

## Neste
- Rapport til PL (`cargo clean` kjørt).
- Hopplenken med VoiceOver lot seg ikke prøve med WebDriver (JS-fokus er ikke et ekte Tab); NVDA har
  prøvd den med ekte tastetrykk.
