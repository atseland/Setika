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

## Ferdig: KR15 i TAOs gjennomføring (2026-12-20)

- **O1 (Fable) holdt:** `xmlns:pci` på roten ga tom PCI-liste i deliver-kompileringen. Med navnerommene på elementene (`qti/pakke/setika-oppgave/qti.xml`) har `portableElements.json` PCI-en. Commit `8dc3eb4c` (også: `bygg.sh` lager `setika-pci.zip`, eget navn per forsøk med `PROVE` og `OKT`).
- **Omlasting:** TAO kaller `getState()` bare ved `stateupdate`, og IMS PCI kan ikke si fra om endringer (ingen lytter for `qti-interaction-changed` i TAOs gjennomføringskode). To innstillinger i TAO trengs: `localItemState.triggerUpdate.interval: 3000` (satt av `qti/tao/tao.sh` i malen, commit `4f64973d`) og `itemSessionControl maxAttempts="0"` i prøven (lagring på tjeneren; med ett forsøk legger TAO bare tilbake nettleserens kopi, og bare når oppgaven er besvart). Commit `84bdebbc`.
- **Innlevering:** TAO feilet med «Unexpected error» fordi qtism leser fil-svaret med `sscanf("%s : %s")`, så «Uten navn.pdf» ble «Uten». PCI-en bytter mellomrom med bindestrek (versjon 0.2.3). Commit `84bdebbc`.
- **Kjørt i TAO (Chromium, `kr15.mjs`, prøven Setika-prøve-o3):** med headere: forløpene lever, uten-eksport og endret. Uten headere: lever og uten-eksport. Raden var tilbake etter omlasting i alle. TAO godtok innleveringen (200, prøven lukket) med PDF-en når den var levert, og uten fil når dokumentet var endret etterpå. Isolert med headere, ikke uten **[kjørt]**. Skjermbilder i `kjoring/skjermbilder/KR15/`, sett over.
- `smoke:web` bestått (11 ok) og `e2e:web` med `e2e/web-tao.test.mjs` bestått 2/2 etter fletting av `main`. `unit` bestått 213/213 etter at `web-tao` ble rutet i `ui/e2e/affected-rules.mjs` og `affected.mjs` (testen feilet uten). `pnpm -C ui build` bestått **[kjørt]**.
- Ikke verifisert: andre nettlesere i TAO, en annen nettleser eller maskin etter avbrudd, store besvarelser (PDF-en ligger i både tilstand og svar og sendes hvert 5. til 20. sekund), og opphavet til «target origin does not match» i konsollen.

## Ferdig: rettingsrunden etter Astras review (2026-12-20)

- **F1 og F4:** PDF-en knyttes til det eksporterte dokumentet med en SHA-256 av dokumentbytene (`levert` i tilstanden). Arbeideren sender et øyeblikksbilde før svaret på `export_pages_pdf`, og hashen lagres med tilstanden, så en endring etter omlasting gir `utdatert` (`ui/src/web/tao.ts`, `engine.worker.ts`, `protocol.ts`, `engine.ts`).
- **F2:** `?tao=1` starter bare når foreldresidens opprinnelse står i `tao.json` ved siden av appen (`ui/public/tao.json`, tom som standard). Uten den nekter appen med en dialog. Ingen CSP-endring. Står i `docs/drift.md` og `docs/tao.md`; `qti/proving/ramme.mjs` serverer fila for test-TAO.
- **F3:** advarselen ved lukking står til PCI-en har kvittert med `lagret` for siste `nr`. Kvitteringen sendes når TAO kaller `getState()` (PCI 0.2.4).
- **F5:** etter tidsavbruddet fjernes lytteren og ingenting sendes; et sent `start` avvises.
- **F6:** kontrollen uten CORP i `ramme.mjs` fjerner headeren; mot den utrullede appen gir 8702 ingen CORP **[kjørt]**.
- Tester: `e2e/web-tao.test.mjs` 8/8; med kildefilene fra før runden feiler 6/8 (alle seks nye) **[kjørt]**. `unit` 213/213, `pnpm -C ui build`, `web-profil` 5/5 og `smoke:web` bestått **[kjørt]**.
- TAO med headere, prøven Setika-prøve-o4, `kr15.mjs` MODUS=lever: isolert, levert, raden og svaret tilbake etter omlasting, innlevering godtatt (200, prøven lukket) **[kjørt]**. Commits `b473d9a0`, `fc450070`.
- Ikke verifisert: at F4-testen alene fanger rekkefølgen i arbeideren (den feiler uten rettingen også fordi `levert` mangler); advarselen ved lukking fra en iframe på tvers av opprinnelser når TAO avslutter prøven; at `lagret` kommer fram i TAO; andre nettlesere enn Chromium. «target origin does not match» i konsollen fantes før runden.

