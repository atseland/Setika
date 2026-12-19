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

## Ferdig (fase 2, KR15, til nå)

- `deploy/Caddyfile` sender CORP, med test i `ui/unit/deploy-caddy.test.mjs`. `docs/webapp.md` er rettet (avbryt virker ikke uten isolering), og `docs/drift.md` har CORP (cas.lektorseland.no sender den, Math-RAG `c40d62d`). Commit `3f1cc7f7`, `c35fe748`.
- Forfatterdelen av PCI-en er fjernet (GPL). Kjøredelen `qti/setika-pci/setika/runtime/setika.js` har `getState` ({tilstand, svar}), `getResponse` (PDF som `base.file`) og `postMessage` mot Setikas opprinnelse.
- `?tao=1`: `ui/src/web/tao.ts`, koblet inn i `web/engine.ts` (tilstand fra og til PCI-en, ingen kopi i nettleseren), `answers/delivery.ts` (bilde-PDF uten dialog, til PCI-en) og `document/files.ts` (ingen `beforeunload` i TAO). Tekstene `tao.*` er på nb, nn og en. Commit `3a081755`.
- `e2e:web` med `e2e/web-tao.test.mjs` bestått 2/2: uten `?tao=1` sendes ingenting til siden rundt, og med `?tao=1` kommer tilstanden tilbake etter omlasting uten gjenopprettingsdialog **[kjørt]**.
- QTI: TAO CE avviser QTI 3.0, fordi skjemaet ikke kompilerer (logg i `<git-common-dir>/testkjor/tao-kr15/`). QTI 2.2-pakken (`qti/bygg.sh`, oppgave og test) importeres. `importer.mjs`, `publiser.mjs`, `okt.mjs`, `registrer.mjs` og `kr15.mjs` gjør hele oppsettet uten håndarbeid **[kjørt]**.

## Pågår: blokkert i gjennomføringen

Den importerte oppgaven lastes ikke i TAOs gjennomføring. Runneren stopper med `Cannot read properties of null (reading 'runtime')`, og deliver-delen kompilerer oppgaven med `portableElements.json` = `{"pci":[]}` og `modules: {}`. Det er prøvd:
- PCI-en registrert før import (`runtimeOnly`): samme feil.
- Kjøredelen i oppgavemappa i stedet for `../`: samme feil.
- Registrert med en minimal forfatterdel (en tom modul, bare som diagnose, ikke committet): samme feil. Forfatterdelen er altså ikke årsaken.
- Modul-id som i T7 (`setikaInteraction/setika/runtime/setika`), versjon 0.2.2: samme feil.

I T7 virket den samme kjøredelen i en oppgave laget i TAOs forfatterverktøy. Forskjellen ligger derfor i hvordan TAO lagrer eller kompilerer en importert oppgave. Den lagrede XML-en har `data-version=""` selv om pakken har `0.2.2`. Neste spor å følge er deliver-kompilatoren (`/opt/tao-ce/deliver/backend/src/Qti/Compiler/QtiPackageCompiler.php`, der `itemData['portableElements']` kommer fra) og hvorfor versjonen forsvinner ved import.

TAO er stoppet, og data ligger i volumene (`sh qti/tao/tao.sh start`, og etter en nullstilling ofte `stopp` og `start` én gang til før den blir «healthy»). Proxyen og webserveren er stoppet.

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
