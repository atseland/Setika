# Spor `bygg` (KR3, KR6, KR4, KR5, KR8, KR9, KR13)

Worktree: `t3/setika-udir-build`. Brief fra PL 2026-12-19.

## Ferdig

- **KR3** Byggesjekk `ui/scripts/check-offsite.mjs` kjøres sist i `pnpm build` (på `dist`) og `pnpm build:web`
  (på `dist-web`). Leser tekstfilene i bygget og feiler på en adresse til en annen vert der den kan hentes (egen streng
  i JS/JSON/HTML, `url()` og `@import` i CSS). Unntak per vert og fil med grunn i `ALLOWED`.
  - Test: `ui/unit/check-offsite.test.mjs` (konstruerte brudd: skript, stilark, font, bilde, fetch, Pyodide, JSON).
  - Konstruert brudd i ekte bygg: `<link href="https://fonts.googleapis.com/...">` i `dist-web/index.html` → exit 1.
  - Kjøretid: `ui/e2e/web-domene.test.mjs` (`pnpm -C ui e2e:web e2e/web-domene.test.mjs`): ingen forespørsel ut av
    domenet og ingen informasjonskapsler fra sidelast, CAS-rad, Python med numpy/scipy/matplotlib og forhåndshenting.
  - CSP i `src-tauri/tauri.conf.json` er ikke endret (`connect-src` har `ipc: http://ipc.localhost`, som Tauri trenger;
    å fjerne den for webappen krever Caddyfile først, se rapporten).

## Pågår

KR6.

## Forkastet

- Grep etter alle `https?://` i bygget: 600+ treff i lisenstekster (crates.io, apache.org). Sjekken ser bare på
  adresser som står alene i en streng eller i CSS.