## Ferdig: regresjonene fra Astras kontroll (2026-12-20)

- **F3a og F3b:** advarselen ved lukking står når motoren er endret siden siste sendte tilstand, eller når siste nummer (også det som følger besvarelsen) ikke er kvittert. Motorens tilstand ved start (`ready` har nå `state`) regnes som lagret (`ui/src/web/tao.ts`, `engine.ts`, `engine.worker.ts`, `protocol.ts`).
- **F3c:** PCI-en nullstiller `nr` og `hentet` ved hvert «klar» (`qti/setika-pci/setika/runtime/setika.js`, versjon 0.2.5).
- **F4:** feiler kopien ved eksporten, har svaret `copyFailed`, ingen PDF går til prøven, og eleven får `tao.notDelivered`. Utenfor en prøve lastes PDF-en ned som før.
- Tester i `e2e/web-tao.test.mjs` (fire nye, F3c med den ekte PCI-en i siden rundt, F4 med lappet limkode): 12/12; med kildefilene fra `fc450070` feiler de fire nye **[kjørt]**. `unit` 213/213, `pnpm -C ui build`, web-profil 5/5 **[kjørt]**. Commit `09fb5a2e`.
- Ikke kjørt: TAO og `kr15.mjs` på 0.2.5 (ikke bedt om i denne runden), `smoke:web`.

## Avtaler med PL

- KR15 oppfylles med QTI 2.2 og IMS PCI i TAO CE; QTI 3.0 står som funn i `docs/tao.md` (PL).
- `answers/delivery.ts` og `document/files.ts` er godtatt som sporets (PL).

## Egne valg

- TAO kjører i OrbStack på macen, ikke på hermes som briefen sa: TAO krever 8 GB RAM, stacken brukte 4,4 GB, og hermes
  hadde 2,2 GB ledig ved siden av Windows-VM-en. Står i rapporten som avvik.

## Prøvd og forkastet

- **Hermes:** for lite minne (over).
- **Playwright-MCP:** finner ikke Chrome; skriptene bruker `playwright-core` og nettleserne fra `ui/node_modules`.
- **Eksempel-PCI fra TAO (likert):** GPL; brukt bare til å lese API-et. PCI-en er skrevet selv.
- **Dra-og-slipp med `dragTo`:** jQuery UI tar ikke imot; skriptet flytter musa i små steg.
- **TAOs Caddyfile i repoet:** TAO CE er AGPL; `tao.sh` lager fila fra imaget i stedet.
- **KR15, før O1:** registrering før import, kjøredelen i oppgavemappa, en tom forfatterdel og modul-id som i T7 ga alle tom PCI-liste. Årsaken var prefikset på roten (O1).
- **Lagringsoppsettet rett i `tenant-data.json`:** fila lages på nytt fra malen ved hver oppstart; `tao.sh` endrer malen.

## Neste handling

PL fletter. TAO er stoppet (`sh qti/tao/tao.sh start` starter den igjen).
