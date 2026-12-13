# Webappen (W1, fase 1)

SkoleCAS i nettleseren for lærere i åpen beta: samme grensesnitt, motoren som WebAssembly i en Web
Worker. Siden er statisk og trenger ingen server, og dokumentene blir på maskinen. Fase 1 viser at
hele appen virker fra et statisk bygg i Chromium, lokalt. Hosting og domene er ikke bestemt.
Hvordan den er bygget: «Webappen» i [ARCHITECTURE.md](ARCHITECTURE.md).

## Bygge og kjøre

```sh
pnpm -C ui build:web    # ui/dist-web/: siden, Pyodide og motoren (engine/)
pnpm -C ui serve:web    # http://127.0.0.1:4173 (--port, --dist)
```

- `build:web` kjører de samme sjekkene som `pnpm build`, så `vite build --mode web --outDir dist-web`
  og til slutt `ui/scripts/build-web.mjs`: `cargo build -p skolecas-web --target
  wasm32-unknown-unknown --profile web` og `wasm-bindgen --target web` inn i `dist-web/engine/`.
- Det trengs `rustup target add wasm32-unknown-unknown` og wasm-bindgen 0.2.130, som er festet i
  `mise.toml` i rota (samme versjon som craten; `mise install` henter den).
- `serve:web` er bare til lokal bruk og testene, ikke en del av appen. Den sender headerne siden
  trenger: `Cross-Origin-Opener-Policy: same-origin` og `Cross-Origin-Embedder-Policy:
  require-corp` (delt minne for Python og avbryt) og samme CSP som appen (fra `tauri.conf.json`).
  En host må sende de samme.
- Mappen kan ligge hvor som helst på en server (relative stier, `base: "./"`).

## Tester

- `pnpm -C ui smoke:web`: de elleve elevflytene i `ui/e2e/smoke.mjs` mot webbygget, bare Chromium.
- `pnpm -C ui e2e:web e2e/<fil>.test.mjs …`: vanlige e2e-filer i webmodus (`E2E_WEB=1`), gjennom
  køen som `e2e:files`. `e2e/web.test.mjs` har det bare webappen har (avbryt og ny motor etter stopp) og hoppes over
  utenfor webmodus.
- I webmodus starter `ui/e2e/harness.mjs` `serve-web.mjs` i stedet for testserveren, kaller motoren
  gjennom `window.__skolecasRpc` i siden, gir filen testen har valgt (`test_set_dialog_path`) til
  filvelgeren og lagrer nedlastingene i arbeidsmappen.
- Tester som prøver noe webappen ikke har, er merket med `webSkip(grunn)` eller `NO_RELOAD` fra
  harness. Fem hoppes over: verktøybiblioteket i datamappen, to tester av lagring og ny åpning
  (bildetekst; utsnitt og paneler) som venter på tittelen fra filnavnet nedlastingen ikke gir
  tilbake, og to som laster siden på nytt (språk og skriftstørrelse, dysleksi). Testen av skjulte
  objekter stopper før omlastingen. Lagring og ny åpning av bildetekst, utsnitt og paneler er derfor
  ikke prøvd i webappen.

Kjørt 2026-12-13 (Mac mini M5 Pro, headless Chromium): `smoke:web` 11 av 11 på 20 s;
`e2e:web e2e/web.test.mjs e2e/files.test.mjs e2e/settings.test.mjs` 22 bestått, 6 hoppet over
(de fem over og eksamensmodus, som er slått av også i appen), 0 feil.

## Virker

- CAS, grafikk, 3D, regneark, sannsynlighet, kalkulator og Python (Pyodide), som i appen.
- **Avbryt** av en lang CAS-utregning: svaret `cas.cancelled` kom 2–3 ms etter avbruddet (målt
  med en faktorisering som ellers tok 1,1 s). Krever at siden er cross-origin-isolert.
- **Åpne** `.skcas` med nettleserens filvelger (`<input type=file>`), også en fil i et format
  appen avviser (meldingen som i appen). Import av CSV, egne verktøy og Python-filer går samme vei,
  men er ikke prøvd.
- **Lagre, Lagre som og eksport** (prøvd: `.skcas`, SVG, PNG, grafikk som PDF, Markdown og CSV):
  nedlasting under navnet motoren foreslår. GIF og `.skverktøy` går samme vei, men er ikke prøvd.
- **PDF av besvarelsen:** nettleserens utskrift («Lagre som PDF»), med samme sideoppsett som appen
  skriver ut (`delivery.css`). Siden får ikke vite om brukeren lagret, så den melder ikke
  «eksportert». Prøvd: når utskriften starter, står siden i utskriftsmodus med besvarelsens sider.
  Ikke prøvd: PDF-en dialogen lager.
- **Dype uttrykk:** motoren har 64 MB stakk (`.cargo/config.toml`). En sum med 559 ledd (dybde nær
  `MAX_DEPTH`) ble regnet ut; parseren avviser over 100 nivåer med parenteser som før.
- Siden spør før den lukkes med ulagrede endringer.

## Virker ikke (fase 1)

- **Ingenting huskes etter omlasting:** ingen datamappe, så appvalg (språk, tema, skriftstørrelse),
  perspektiver, verktøybibliotek, nylige filer og sikkerhetskopi er borte når siden lastes på nytt,
  og dokumentet også. Språket som er husket i nettleseren (`localStorage`) virker.
- **Lagre gir alltid en ny nedlasting.** Navnet brukeren gir i nettleserens lagringsdialog, når ikke
  appen, så tittelen blir «Uten navn» etter første lagring. File System Access (Chromium) kunne gitt
  navn og lagring til samme fil; ikke brukt i fase 1, fordi `<input type=file>` og nedlasting
  virker i alle nettlesere og i testene.
- **Nylige filer** vises ikke.
- **Etter en panic** starter motoren på nytt fra en kopi tatt 300 ms etter siste endring.
  Angrehistorikken og endringer i de siste 300 ms er borte. Grensesnittet henter da oppgavene på nytt
  (den nye motoren har nye oppgave-id-er). Et kall som alt sto i kø, kan feile én gang med
  «Oppgaven ble byttet». `web.test.mjs` prøver omstarten ved å la workeren melde `crashed`, både
  uten kall underveis og midt i et kall (to ganger innen to sekunder); en ekte panic er ikke prøvd: release-bygget har ingen kommando som gir panic, og ingen inntasting som ga
  stack overflow ble funnet.
- Eksamensmodus (slått av også i appen) og Python-selvtesten finnes bare i appen.
- **Bare Chromium er prøvd.** Firefox og Safari er ikke testet.

## Målinger (2026-12-13)

| | |
|---|---|
| `engine/skolecas_web_bg.wasm` | 12,1 MB (4,3 MB med gzip -9) |
| `engine/skolecas_web.js` (lim fra wasm-bindgen) | 16 kB |
| Hele `dist-web/` | 85 MB, av det Pyodide 58 MB (lastes bare når Python åpnes) |
| Bygging av motoren (`--profile web`, LTO, varm cache) | ca. 35–50 s |
| Første CAS-svar (`Løs(x^2-2=0)`) fra siden åpnes | 139–164 ms (lokal server, headless Chromium, ny nettleser hver gang) |
| Vanlig CAS-rad etterpå | 1–15 ms |

Over nett kommer nedlastingen av wasm-fila i tillegg; den er ikke målt.
