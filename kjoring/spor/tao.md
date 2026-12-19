# Spor `tao` (T7, deretter KR15)

Worktree: `t3/test-tao-iframe-isolation`. Brief fra PL 2026-12-19: fase 1 er T7; fase 2 (KR15) starter når PL sier det.

## Ferdig (fase 1, T7)

- **Svar:** nei i TAO slik den kommer (Setika virker, men uten avbryt og `input()`); ja når TAO sender COOP `same-origin` og COEP `require-corp`, Setika sender
  CORP `cross-origin`, rammen har `allow="cross-origin-isolated"` og hver mellomramme har COEP. Alt står i
  `docs/tao.md` med tabeller **[kjørt]**.
- **Regler uten TAO:** `qti/proving/ramme.mjs` (siden rundt på 8700, Setika-proxy med CORP på 8701, uten på 8702),
  `matrise.mjs` (header-kombinasjoner, Chromium og WebKit), `funksjon.mjs` og `maal.mjs` (CAS-rad, avbryt, Python med
  `input()`, Stopp).
- **TAO:** `qti/tao/tao.sh start|start-uten|stopp|fjern` (prosjekt `setika-tao`, image festet på digest, bare
  `127.0.0.1:443`). `start` lager Caddyfile fra imaget pluss header-blokken (`compose.headere.yml` monterer den).
- **PCI:** `qti/setika-pci/` (egen IMS PCI: iframe med `allow`, tomme `getState` og `getResponse`), registrert i TAO
  som v0.1.1. «Item 1» med PCI-en, «Test 1» publisert, økten «T7 Setika» for gruppen Demo.
- **Målt i TAO:** `forhandsvisning.mjs` (admin) og `elev.mjs` (demo01–05, øktene «T7 Setika» og «T7 Setika 2»): med headerne
  isolert, CAS-rad, avbryt 0,3 s, `input()`, Stopp 35 ms; uten headerne ikke isolert, avbryt nei, `input()` nei, `print`
  og Stopp (190 ms) ja; med headerne og Setika uten CORP er rammen blokkert. Logger i `<git-common-dir>/testkjor/tao-t7/`. Skjermbilder i `kjoring/skjermbilder/T7/`.

## Pågår

Ingenting. Venter på PL for fase 2.

## Avtaler med PL

Ingen ennå.

## Egne valg

- TAO kjører i OrbStack på macen, ikke på hermes som briefen sa: TAO krever 8 GB RAM, stacken brukte 4,4 GB, og hermes
  hadde 2,2 GB ledig ved siden av Windows-VM-en. Står i rapporten som avvik.

## Prøvd og forkastet

- **Hermes:** for lite minne (over).
- **Playwright-MCP:** finner ikke Chrome; skriptene bruker `playwright-core` og nettleserne fra `ui/node_modules`.
- **Eksempel-PCI fra TAO (likert):** GPL; brukt bare til å lese API-et. PCI-en er skrevet selv.
- **Dra-og-slipp med `dragTo`:** jQuery UI tar ikke imot; skriptet flytter musa i små steg.
- **TAOs Caddyfile i repoet:** TAO CE er AGPL; `tao.sh` lager fila fra imaget i stedet.

## Neste handling

Fase 2 (KR15) når PL sier det: inngang i Setika for TAO (`postMessage`), `getState`/`getResponse` i PCI-en, rette
forfatterdelen (`unknown target state : sleep`), lisensspørsmålet for forfatterdelen, QTI-pakke prøvd med import i TAO. TAO er
stoppet (`sh qti/tao/tao.sh start` starter den igjen med data).
