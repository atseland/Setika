# Utrulling av Setika på skolene (KR16)

For IT-ansvarlige i kommuner og fylker. Eierens valg D354: Setika legger til rette for utrulling; selve
avklaringen kommer hvis Udir går for løsningen. D355: bare nyeste versjon hostes. Filene ligger i
[`pakking/`](../pakking/). Merkene: **[kjørt]** er prøvd, **[kode]** er lest i koden og dekket av tester,
**uprøvd** er ikke prøvd.

| Plattform | Pakke | Uten administratorrettigheter | Styringsløsning | Butikk |
|---|---|---|---|---|
| Windows | `Setika_<versjon>_x64-setup.exe` (NSIS, per bruker) | ja, under `%LOCALAPPDATA%\Setika` | Intune Win32-app, GPO/ADMX | MSIX (Microsoft Store) |
| macOS | `Setika.app`, `Setika.pkg` | `.app` i `~/Programmer`; `.pkg` installeres av MDM-en | Jamf, Apple School Manager-MDM, konfigurasjonsprofil | Mac App Store (sandkasse) |
| Linux | AppImage, `.deb`, snap | AppImage | – | Snap Store |

## Windows

### Installasjon per bruker, stille
NSIS-pakken installerer bare for brukeren som er logget inn (`installMode: currentUser` i
`src-tauri/tauri.windows.conf.json`), i `%LOCALAPPDATA%\Setika`, og skriver bare i `HKCU`. Den krever ikke
administratorrettigheter. Det finnes ingen MSI, fordi MSI krever administrator.

```bat
Setika_0.1.0_x64-setup.exe /S                     & rem stille installasjon
"%LOCALAPPDATA%\Setika\uninstall.exe" /S          & rem stille avinstallering
```

Installasjonen registrerer `.setika` for brukeren og lager en snarvei i Start. Avinstalleringsnøkkelen er
`HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Setika` (`DisplayVersion`, `UninstallString`).

### Intune (Win32-app)
Filene i `pakking/windows/intune/`:
1. Legg `install.cmd`, `uninstall.cmd` og `Setika_<versjon>_x64-setup.exe` i én mappe og pakk den med
   Microsofts *Win32 Content Prep Tool* (`IntuneWinAppUtil.exe -c <mappe> -s install.cmd -o <ut>`).
   Verktøyet er gratis og kjøres lokalt på Windows; opplastingen til Intune krever skolens Intune-konto.
2. I Intune: installasjonskommando `install.cmd`, avinstallasjonskommando `uninstall.cmd`,
   **installasjonsatferd: Bruker** (ikke System: da havner appen i SYSTEM-kontoens profil), omstart:
   ingen.
3. Deteksjon: egendefinert skript `detect.ps1` (kjøres som brukeren; endre `$minimum` til versjonen som
   rulles ut).

### Skolens valg for oppdatering (GPO, Intune)
`HKLM\Software\Policies\Setika` (hele maskinen) eller `HKCU\Software\Policies\Setika` (brukeren), verdien
`AutoUpdate` (DWORD): `0` slår automatisk oppdatering av, `1` slår den på; begge låser valget for eleven.
Maskinverdien går foran brukerverdien. Uten verdien bestemmer eleven.
- Gruppepolicy eller Intune (Importer ADMX): `pakking/windows/policy/Setika.admx` med `nb-NO/` og `en-US/`.
- Uten ADMX: `pakking/windows/policy/av.reg`, eller i Intune et plattformskript med
  `reg add HKLM\Software\Policies\Setika /v AutoUpdate /t REG_DWORD /d 0 /f`.

### MSIX (Microsoft Store, Intune)
`pakking/windows/msix/AppxManifest.xml` og `lag-msix.ps1` lager en usignert `Setika.msix` av releasebygget
(Windows SDK, `makeappx`). `windows-installer.yml` lager den på GitHub. MSIX-bygget har ikke automatisk
oppdatering; butikken eller Intune oppdaterer. Før innsending: `Identity Name` og `Publisher` fra Partner
Center, og signering.

