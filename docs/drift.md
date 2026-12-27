# Drift: hoste Setika selv og bekrefte at kopien er lik

For Udir, et fylke, en kommune eller en skole som vil kjøre webappen på egen server, ved siden av eller i stedet for
https://cas.lektorseland.no/app/. Kravene står i [udir-krav.md](udir-krav.md): KR3 (ingen forespørsler til andre
domener), KR4 (låste versjoner), KR5 (hosting med reserve) og KR6 (bygg alle kan gjenskape). Det som står her, er
agentens forslag fra langkjøringen 2026-12-19 der ikke annet er sagt.

## Kort

Webappen er statiske filer. Den trenger ingen database, ingen tjenerkode, ingen kontoer og ingen tilgang til andre
domener: motoren (Rust som WebAssembly) og Python (Pyodide) kjører i elevens nettleser. Alt som trengs, er en
webtjener som sender filene med headerne under, over HTTPS.

## 1. Skaff bygget

Enten pakken som hører til en versjon (`setika-web-<commit>.tar.gz`), eller bygg selv fra samme commit:

```sh
git clone https://github.com/atseland/Setika && cd Setika && git checkout <commit>
pnpm -C ui install --frozen-lockfile
pnpm -C ui pakke:web      # bygger ui/dist-web/ og lager ui/dist-pakke/setika-web-<commit>.tar.gz
```

