# Windows-testmiljøet på hermes

En Windows 11-VM på hermes, for å teste Setika i WebView2 på ekte x64-Windows. `ui/e2e-app` kjøres der
mot debug-appen fra GitHub. Hva som er åpent for Windows, står i [issuene](https://github.com/atseland/Setika/issues).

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
   `setika-app-windows-e2e`. Grenen må altså være pushet. Push av `main` er tillatt når G3 består
   (`CLAUDE.md`); andre grener krever brukerens ja.
2. Etter at VM-en er startet: dobbeltklikk `kjor-jobber.cmd` i Shared i VM-en, eller Win+R og
   `z:kjor-jobber.cmd`, så jobbkøen kjører i skrivebordsøkta (appvinduet trenger et skrivebord). Windows viser
   en sikkerhetsadvarsel for filer på Z:; svar «Run» (Alt+R). Samme advarsel stopper en jobb som starter en
   `.exe` fra Z:, til den er besvart.
3. Fra macen: `sh ui/e2e-app/windows/kjor.sh <run-id> [e2e-app/<fil>.test.mjs ...]`. Valgfritt:
   `E2E_WINDOWS_OPPLOSNING=<BxH>`, `E2E_WINDOWS_SKALA=<prosent>` og `E2E_WINDOWS_SKJERMBILDER=1` (se
   «Kjent om VM-en»). Skriptet laster ned appen én gang, legger jobben i Shared, venter på svaret og
   henter skjermbildene til `ui/e2e-app/skjermbilder/windows/`. Jobbkøen har ingen frist: henger en jobb,
   stopp den i VM-en.

For hånd (uten WebDriver): samme kjøring lagrer debug-appen som `setika-app-windows-debug`. Last ned
med `gh run download <run-id>`, kopier med `scp` til `hermes:~/.local/share/windows-test/shared` og
start den fra Shared i VM-en. Artefaktene ligger i 14 dager (debug) og 7 dager (e2e) og kan lastes ned av alle, siden repoet er
offentlig; de er bare debug-bygg.

Skriptene (alle i `ui/e2e-app/windows/`; jobbkøen kjører dem i skrivebordsøkta):
- `kjor.sh` (macen), `runner.ps1` og `kjor-jobber.cmd` (jobbkøen i VM-en), `e2e.ps1` (én jobb).
- `e2e.ps1` setter oppløsning og skalering før testene og tilbake etterpå. Stoppes en jobb for hånd i VM-en, blir
  skaleringen stående: kjør `skala.ps1 100` og `oppl.ps1 1280x800` i jobbkøen.
- `skala.ps1 [prosent]`: leser eller setter skaleringen til hovedskjermen uten avlogging (`DisplayConfigSetDeviceInfo`).
- `oppl.ps1 [BxH|-Liste]`: leser eller setter skjermoppløsningen, eller lister dem VM-en tilbyr.
- `skjerm.ps1 <fil.png>`: hele skrivebordet i fysiske piksler (`ui-review.mjs` bruker den med `UI_REVIEW_DESKTOP=1`).

## Kjent om VM-en
- VM-en står på 1280 × 800 og 100 % når ingen jobb kjører.
- **150 % går ikke på 1280 × 800:** Windows lar skaleringen gå opp til det som gir omtrent 1024 × 640
  effektivt (125 % her), og `skala.ps1` melder feil. Kjør 150 % på 1920 × 1080 (effektivt 1280 × 720, en vanlig bærbar).
- **1366 × 768 finnes ikke** i VM-en; nærmest er 1360 × 768, der Windows tillater 125 %.
- 1280 × 800 med 125 % gir nettsiden 1008 × 536 CSS-piksler. Samme størrelse på Mac: `E2E_APP_SIZE=1008x536`
  (`startApp` i `ui/e2e-app/app.mjs`), `UI_REVIEW_SIZE` for skjermbilder, og «Windows-skalering» i
  `ui/e2e/layout-ux.test.mjs` for webappen.
- **`ui-review`-bildene er beskåret:** `NN-navn.png` viser bare de første CSS-pikslene av vinduet, så en avkuttet
  kant der er ikke en feil i appen. Les `NN-navn-skjerm.png` (hele skrivebordet).
- WebView2 har et klassisk rullefelt (15 px); Mac har overlay. En bredde målt før rullefeltet dukker opp, kan
  derfor bli noen piksler for stor på Windows. [kjørt]
- Debug-appen bruker datamappen `%APPDATA%\no.setika.desktop.dev\` (ikke `no.setika.desktop`).
- Én test i `ui/e2e-app` hoppes over på Windows (`en-kopi.test.mjs`, bare Mac).
- **Styre VM-en uten WebDriver:** tastetrykk med QEMU-monitorens `sendkey`, klikk med `SetCursorPos`/`mouse_event`
  i en jobb, og hele skjermen uten Windows-skript med
  `docker exec windows-test sh -c 'echo screendump /tmp/s.ppm | nc -U -w2 /dev/shm/monitor.sock'`.
- **`sendkey` sender taster på norsk tastatur:** `slash` gir `-`, `minus` gir `+`, `equal` gir `\`, `shift-dot`
  gir `:`, `shift-0` gir `=`, `shift-7` gir `/`, `shift-8` og `shift-9` gir `(` og `)`. Hver tast i
  `seb/windows-prove/tast.sh` er et eget kall, så Utforskerens skriv-for-å-finne nullstilles mellom tastene; bruk
  piltaster.
- **WebView2-data fra e2e hoper seg opp:** hver kjøring av debug-appen lager en egen
  `no.setika.desktop.dev*`-mappe i `%LOCALAPPDATA%` (om lag 48 stykker 2026-12-23), og ingenting rydder dem.
- **SEB etter at klienten er drept:** neste start kan gi «unrecoverable error» og «abandoned mutex». Stopp
  `SafeExamBrowser` og `SafeExamBrowser.Client` på Id i en jobb og start igjen. Et gammelt «SEB is running»-bilde
  kan bli liggende over vinduet; et klikk i det fjerner det.
- **Dør QEMU-prosessen** (exit 137): `docker start windows-test`, og start `kjor-jobber.cmd` igjen (Win+R, `z:`,
  Enter; går også med `sendkey`).

## Installasjonspakken (NSIS)
Filtilknytningen for `.setika` (dobbeltklikk, «Åpne med») skrives bare av installasjonsprogrammet, så
installasjon og dobbeltklikk prøves med pakken, ikke med debug-appen over. Macen kan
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
4. I VM-en: dobbeltklikk pakken i Shared (Z:). Pakken er usignert, så SmartScreen kan advare om en ukjent
   utgiver («Mer info» og «Kjør likevel», på engelsk «More info» og «Run anyway»). NSIS installerer for
   brukeren under `%LOCALAPPDATA%`, uten administratorrettigheter, og lager en snarvei i Start.
   Hva som er prøvd, og hva som gjenstår, står i [#25](https://github.com/atseland/Setika/issues/25). Installasjon som en
   vanlig bruker uten administratorrettigheter (`elev` er administrator) prøves med
   `pakking/windows/prove-uten-admin.ps1`, se «Prøven i VM-en» i [utrulling.md](utrulling.md).
5. Sjekk etterpå: appen starter fra Start uten konsollvindu, Egenskaper for en `.setika` sier at den
   åpnes med Setika, og et dobbeltklikk på en `.setika` åpner den. Appen kjører bare i én kopi (Q22,
   brukerens valg 2026-12-15): kjører den alt, skal et dobbeltklikk åpne fila i vinduet som kjører, uten
   ny `setika-app.exe` i Oppgavebehandling, med spørsmål først om det står ulagret arbeid der. Sjekk at
   vinduet kommer fram foran Utforsker. Er fila alt åpen, kommer bare vinduet fram, med meldingen
   «Filen er alt åpen.» (#121).
6. Avinstaller fra Innstillinger > Apper, eller gå tilbake til øyeblikksbildet «Ren Windows». Etter
   avinstalleringen skal `HKCU\Software\Classes\.setika` være borte (`reg query`); hooken i
   `src-tauri/windows/hooks.nsh` fjerner den når ingen annen app har endelsen (#121).

## Kjente begrensninger
- WebDriver-pluginen slår på fokusemulering i WebView2, så et ekte vindusbytte gir ingen focus/blur
  under en økt. Vindusbytte må prøves uten økt (tastatur og mus i VM-en).
- VM-en har ingen GPU; WebGL 2 går i programvare.
- Norsk tastatur i VM-en: amerikanske taster fra noVNC blir feil («+» sendes som `-`, «=» som
  `Shift+0`).
- Samba-leases slås av i containeren av `kjor.sh` ved første kjøring etter start; ellers ser
  Windows ikke nye jobber.
- PDF-eksporten (`sh ui/e2e-app/windows/kjor.sh <run-id> e2e-app/pdf.test.mjs`) går forbi filvelgeren
  med testkroken `e2e_next_path`.