## macOS

### Uten administratorrettigheter
`Setika.app` kan legges i `~/Programmer` (brukerens egen programmappe) uten administrator. Appen må være
signert med Developer ID og notarisert for å starte uten advarsel (eierens steg, under).

### Jamf og Apple School Manager-MDM
- `sh pakking/macos/lag-pkg.sh target/release/bundle/macos/Setika.app Setika.pkg` lager en
  komponentpakke som legger appen i `/Programmer`. MDM-en installerer den som root, så eleven trenger ingen
  rettigheter. Pakken må signeres med *Developer ID Installer* (`productsign`) for Jamf og
  `InstallEnterpriseApplication` i MDM.
- Skolens valg for oppdatering: konfigurasjonsprofilen `pakking/macos/no.setika.desktop.mobileconfig`
  (domenet `no.setika.desktop`, nøkkelen `AutoUpdate`, `false` slår av og låser). Bytt `PayloadUUID` og
  `PayloadOrganization`. Bare verdier fra en profil teller (tvungne «managed preferences»); det eleven selv
  skriver med `defaults write`, ignoreres.

### Mac App Store
`pakking/macos/appstore.entitlements` (sandkasse, filer eleven velger, utskrift, og `network.client`, som WKWebView trenger for å vise appen selv om den ikke henter noe utenfra) og
`pakking/macos/tauri.appstore.conf.json` (kategori Education). Bygg:
`cargo tauri build --bundles app --config ../pakking/macos/tauri.appstore.conf.json`, deretter signering med
«Apple Distribution» og provisioning-profilen fra App Store Connect, og `productbuild` til en `.pkg` for
opplasting. Butikkbygget har ikke automatisk oppdatering.

## Linux
- **AppImage:** `chmod +x Setika_*.AppImage` og start; ingen installasjon og ingen rettigheter.
- **.deb:** `sudo apt install ./Setika_*.deb` (krever administrator).
- **Snap Store:** `snap/snapcraft.yaml` bygger appen fra kilden (Rust, Node, pnpm og Pyodide hentes under
  bygget), med streng sandkasse (`strict`), GNOME-utvidelsen (WebKitGTK og filvelgeren gjennom portalen),
  `home` og `removable-media`, og uten nettverk. AppStream-fila `pakking/linux/no.setika.desktop.metainfo.xml`
  gir beskrivelsen. Bygg: `snapcraft pack` i rotmappa (LXD), eller jobben `snap` i `pakking.yml`. Installasjon
  fra butikken (`snap install setika`) krever administrator eller at skolen ruller den ut.
  **Hvorfor Snap Store og ikke Flathub** (agentens valg i rettingsrunden): Flathub bygger uten nett, så
  manifestet måtte hatt alle Rust-pakker, alle pnpm-pakker og hele Pyodide-settet som genererte, låste kilder,
  og `pnpm pyodide` (uv, forhåndskompilering) måtte skrives om for et bygg uten nett. Snap Stores bygg
  (Launchpad, `snapcraft` i LXD) har nett, så hele bygget kan beskrives i repoet med de samme låste
  versjonene som ellers (`rust-toolchain.toml`, `mise.toml`, `ui/package.json`, låsefilene).
- **Skolens valg for oppdatering:** `/etc/setika/policy.json` med `{"autoUpdate": false}`.

`.github/workflows/pakking.yml` (bare manuell start) lager `Setika.pkg`, AppImage, `.deb` og snap-pakken på
GitHub.

## Automatisk oppdatering
`src-tauri/src/update.rs`, med Tauris oppdateringsplugin (signerte pakker, minisign).
- **Av til eieren har lagt inn nøkkel og adresse.** Pluginen registreres bare når konfigen har
  `plugins.updater` med `pubkey` og `endpoints`. Bygget som sendes ut nå, har ingen.
