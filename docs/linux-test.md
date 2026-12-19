# Linux-testmiljøet på hermes

Den ekte Tauri-appen (WebKitGTK, Wayland) kjørt på hermes, Ubuntu 24.04 med GNOME, for `ui/e2e-app`.
Ingen push trengs: bygget skjer på hermes fra en kopi av arbeidstreet.

## Kjøre
`sh ui/e2e-app/linux/kjor.sh [e2e-app/<fil>.test.mjs …]` fra macen. Uten filer kjøres alle i `e2e-app/`
(ca. halvannet minutt uten bygget). Skriptet speiler sporede og
nye filer (også ucommittede endringer) til `~/.local/share/setika-linux-test/repo` på hermes, bygger
UI-et og appen med `custom-protocol,e2e-webdriver` (debug, `e2e-app/bygg.sh`; første bygg 3,5 min,
senere bygg er inkrementelle) og kjører testene. Loggen lagres i `<git-common-dir>/linux-e2e/`.
Valg: `E2E_LINUX_BYGG=0` (hopp over bygget), `E2E_LINUX_OPPLOSNING=BxH` (standard 1280x800),
`E2E_LINUX_SKJERMBILDER=1` (skjermbildene fra `ui-review.mjs` til `ui/e2e-app/skjermbilder/linux/`).
`e2e-webdriver` er bare i dette debug-bygget på hermes, aldri i et bygg som sendes ut.
`skjermleser/` (VoiceOver) er macOS-testen og kjøres ikke her.

Delene (`ui/e2e-app/linux/`): `kjor.sh` (macen), `e2e.sh` (kjører på hermes), `tastatur.py` (virtuelt tastatur),
`mappe.sh` (sjekker målmappen før speilingen).

## Hvorfor en egen mutter
- **Hermes har ingen skjerm koblet til** (alle DRM-utganger er `disconnected`). GNOME-økta der har derfor
  ingen monitor, og WebKit regner alle vinduer som skjulte: `document.visibilityState` er `hidden`, 3D
  tegner ikke og 2D-grafikken mangler. [kjørt]
- `e2e.sh` starter i stedet en egen økt-buss (`dbus-launch`) og en headless mutter (`mutter --headless
  --wayland --no-x11 --virtual-monitor 1280x800`, samme kompositor som GNOME) på et eget Wayland-socket.
  Appen kjører som en ekte Wayland-klient (`GDK_BACKEND=wayland`). Brukerens GNOME-økt røres ikke. Alt
  stoppes på PID når skriptet avslutter.
- Uten tastatur på setet gir mutter aldri tastaturfokus: `document.hasFocus()` er `false`, og et vindusbytte
  gir ingen `blur`/`focus`. `tastatur.py` åpner en `org.gnome.Mutter.RemoteDesktop`-økt og trykker Shift
  én gang, så finnes tastaturet; testene sender ekte tastetrykk gjennom den via en FIFO.
- `E2E_APP_FOCUS=1` er satt (appen i bakgrunnsmodus `focused(false)` får aldri fokus å miste).
- Det trengs verken `tauri-driver` eller `WebKitWebDriver`: appen har WebDriver-serveren i seg
  (`tauri-plugin-wdio-webdriver`, `driverProvider: "embedded"`, med WebKitGTK-støtte i pluginen).
  `webkit2gtk-driver` og `tauri-driver` er derfor ikke installert.

## Installert på hermes (apt, med sudo)
| Pakke | Hvorfor |
|---|---|
| `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev`, `libssl-dev`, `patchelf`, `pkg-config` | byggeavhengighetene til Tauri 2 på Linux |
| `mutter` (46.2), `dbus-x11` | headless Wayland-kompositor og `dbus-launch` |
| `rsync` | speilingen fra macen (`kjor.sh`) |
| `xdotool`, `wmctrl`, `grim`, `imagemagick` | installert, men ikke brukt av testene (`xdotool`/`wmctrl` styrer bare X11) |
`zenity` (var der fra før) er det «andre vinduet» i `vindusbytte-linux.test.mjs`. Rust, Node og pnpm kom fra mise.
Et bygg bruker ca. 4,8 GB i `~/.local/share/setika-linux-test/` (mest `target/`).

## Kjent om WebKitGTK
- **Vindusbytte:** WebKitGTK sender ingen `change` når vinduet mister fokus, bare `blur` (feltet, så window);
  på macOS kommer `change` først. Ved retur kommer `focus` (window, så feltet) **to ganger**. Appen tåler begge. [kjørt]
- **PDF-eksporten:** `src-tauri/src/pdf.rs` skriver ut med `WebKitPrintOperation` til GTK sin «skriv til fil»-skriver.
  To forskjeller gjelder bare appen på Linux: sidene er 2 px lavere i utskriften (ellers kommer en tom side etter
  hver; `WEBKITGTK_PRINT` i `ui/src/answers/delivery.ts`), og regnearkcellene har ikke `tabular-nums` (ellers får
  sifrene ingen Unicode-verdi i PDF-en; `.d-webkitgtk` i `ui/src/styles/delivery.css`). GTK oversetter navnet på
  skriveren («Skriv ut til fil» på norsk); hermes har bare engelske GTK-oversettelser.
- Mac-`clippy` kompilerer aldri Linux-koden; kjør `cargo clippy -p setika-app --all-targets -- -D warnings`
  i kopien på hermes når `#[cfg(target_os = "linux")]` endres.

## Ikke verifisert
- GNOME Shell sin egen Alt+Tab, fokusregler og skrivebordsmeldinger: hermes har ingen monitor, og testen bruker
  mutter uten Shell. Et annet Wayland-vindu som tar fokus, er det nærmeste. X11-økt (Xorg/XWayland-klient) er ikke prøvd.
- Ekte mus (pekeren er ikke virtuell; WebDriver klikker), tastaturoppsett utenom amerikansk, IME, HiDPI-skalering.
- Pakking (`.deb`/AppImage), filtilknytning, åpne/lagre-dialoger (GTK-dialog/portaler er skrudd av med `GTK_USE_PORTAL=0`).
- PDF-eksport uten GTK sin fil-utskrift
  (`gtk-print-backends` uten `file`) og fra en pakket app (Flatpak har en egen utskriftsportal).
- WebGL kjører på hermes sin Intel-GPU (i915, Mesa); programvare-GL og andre GPU-er er ikke prøvd.
- Testkjøringen er gjort mot appen bygget på hermes med `rustc 1.100.1`, `webkit2gtk 2.52.6`; andre distroer og
  WebKitGTK-versjoner er ikke prøvd.

## Opprydding
Etter hver kjøring finnes ingen prosesser eller sockets igjen (kontrollert med `pgrep` og `ls /run/user/1000`).
Kopien på hermes speiler arbeidstreet (`rsync --delete`): filer som ikke finnes her, også rester fra et
annet spor som kjørte fra samme mappe, fjernes. Det `.gitignore` utelater (`target/`, `node_modules/`,
`dist/`), blir stående, så bygget forblir inkrementelt. Før speilingen sjekker `ui/e2e-app/linux/mappe.sh` at
målmappen er en ekte mappe under hjemmemappen uten symbolske lenker på veien; ellers stopper
kjøringen før noe slettes. Mappen er delt mellom alle worktrees: én kjøring
om gangen.

## Pakkene (KR16)
AppImage, `.deb` og snap-pakken for utrulling bygges av `.github/workflows/pakking.yml`, ikke på hermes; se
[utrulling.md](utrulling.md).
