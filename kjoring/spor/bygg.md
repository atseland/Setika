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

- **KR6** `rust-toolchain.toml` (1.100.1, wasm32, rustfmt, clippy); `mise.toml`: node 26.15.1 og
  `idiomatic_version_file_enable_tools = ["rust"]` (mise satte `RUSTUP_TOOLCHAIN=stable`, som gikk foran fila);
  `ui/package.json`: `packageManager: pnpm@12.30.1`. `ui/scripts/build-web.mjs` skriver om `~/.cargo` til `/cargo` i
  wasm-en (`--remap-path-prefix`; `trim-paths` er ikke stabil). `ui/scripts/checksums.mjs` skriver `SHA256SUMS` og
  `versjon.json` sist i `build:web`; `pnpm sjekk:web <adresse>` sjekker en kopi; test `ui/unit/checksums.test.mjs`.
  - Målt: to bygg av c6b96120 fra rene kloner i hver sin mappe og `CARGO_TARGET_DIR`: like `SHA256SUMS` for alle 99
    filer (110 s og 101 s). Før omskrivingen hadde wasm-en 192 stier `/Users/mainframe/.cargo/registry/...`.
- **KR4** Basisstien virker: `ui/e2e/web-domene.test.mjs` kjører under `/v/V26/` (`serve-web.mjs --base`).
  Math-RAG: grenen `setika-kr4-kr5` (59baea0), laget uten worktree (vakta: 3 av 3) med git-plumbing; `main` og
  arbeidskopien der urørt. `publish-setika.sh --lock V26`, `--start` rører ikke `v/`, Caddy `@app path /app/* /v/*`
  og `@locked` (immutable). `caddy validate` (caddy:2.11.9) OK; headerne prøvd i lokal Caddy-container.
- **KR5** `docs/drift.md`; `pnpm -C ui pakke:web` lager `ui/dist-pakke/setika-web-<commit>.tar.gz`.

- **KR8** `ui/scripts/check-i18n.mjs` først i `pnpm build` og `build:web`: engelsk lik bokmål feiler (46 nøkler med
  vilje like i `SAME_IN_EN`); nynorsk med et bokmålsord fra `BOKMAL` feiler (43 ord, hentet fra ord som er byttet ut i
  de oversatte parene og aldri står i en oversatt nn-tekst). Gjelder også `errors/`. Rettet i `nn.json`:
  `probability.param.mu`, `probability.view`, `view.title`, `python.custom.off`, `animation.from`,
  `animation.fromDegrees`. Test `ui/unit/check-i18n.test.mjs`; sjekken ga 6 treff på `main`-versjonen av `nn.json`.
  Avvik fra briefen: lista over like nn-tekster ville hatt 770 oppføringer (665 + 105), så nn sjekkes med ordliste.

- **KR9** Seksjonen «Personvern» i «Om Setika» (`AboutDialog.tsx`, `privacy.*` på nb, nn, en), `docs/personvern.md`
  med bevis per påstand. E2e: `settings.test.mjs` «viser NOTICE … i «Om Setika»» sjekker overskrift og tre påstander;
  `web-domene.test.mjs` sjekker informasjonskapsler. Live 2026-12-19: `/` og `/app/` uten `Set-Cookie`. Forbehold i
  teksten: Caddy fører tilgangslogg (IP, tid, sti, nettleser). Skjermbilder: `kjoring/skjermbilder/KR9/` (lyst tema,
  webappen, agent-browser).

- **KR13** `PRELOAD = ["numpy", "matplotlib"]` (`ui/src/python/pyodideFiles.ts`); `worker.ts` uendret (lasting ved
  import fantes). Tester: `unit/pyodide-files.test.ts`, `e2e/python-packages.test.mjs` (test 1 logger tiden og sjekker
  at scipy ikke er lastet; «Stopp av elevkode under bakgrunnslasting lar scipy fullføre» fjernet, den forutsatte
  bakgrunnslasting), `e2e/web-pyodide.test.mjs` (sparemodus: scipy hentes ikke), `e2e/web-domene.test.mjs`
  (`import scipy` i webappen). `docs/python.md` oppdatert.
  - Målt: bakgrunnslastingen er 16,9 MB i stedet for 32,8 MB (scipy-hjulet 15,9 MB). Tid lokalt (desktop-e2e, én
    kjøring hver): 1154 ms før, 1143 ms etter, altså ingen forskjell når filene ligger på disk. Webappens
    forhåndshenting lokalt: 3224/3201 ms (styrt av 3 s forsinkelse). Gevinsten er nedlasting og minne på skolenett.

- **CI-låsing (følge av KR6):** arbeidsflytene brukte pnpm 12.25.1 og Rust `stable`. Nå leser
  `pnpm/action-setup` `ui/package.json` (`package_json_file`), og `dtolnay/rust-toolchain@1.100.1`. Ikke kjørt
  (ingen CI i kjøringen). `ui/pnpm-lock.yaml` fikk bare pnpm-dokumentet øverst (følge av `packageManager`).
- **Sluttsjekk etter fletting av `main`** (alt grønt): `cargo fmt --check`, `cargo clippy --workspace --all-targets
  -D warnings`, `pnpm -C ui unit` (200), `build`, `build:web`, `smoke:web`, `smoke` (11), `e2e:app` (52),
  `e2e:web` web/web-lagring/web-pyodide/web-domene (78), `e2e:files` med de 23 filene `affected` ga (238 bestått,
  3 hoppet over). Logger under `<git-common-dir>/testkjor/`.

## Pågår

Ingenting. Venter på PL.

## Ikke verifisert

- `import scipy` i den ekte appen: `e2e:app` importerer ikke scipy; sett i desktop-e2e og webappen.
- KR6 på tvers av OS (bare macOS målt). Caddy-loggen (KR9) bare lest i Caddyfile, ikke på serveren.

## Forkastet

- Grep etter alle `https?://` i bygget: 600+ treff i lisenstekster (crates.io, apache.org). Sjekken ser bare på
  adresser som står alene i en streng eller i CSS.