- **Når den er på:** appen henter én fast adresse (`latest.json`) ved oppstart og laster ned en ny versjon i
  bakgrunnen. Den installeres når appen avsluttes på vanlig måte, aldri midt i arbeidet. På Windows kjører
  installasjonsprogrammet stille (`/S`) uten å starte appen igjen.
- **Under eksamen:** verken sjekk, nedlasting eller installasjon (`may_update`). Starter eksamen mens en sjekk
  eller nedlasting pågår, avbrytes den (`Updates::stop`, kalt fra `exam::mirror`), og hver nettoperasjon sjekker
  først på nytt.
- **Bare der eleven kan bytte ut appen selv** (`installable`): NSIS per bruker på Windows, AppImage på Linux,
  og på macOS bare når `Setika.app` og mappen den ligger i er skrivbare. En app MDM-en har lagt i
  `/Programmer` og en `.deb` oppdateres ikke av appen (pluginen ville ellers bedt om administratorpassordet);
  der oppdaterer styringsløsningen eller pakkesystemet, og skolen kan like gjerne sette `AutoUpdate` til av.
- **Hvem bestemmer:** skolen (over) går foran eleven, og skolens valg leses på nytt hver gang (før sjekk,
  nedlasting, installasjon og når eleven endrer valget), så en policy satt mens appen er åpen gjelder straks. Eleven slår den av under Innstillinger → Generelt →
  Oppdatering. Bryteren vises bare når bygget har oppdatering og appen kan bytte ut seg selv (`installable`),
  og den er låst når skolen har bestemt.
- **Personvern:** forespørselen har IP-adresse, tid og `User-Agent: tauri-plugin-updater/<versjon>`, ingen
  variabler i adressen ([personvern.md](personvern.md)). «Om Setika» viser avsnittet `privacy.update` bare i
  bygg med oppdatering.
- **D355:** bare nyeste versjon hostes. `latest.json` peker alltid på nyeste.
- **Butikkbygg** (App Store, Microsoft Store, Snap Store) og MSIX har ikke denne oppdateringen; butikken
  oppdaterer.

### Slik slår eieren den på
1. Lag nøkkelparet: `cargo tauri signer generate -w ~/.tauri/setika.key`. Den private nøkkelen og passordet
   holdes utenfor git (nøkkelringen).
2. Lim den offentlige nøkkelen inn i `pubkey` i `pakking/oppdatering/tauri.updater.conf.json`, og velg
   adressen i `endpoints` (forslaget er `https://cas.lektorseland.no/desktop/latest.json`, ikke satt opp).
3. Bygg med `TAURI_SIGNING_PRIVATE_KEY` og `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` i miljøet:
   `cargo tauri build --config ../pakking/oppdatering/tauri.updater.conf.json`. `createUpdaterArtifacts`
   lager `.sig`-filene og oppdateringspakkene (`.app.tar.gz`, NSIS `-setup.exe`, AppImage).
4. Legg pakkene og `latest.json` (versjon, dato, og per plattform `url` og innholdet i `.sig`) på adressen.