Verktøyene er låst i repoet (KR6): Rust i `rust-toolchain.toml` (rustup henter versjonen selv), Node i `mise.toml`,
pnpm i `ui/package.json` (`packageManager`; pnpm bytter selv) og wasm-bindgen i `mise.toml`. Med
[mise](https://mise.jdx.dev): `mise install` i repoet. Avhengighetene er låst i `Cargo.lock` og `ui/pnpm-lock.yaml`, og
Pyodide i `ui/scripts/fetch-pyodide.mjs` (med sjekksum).

Bygget har to filer for kontroll:

- `SHA256SUMS`: SHA-256 for hver fil i bygget, sortert etter sti, i samme form som `shasum -a 256`.
- `versjon.json`: commit, om arbeidskopien hadde endringer, og versjonene av rustc, Node, pnpm og wasm-bindgen.

## 2. Bekreft at kopien er lik

Samme commit gir samme filer (målt, se under). Sammenlign din `SHA256SUMS` med den som er publisert for versjonen:

```sh
curl -fsS https://cas.lektorseland.no/app/SHA256SUMS | diff - ui/dist-web/SHA256SUMS && echo lik
cd ui/dist-web && shasum -a 256 -c SHA256SUMS          # filene i mappa stemmer med lista
```

Når kopien ligger ute, kan den sjekkes utenfra: hver fil hentes og sammenlignes med lista.

```sh
pnpm -C ui sjekk:web https://setika.eksempel.no/        # mot ui/dist-web/SHA256SUMS
pnpm -C ui sjekk:web https://setika.eksempel.no/ SHA256SUMS-fra-lektorseland
```

Sjekken avviser en tom eller ugyldig `SHA256SUMS` og en liste som mangler `index.html`, `versjon.json`, motoren
(`engine/`) eller Pyodide (`REQUIRED` i `ui/scripts/checksums.mjs`), så den kan ikke si «like» om et halvt bygg.

**Målt 2026-12-19** (macOS, arm64): to bygg av samme commit fra rene kloner i hver sin mappe, med hver sin
`CARGO_TARGET_DIR`, ga like `SHA256SUMS` for alle 99 filene. Stiene til Cargos lager i motorens panikkmeldinger skrives
om til `/cargo` (`ui/scripts/build-web.mjs`), så hjemmemappa til den som bygger ikke kommer med. Ikke målt: bygg på
Linux eller Windows mot bygg på macOS.

## 3. Server filene

Legg innholdet i `dist-web/` (eller pakken) i en mappe på webtjeneren. Stiene i bygget er relative, så mappa kan ligge
hvor som helst (`/`, `/setika/`, `/v/V26/`); e2e-testen `ui/e2e/web-domene.test.mjs` kjører appen under `/v/V26/`.

Headerne webappen trenger, på alle filene i mappa:

| Header | Verdi | Hvorfor |
|---|---|---|
| `Cross-Origin-Opener-Policy` | `same-origin` | Isolering: delt minne for Python (`input()`, Stopp) og for å avbryte en lang CAS-jobb |
| `Cross-Origin-Embedder-Policy` | `require-corp` | Samme. Vises appen i en ramme, må siden rundt også ha begge |
| `Cross-Origin-Resource-Policy` | `cross-origin` | Lar en isolert side på et annet domene, som en prøve i TAO, vise appen i en ramme ([tao.md](tao.md)). Uten den blokkerer nettleseren rammen når siden rundt sender COEP. cas.lektorseland.no sender den (Math-RAG `c40d62d`, eierens ja 2026-12-19) |
| `Content-Security-Policy` | verdien `app.security.csp` i `src-tauri/tauri.conf.json` | Samme regler som i appen: bare eget domene (KR3) |
| `Cache-Control` | `public, max-age=31536000, immutable` på `assets/*` og på filer som finnes under `pyodide/*`; `no-cache` på resten | Navnene under `assets/` og `pyodide/<nøkkel>/` følger innholdet. `index.html` og `engine/` beholder navnet, så nettleseren må spørre hver gang |
| `Content-Type` | `application/wasm` for `.wasm`, `text/javascript` for `.js` og `.mjs`, `application/zip` for `.whl` og `.zip`, `font/woff2` for `.woff2` | Nettleseren nekter WebAssembly og moduler med feil type |

Ingen informasjonskapsler, ingen omdirigering til andre domener og ingen skript fra tjeneren.

**Prøveplattformer (KR15).** `tao.json` i mappa sier hvilke prøveplattformer (TAO eller en annen EPS med Setikas PCI,
[tao.md](tao.md)) som får vise Setika som oppgave med `?tao=1`:

```json
{ "opprinnelser": ["https://eps.eksempel.no"] }
```

En opprinnelse er skjema, vertsnavn og eventuelt port, uten sti og uten skråstrek til slutt, slik nettleseren
skriver `event.origin`. Bygget har en tom liste, så `?tao=1` nekter å starte med en melding til eleven til
verten har lagt inn plattformen. Bare plattformene i lista får dokumentet og PDF-en; eleven og siden rundt kan
ikke endre lista. På cas.lektorseland.no endres den med en commit av `ui/public/tao.json` og en push. Hoster du
selv, bytter du fila i mappa. Da skiller den seg fra `SHA256SUMS`, og `sjekk:web` melder den som endret.

**Med Caddy** er [`deploy/Caddyfile`](../deploy/Caddyfile) hele oppsettet: headerne over, HSTS, `nosniff`, komprimering og
en logg uten spørrestrenger, informasjonskapsler og henvisninger. Den trenger ingenting fra dagens vert:

```sh
SETIKA_DOMENE=setika.eksempel.no SETIKA_ROOT=/srv/setika caddy run --config deploy/Caddyfile
```

Caddy henter sertifikatet selv. CSP-en i fila holdes lik appens av `ui/unit/deploy-caddy.test.mjs`. Prøvd
2026-12-19 med `caddy:2.11.9` i Docker over HTTP på en lokal port: headerne over, `application/wasm` for motoren,
og `sjekk:web` fant alle 99 filer like **[kjørt]**. HTTPS med ekte sertifikat og appen i en nettleser er ikke prøvd mot
denne fila. Med en annen webtjener (nginx, Apache, et CDN) settes de samme headerne der.

Prøv kopien: åpne adressen, regn en CAS-rad, og kjør `import scipy` i Python. Lokalt viser
`pnpm -C ui serve:web` (med `--base /sti/` for en undermappe) de samme headerne.

## 4. Låste versjoner (KR4)

Eierens valg D355 (2026-12-19): bare nyeste versjon hostes nå (`/app/`). Låste versjoner (`V26`, `H26` osv., D353)
venter til etter public beta. Det som trengs, er forberedt: webbygget kan serveres under en understi som `/v/V26/`
(`serve-web.mjs --base`, `e2e/web-domene.test.mjs`), og grenen `setika-kr4-kr5` i Math-RAG har
`publish-setika.sh --lock V26` og Caddy-oppsettet for `/v/*`. Grenen er fra før Caddy fikk sitt eget repo (inngang, 2026-12-28), så
Caddy-delen må flyttes til `oppsett/nettsteder/setika.caddy` der. Grenen flettes ikke inn i Math-RAGs `main` før
eieren sier det, fordi pre-push i Setika kjører skriptet derfra.

## 5. Reserve (KR5)

Faller cas.lektorseland.no ut under en eksamen, må elevene ha en annen adresse som står på samme hviteliste i SEB og
skolens nett. Det som trengs, og som ikke er satt opp (krever eierens ja):

- Et andre domene eller et speil på en annen tjener eller et CDN, med de samme filene og headerne som over.
- At SEB-filene og kommunelistene har med begge adressene, og at begge er bekreftet like med `sjekk:web`.
- At den låste versjonen (`/v/V26/`) finnes på begge.

Udir, et fylke eller en kommune kan selv være reserven ved å hoste en kopi etter punkt 1–3.

## 6. Flytte hostingen

Webappen kan settes opp på en ny vert fra dette repoet alene: bygg eller pakke (punkt 1), `deploy/Caddyfile` (punkt
3) og `sjekk:web` (punkt 2). Det som i dag er knyttet til dagens vert (Hostinger), og som må byttes ved en flytting:

| Hva | Hvor | Ved flytting |
|---|---|---|
| Utrulling ved push av `main` | `.githooks/pre-push` kaller `deploy/publish-setika.sh` i Math-RAG | Skriptet tar verten og mappa fra `SETIKA_HOST` (standard `vps`, et ssh-navn) og `SETIKA_ROOT` (standard `/srv/setika`) og trenger ssh, rsync og Caddy på verten. Peker du `SETIKA_HOST` til den nye verten, virker det likt; ellers byttes kallet i pre-push |
| Caddy-oppsettet for cas.lektorseland.no | `oppsett/nettsteder/setika.caddy` i inngang-repoet, som eier Caddy på tjeneren (felles med andre tjenester) | Bruk `deploy/Caddyfile` i dette repoet |
| Domenet | DNS for cas.lektorseland.no | Pek domenet til den nye verten. SEB-filene i `seb/` og kommunelistene bruker adressen, ikke verten |
| Landingssiden (`/`) | `~/ATSeland/lektorseland_no/portal/setika`, eget repo | Følger ikke med dette repoet; webappen virker uten den |
| Sikkerhetskopi og logg | Hostingers sikkerhetskopi av tjeneren, Docker-loggen | Den nye verten eier sin egen logg; [personvern.md](personvern.md) oppdateres |

## Hva bygget sjekker (KR3)

`pnpm -C ui build` og `build:web` feiler når bygget peker ut av domenet: `ui/scripts/check-offsite.mjs` leser
tekstfilene i bygget og stopper på en adresse til en annen vert som står alene i en streng (fetch, import, script,
Pyodide) eller i `url()` og `@import` i CSS (stilark, fonter, bilder). Adresser som står i bygget uten å bli hentet
(navnerom i SVG, lisenskilder i «Om Setika», standardverdier i MathLive og Pyodide som appen overstyrer), står i
`ALLOWED` med grunn. Binærfilene (`.wasm`, `.whl`, `.zip`) leses ikke; `ui/e2e/web-domene.test.mjs` ser hva nettleseren
faktisk ber om fra sidelast til Python med scipy, og CSP-en stopper resten.
