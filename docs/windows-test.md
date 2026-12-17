# Windows-testmiljøet på hermes

En Windows 11-VM på hermes, for å teste Setika i WebView2 på ekte x64-Windows. Satt opp
2026-12-09 og 2026-12-10. `ui/e2e-app` (16 tester den gang, 37 per 2026-12-13) var grønn der 2026-12-10, to løyper på rad
(docs/gjenstar.md B5).

## Sluttserien 2026-12-17 (B5, langkjøringen)

App fra main ed2583c9 ([run 50050519390](https://github.com/atseland/Setika/actions/runs/50050519390)), kjørt av PL med samme kommando som under.

| Skjerm | Skalering | App-tester |
|---|---|---|
| 1280 × 800 | 100 % | 44 av 45, 1 hoppet over (bare Mac) |
| 1280 × 800 | 125 % | 44 av 45, 1 hoppet over (bare Mac) |
| 1920 × 1080 | 150 % | 44 av 45, 1 hoppet over (bare Mac) |

Filvelgeren ble prøvd for hånd (1280 × 800, 100 %):
- En rad (`7`) og Ctrl+S åpner Windows' «Save As» i Documents med `Uten navn.setika` og filteret «Setika (*.setika)». Fila ble lagret (973 byte).
- Ctrl+O åpner «Open» med samme filter, og fila ses i lista.
- Når fila åpnes, viser tittelen «slutt – Setika» og «Lagret», og raden `7 = 7` står der.
- CAS-feltet hadde fokus ved oppstart (markøren sto i feltet, se E103).
- Sikkerhetskopi og fil endret utenfra ble ikke prøvd på nytt. De ble prøvd på 5c134df8 (under).

## Kontroll 2026-12-17 (B5, langkjøringen)

App fra main 5c134df8 ([run 49992516700](https://github.com/atseland/Setika/actions/runs/49992516700)), kjørt av PL med `E2E_WINDOWS_OPPLOSNING=<BxH> E2E_WINDOWS_SKALA=<prosent> E2E_WINDOWS_SKJERMBILDER=1 sh ui/e2e-app/windows/kjor.sh 49992516700`.

| Skjerm | Skalering | App-tester | Skjermbilder |
|---|---|---|---|
| 1280 × 800 | 100 % | 43 av 44, 1 hoppet over (bare Mac) | uten funn |
| 1280 × 800 | 125 % | 43 av 44, 1 hoppet over (bare Mac) | regnearket viser rad 2 til 8, som etter W41 |
| 1920 × 1080 | 150 % | 43 av 44, 1 hoppet over (bare Mac) | uten funn (CAS, grafikk, regneark lest) |

Filvelgeren og filene, prøvd for hånd i VM-en (1280 × 800, 100 %). Tastene ble sendt med QEMU-monitorens `sendkey`, klikk med `SetCursorPos`/`mouse_event` i en jobb, og bildene er tatt med `screendump`:
- **Ctrl+S** i et nytt dokument åpner Windows' «Lagre som» i Dokumenter med `Uten navn.setika` og filteret «Setika (*.setika)». Fila ble lagret.
- **Lagring uten endring** skriver ikke fila på nytt (samme `LastWriteTime`, E36 (1)).
- **Fila endret utenfra** (én byte lagt til): neste Ctrl+S skriver dokumentet på nytt (riktig størrelse igjen).
- **Sikkerhetskopi:** en ulagret rad, så `Stop-Process -Force`. Ved neste start kommer «Gjenopprette arbeid?» med navnet på dokumentet, og «Gjenopprett» gir raden tilbake. Ctrl+S etterpå åpner «Lagre som» i samme mappe med samme navn, og Windows spør om fila skal erstattes.
- **Ctrl+O** åpner Windows' «Åpne» med filteret «Setika (*.setika)», og fila åpnes med raden og «Lagret».
- Debug-appen bruker datamappen `%APPDATA%\no.setika.desktop.dev\` (ikke `no.setika.desktop`).
- Funn: ved oppstart har ikke CAS-feltet fokus, og et tall (4) valgte da verktøyet Punkt (E103).

## Kontroll 2026-12-16 (W41): E68 trang flate

App fra main 3a2f5a54 ([run 49783542440](https://github.com/atseland/Setika/actions/runs/49783542440)), kjørt av orkestratoren med `E2E_WINDOWS_OPPLOSNING=<BxH> E2E_WINDOWS_SKALA=125 E2E_WINDOWS_SKJERMBILDER=1`.

| Skjerm | Skalering | Nettside (CSS) | App-tester | Regnearket (skjermbildet av hele skjermen) |
|---|---|---|---|---|
| 1280 × 800 | 125 % | 1008 × 536 | 43 av 44, 1 hoppet over (bare Mac) | rad 2 til 8 hele (7 rader, før W41 5), vannrett rullefelt synlig; «Fil»-menyen i stedet for import og eksport |
| 1360 × 768 | 125 % | 1072 × 511 | 43 av 44, 1 hoppet over (bare Mac) | dokumentnavnet på én linje med «Ikke lagret» under |

- Ved 1008 × 536 er topplinjen kompakt som før W41: «Ikke lagret» står bare for skjermlesere.
- Skjermbildet av selve nettsiden (`ui-review/12-regneark.png`, 1008 × 536) er klippet i bunnen og viser færre rader enn vinduet; tell rader i `*-skjerm.png`.
- Skjermbildene og loggene ligger i `<git-common-dir>/testkjor/skala/w41-1280x800-125/`, `w41-1360x768-125/` og `w41-*.log`.

## Kontroll 2026-12-15 (W33): E69 rettet

App fra cb57d322 ([run 49637342039](https://github.com/atseland/Setika/actions/runs/49637342039), gren `t3/e69-brede-rader-webview2-skala`). `pdf.test.mjs` består ved 1280 × 800 og 1360 × 768 med 125 %, og alle 36 app-tester består ved 1280 × 800 med 125 %.

- **Årsaken [kode]:** rullefeltet. WebView2 har et klassisk rullefelt (15 px), Mac har overlay. I forhåndsvisningen dukker det opp først når sidene er delt opp. Da krymper bredden `--page-scale` regnes av (712 → 697 px, 0,862 → 0,844), og `zoom` på sidene endres etter at `fitWidth` målte. Raden legges da ut ca. 10 px bredere (`scrollWidth` 3719 mot `clientWidth` 3709). Målt med en observatør i VM-en: skalaen endres ca. 30 ms før den bredere raden. W28-hypotesen (målt mens raden var smal) var feil: `max-content` ga samme tall. Font (Lete Sans Math og STIX var lastet) og avrunding av `scale` var ikke årsaken.
- **Retting:** `scrollbar-gutter: stable` på `.delivery-scroll`, så skalaen er den samme fra start. Endres vindusbredden etterpå, kan en rad fortsatt bli noen få piksler bredere enn målt; etter skaleringen er det under 2 px og ikke synlig.
- QEMU-prosessen i VM-en ble drept (exit 137) mens jeg arbeidet; `docker start windows-test` og `kjor-jobber.cmd` (Win+R, `z:`, Enter) startet den igjen. `kjor-jobber.cmd` kan startes uten mus med QEMU-monitorens `sendkey`. VM-en står på 1280 × 800 og 100 %.

## Kontroll 2026-12-15 (W30): rettingene fra W28

App fra 79f0d221 ([run 49623554117](https://github.com/atseland/Setika/actions/runs/49623554117), startet for hånd på `main`) og tester fra samme commit.
Kommandoen: `E2E_WINDOWS_OPPLOSNING=<BxH> E2E_WINDOWS_SKALA=125 E2E_WINDOWS_SKJERMBILDER=1 sh ui/e2e-app/windows/kjor.sh 49623554117`.

| Skjerm | Skalering | Nettside (CSS) | App-tester | Skjermbilder |
|---|---|---|---|---|
| 1280 × 800 | 125 % | 1008 × 536 | 35 av 36, feiler: PDF «brede rader» (E69) | E68 bekreftet |
| 1360 × 768 | 125 % | 1072 × 511 | 35 av 36, feiler: PDF «brede rader» (E69) | E68 bekreftet |

- **1366 × 768 finnes ikke i VM-en.** `oppl.ps1 -Liste` gir 640 × 480, 800 × 600, 1024 × 768, 1280 × 720, 1280 × 768, 1280 × 800, 1280 × 960, 1280 × 1024, 1360 × 768, 1400 × 1050, 1440 × 900, 1600 × 1200, 1680 × 1050, 1792 × 1344, 1856 × 1392, 1920 × 1080, 1920 × 1200, 1920 × 1440, 2048 × 1152, 2560 × 1080, 3840 × 2160 og noen større. Den nærmeste er 1360 × 768, og Windows tillot 125 % der (`screen` 1088 × 615).
- **E68 (lav flate), sett i WebView2:** knapperaden i grafikken klippes ikke (en kolonne ved 1008 × 536, en rad ved 1072 × 511). Regnearket viser rad 3 til 7 på begge størrelsene (før 4 rader på 1008 × 536). Egenskaper viser Navn, Definisjon og begynnelsen av Bildetekst (før bare begynnelsen av Definisjon). Besvarelse og forhåndsvisning av PDF klippes ikke. Sammenlignet med W27-bildene i `testkjor/skala/1280x800-125-bilder/`. Nytt funn ved 1072 × 511: dokumentnavnet i topplinjen står på to linjer, og undertittelen er avkortet til «Ikke…».
- **E69 var ikke rettet i W30** (rettet i W33, se over). «brede rader får plass …» feiler med samme tall som i W27 (`scrollWidth` 3719 mot `clientWidth` 3709 ved 1008 × 536, 3731 mot 3721 ved 1072 × 511) og `overflow: true`. Hypotesen i W28 (målt for smalt) holder ikke.
- **`ui-review`-PNG-ene er beskjært.** `NN-navn.png` viser bare de første CSS-pikslene av vinduet (1008 × 536 av et vindu på ca. 1260 × 670 fysiske piksler), så en avkuttet høyrekant der er ikke en feil i appen. Bruk `NN-navn-skjerm.png` (hele skrivebordet).
- VM-en står etter kjøringene på 1280 × 800 og 100 % (skjermbilde `testkjor/skala/etter-w28-vm-tilbake-1280x800-100.png`). `snapshot-ren` er ikke rørt.
- Skjermbildene og loggene ligger i `<git-common-dir>/testkjor/skala/etter-w28-1280x800-125/`, `etter-w28-1360x768-125/` og `etter-w28-*.log`.

## Kontroll 2026-12-15 (W27): skjermskalering 125 % og 150 %

App fra 39c78db3 ([run 49602013082](https://github.com/atseland/Setika/actions/runs/49602013082)), `ui/e2e-app` og
skjermbilder av hovedflatene (`ui-review.mjs`, standardsett og ekstrasett) med hele skrivebordet ved siden av.
Kommandoen (skaleringen settes tilbake til 100 % og oppløsningen til 1280 × 800 etterpå):
`E2E_WINDOWS_OPPLOSNING=1920x1080 E2E_WINDOWS_SKALA=150 E2E_WINDOWS_SKJERMBILDER=1 sh ui/e2e-app/windows/kjor.sh <run-id>`.

| Skjerm | Skalering | Nettside (CSS) | App-tester | Skjermbilder |
|---|---|---|---|---|
| 1280 × 800 | 100 % | 1200 × 696 | 21 av 21 (`gjennomgang`, `pdf`) | uten funn |
| 1280 × 800 | 125 % | 1008 × 536 | 34 av 36, feiler: `A5` og PDF «brede rader» (E70, E69) | trang flate, E68 |
| 1920 × 1080 | 125 % | 1200 × 760 | 36 av 36 | uten funn |
| 1920 × 1080 | 150 % | 1200 × 616 | 35 av 36, feiler: `A5` (E70) | uten funn |

- **150 % finnes ikke på 1280 × 800.** Windows lar skaleringen gå opp til det som gir omtrent 1024 × 640 effektivt, så
  et forsøk på 150 % ble stille til 125 % (`devicePixelRatio` 1.25). `skala.ps1` melder nå feil i stedet, og 150 % kjøres
  på 1920 × 1080 (effektivt 1280 × 720, en vanlig bærbar).
- Skarphet, tekst, ikoner, dialoger og museklikk (testene klikker på skjermkoordinater) er uten funn på 1920 × 1080 med 125 % og 150 %.
  Skrivebordsbildene viser at vinduet får plass over oppgavelinjen ved alle skaleringene. Lest av agenten: ca. 15 av de 50 bildene per
  skalering (CAS, 3D, regneark, Innstillinger, Egenskaper, Alle verktøy, forhåndsvisning av PDF, sannsynlighet, Python); resten er ikke åpnet.
- Funnene E68 og E69 står i gjenstar.md. E70 (`A5`) var en testfeil: et punkt lå utenfor utsnittet i et lavt vindu (rettet i W28). Størrelsen kan gjenskapes på Mac med `E2E_APP_SIZE=1008x536` (`startApp` i `e2e-app/app.mjs`) eller `UI_REVIEW_SIZE` for skjermbilder, og i webappens tester med `setViewportSize` (`layout-ux.test.mjs`, «Windows-skalering»). Skjermbildene ligger utenfor repoet i `<git-common-dir>/testkjor/skala/`.

Skriptene (alle i `ui/e2e-app/windows/`, jobbkøen kjører dem i skrivebordsøkta):
- `skala.ps1 [prosent]`: leser eller setter skaleringen til hovedskjermen uten avlogging (`DisplayConfigSetDeviceInfo`).
- `oppl.ps1 [BxH|-Liste]`: leser eller setter skjermoppløsningen. VM-en tilbyr blant annet 1360 × 768, 1920 × 1080 og 3840 × 2160.
- `skjerm.ps1 <fil.png>`: hele skrivebordet i fysiske piksler (`ui-review.mjs` bruker den med `UI_REVIEW_DESKTOP=1`).
- `e2e.ps1` setter oppløsning og skalering før testene og tilbake etterpå. Stoppes en jobb for hånd i VM-en, blir
  skaleringen stående: kjør `skala.ps1 100` og `oppl.ps1 1280x800` i jobbkøen.
- QEMU-monitoren kan også ta hele VM-skjermen uten Windows-skript: `docker exec windows-test sh -c 'echo screendump /tmp/s.ppm | nc -U -w2 /dev/shm/monitor.sock'`.

## Kontroll 2026-12-13

[2ef62f35](https://github.com/atseland/Setika/actions/runs/49044873111) besto alle 25
Python-sjekker i GitHub Actions. Byggeloggen viser 14 pakker og ingen advarsel om
ukompilerte pakker. Windows-programmet inneholder alle 14 forventede hjulnavn,
blant dem `cycler-0.12.1-cp314-none-any.whl` der forrige bygg hadde `py3-none-any`.
Alle 37 app-tester i WebView2 på Windows 11-VM-en besto på 104 sekunder med samme
commit for appen og testene. Fysisk skjermskalering gjenstår under B5 (125 % og 150 % i VM-en er kjørt 2026-12-15, se over).

## Kontroll 2026-12-12

- [4b2bc296](https://github.com/atseland/Setika/actions/runs/49014497891) besto alle 35 app-testene
  i VM-en. Python-selvtesten feilet på Stopp i Actions og på tre av tre forsøk i VM-en.
- [cd34116d](https://github.com/atseland/Setika/actions/runs/49015236022) håndterer avbrudd også
  mens Python klargjør moduler. Alle 23 sjekker besto i Actions og på tre av tre forsøk i VM-en.
  Lengste avbrudd i VM-en var 38 ms på 30 forsøk. Alle 35 app-testene besto også her.
- B1, B5 og P8 ble også prøvd via Windows-tastatur og mus uten WebDriver-økt på 4b2bc296,
  med midlertidig datamappe. Alt+Tab og retur beholdt 731 i CAS og i A1. Videre tastetrykk ga
  7319 begge steder. Aksenavnet tid forble redigerbart. Sannsynlighetsfeltet viste 17 mens
  grafen fremdeles brukte 10 til Enter ble trykket.
- Escape lukket «Om Setika» både fra WebDriver og via Windows. Ctrl+O åpnet systemdialogen
  og Escape ga fokus tilbake. Visning → Stor ble kontrollert i 2D og regnearket på 1280 × 800.
  Dette dekker appens tekststørrelse. Fysisk PC med Windows-skjermskalering gjenstår.

## Hvor det bor
- **VM-en:** containeren `windows-test` (dockur/windows, Windows 11 Enterprise Evaluation, 4 GB RAM,
  2 kjerner, norsk tastatur og tid). Oppsettet og driftskommandoene står i maskin-repoet:
  `~/ATSeland/maskin/hermes/windows-test/compose.yml`. Den startes bare ved behov; ingen autostart.
- **Delt mappe:** `~/.local/share/windows-test/shared` på hermes er «Shared» (Z:) i Windows.
- **Ren Windows:** øyeblikksbilde i `~/.local/share/windows-test/snapshot-ren` på hermes; kommandoen
  for å gå tilbake står i `compose.yml`. Evalueringen varer 90 dager.
- **Innlogging:** brukeren `elev`. Passordet ligger i en fil på hermes (se `compose.yml`), aldri i git
  eller i chat.
- Portene er bare åpne på tailnet-adressen til hermes: nettleser (noVNC) på port 8006, RDP
  (Windows App på macen) på 3389.

## Kjøre e2e-app-testene
1. Appen kommer fra GitHub, ikke fra macen: `python-selftest.yml` (startes for hånd,
   `workflow_dispatch`) bygger debug-appen med WebDriver-pluginen som artefakten
   `setika-app-windows-e2e`. Grenen må altså være pushet, og push krever brukerens go.
2. Etter at VM-en er startet: dobbeltklikk `kjor-jobber.cmd` i Shared i VM-en, så jobbkøen kjører i
   skrivebordsøkta (appvinduet trenger et skrivebord).
3. Fra macen: `sh ui/e2e-app/windows/kjor.sh <run-id> [e2e-app/<fil>.test.mjs ...]` (valgfritt: `E2E_WINDOWS_SKALA`, `E2E_WINDOWS_OPPLOSNING`, `E2E_WINDOWS_SKJERMBILDER`, se over). Skriptet laster
   ned appen én gang, legger jobben i Shared, venter på svaret og henter skjermbildene til
   `ui/e2e-app/skjermbilder/windows/`. Jobbkøen har ingen frist: henger en jobb, stopp den i VM-en.

For hånd (uten WebDriver): samme kjøring lagrer debug-appen som `setika-app-windows-debug`. Last ned
med `gh run download <run-id>`, kopier med `scp` til `hermes:~/.local/share/windows-test/shared` og
start den fra Shared i VM-en. Artefaktene ligger i 14 dager (debug) og 7 dager (e2e) og kan lastes ned av alle, siden repoet er
offentlig; de er bare debug-bygg.

Delene: `ui/e2e-app/windows/kjor.sh` (macen), `runner.ps1` og `kjor-jobber.cmd` (jobbkøen i VM-en),
`e2e.ps1` (én jobb).

## Installasjonspakken (NSIS)
Filtilknytningen for `.setika` (dobbeltklikk, «Åpne med») skrives bare av installasjonsprogrammet, så
installasjon og dobbeltklikk prøves med pakken, ikke med debug-appen over (R3 T1-C-1). Macen kan
ikke lage pakken. `src-tauri/tauri.windows.conf.json` gjør NSIS per bruker til eneste format på
Windows, uten MSI som krever administrator, og setter installasjonsprogrammet til norsk (bokmål) uten
språkvalg (E38 (4), brukerens valg 2026-12-16). Testen `windows_bundle_is_per_user_nsis_in_norwegian`
i `src-tauri/src/lib.rs` leser den flettede konfigen.
1. Bygg på GitHub: `gh workflow run windows-installer.yml --ref <gren>` (grenen må være pushet,
   og GitHub starter en ny `workflow_dispatch`-workflow først når fila finnes på `main`).
   Workflowen bygger appen i release uten `e2e-webdriver` og lager bare NSIS-pakken. Den er
   usignert. Finn kjøringen med `gh run list --workflow windows-installer.yml --limit 1`.
2. Last ned på macen: `gh run download <run-id> -n setika-windows-installer -D /tmp/setika-pakke`.
   Fila heter `Setika_<versjon>_x64-setup.exe`. Artefakten ligger i 14 dager.
3. Kopier til VM-en: `scp /tmp/setika-pakke/*-setup.exe hermes:~/.local/share/windows-test/shared/`.
4. I VM-en, som `elev`: dobbeltklikk pakken i Shared (Z:). Ventet, ikke prøvd ennå: SmartScreen
   advarer om en ukjent utgiver, fordi pakken er usignert («Mer info» og «Kjør likevel», på engelsk
   «More info» og «Run anyway»). NSIS installerer som standard for brukeren under `%LOCALAPPDATA%`,
   uten administratorrettigheter, og lager en snarvei i Start. Sjekk at `elev` ikke er administrator,
   så installasjonen prøves slik en lærer uten adminrettigheter får den. Ventet, ikke prøvd:
   installasjonsprogrammet og avinstallasjonen er på norsk, og det finnes ingen `.msi` i artefakten.
5. Sjekk etterpå: appen starter fra Start uten konsollvindu, Egenskaper for en `.setika` sier at den
   åpnes med Setika, og et dobbeltklikk på en `.setika` åpner den. Trinnene for dobbeltklikk,
   gjenoppretting og Lagre som står under «Ikke verifisert» i
   `docs/review/2026-12-13/beta/runde3/T1-claude.md`. Unntak fra trinn 2 (b) og (c) der: appen kjører
   bare i én kopi (Q22, brukerens valg 2026-12-15, erstatter R3 Q4). Kjører den alt, skal et
   dobbeltklikk åpne fila i vinduet som kjører, uten ny `setika-app.exe` i Oppgavebehandling, med
   spørsmål først om det står ulagret arbeid der. Sjekk at vinduet kommer fram foran Utforsker.
6. Avinstaller fra Innstillinger > Apper, eller gå tilbake til øyeblikksbildet «Ren Windows».

## Kjente begrensninger
- WebDriver-pluginen slår på fokusemulering i WebView2, så et ekte vindusbytte gir ingen focus/blur
  under en økt. Derfor er B1 også prøvd uten økt.
- VM-en har ingen GPU; WebGL 2 går i programvare.
- Norsk tastatur i VM-en: amerikanske taster fra noVNC blir feil («+» sendes som `-`, «=» som
  `Shift+0`).
- Samba-leases slås av i containeren av `kjor.sh` ved første kjøring etter start; ellers ser
  Windows ikke nye jobber.
- PDF-eksporten
  (`sh ui/e2e-app/windows/kjor.sh <run-id> e2e-app/pdf.test.mjs`, B9 fase 4) går forbi filvelgeren
  med testkroken `e2e_next_path`; grønn i VM-en 2026-12-10 (GitHub-kjøring 48627773929).