## Prøvd og ikke prøvd
| Hva | Status |
|---|---|
| NSIS stille installasjon og avinstallering i Windows-VM-en, tilknytning i HKCU | [kjørt] 2026-12-14 ([#25](https://github.com/atseland/Setika/issues/25)), som `elev`, som er administrator |
| Installasjon som vanlig bruker uten administratorrettigheter: Intune-kommandoene `install.cmd` og `uninstall.cmd` og `detect.ps1` som standardbrukeren `setikaprove` (bare `BUILTIN\Users`, Medium-nivå); programfila i `%LOCALAPPDATA%\Setika`, nøkkelen i HKCU, ingen HKLM-nøkkel og ingenting i Program Files; `.setika` registrert; appen lever etter 15 s; borte etter avinstallering | [kjørt] 2026-12-20 i Windows-VM-en, NSIS-pakken fra `windows-installer.yml` på `21f85303` (kjøring 50552266962), `prove-uten-admin.ps1`: `RESULTAT: OK` |
| Skolens valg, elevens valg og eksamen i `may_update`; Linux-policyfila; at bygget som sendes ut ikke har oppdatering | [kode] tester i `src-tauri/src/update.rs` |
| Registeret (Windows) og managed preferences (macOS) | [kode], ikke prøvd med en ekte policy eller profil |
| Oppdatering ende til ende (sjekk, nedlasting, installasjon ved avslutning) | uprøvd: krever nøkkel og adresse |
| Intune-opplasting, Jamf, MDM, Partner Center, App Store Connect, Snap Store | uprøvd: krever kontoer |
| `Setika.pkg` av en debug-`.app` på macen (`lag-pkg.sh`): installeres i `/Applications`, `auth="root"`, oppgraderer samme bundle-ID | [kjørt] 2026-12-19, ikke installert |
| App Store-sandkassen: ad hoc-signert med `appstore.entitlements`, appen starter, regner rader og gjenoppretter sikkerhetskopien etter omstart (datamappen i `~/Library/Containers/`) | [kjørt] 2026-12-19 på macen, debug-bygg; uten `network.client` var vinduet tomt. Ikke prøvd: filvelger, dobbeltklikk i Finder, én kopi og PDF i sandkassen |
| Byggesteget i `snap/snapcraft.yaml` (`override-build`) i en ren `ubuntu:24.04`-container på hermes: verktøyene hentes, UI og `cargo build --release` går, og filene havner i installasjonsmappa | [kjørt] 2026-12-20 på `d286fd9d`; ikke selve `snapcraft pack` i LXD (hermes har verken snapcraft eller LXD), og snap-pakken er ikke startet |
| MSIX, `Setika.pkg`, AppImage, `.deb` og snap-pakken bygges på GitHub; snap-jobben er et fullt `snapcraft pack` i LXD | [kjørt] 2026-12-20 på `21f85303`: `windows-installer.yml` (50552266962) og `pakking.yml` (50552269550) grønne. Pakkene er bygget, ikke installert eller startet (MSIX, pkg, AppImage, .deb, snap) |

### Prøven i VM-en
I Windows-VM-en, i et PowerShell-vindu startet som administrator (å lage brukeren krever det):
`powershell -ExecutionPolicy Bypass -File Z:\pakking\windows\prove-uten-admin.ps1 -Pakke Z:\Setika_<versjon>_x64-setup.exe`.
Skriptet lager den lokale standardbrukeren `setikaprove` (ikke i Administratorer), og kjører som den:
`whoami /groups`, stille installasjon, sjekk av fil, nøkkel, tilknytning og at appen starter, `detect.ps1`,
stille avinstallering og `detect.ps1` igjen. Det skriver `RESULTAT: OK` eller `FEIL`.

## Det eieren må gjøre
1. Kodesignering for Windows (sertifikat, for SmartScreen) og MSIX-signering; Partner Center-konto og
   `Identity` i `AppxManifest.xml`; innsending til Microsoft Store.
2. Apple Developer-konto: Developer ID Application og Installer, notarisering, App Store Connect,
   provisioning-profil og innsending til Mac App Store.
3. Snap Store: registrere navnet `setika` (snapcraft.io-konto), koble repoet til byggetjenesten eller laste opp
   snap-pakken fra workflowen, og be om gjennomgang av `home` og `removable-media` hvis butikken krever det.
4. Automatisk oppdatering: nøkkelparet, adressen og `latest.json` på serveren («Slik slår eieren den på»).
   Ny adresse på cas.lektorseland.no krever ja.
5. Prøve Intune, Jamf og MDM med en ekte skole.
