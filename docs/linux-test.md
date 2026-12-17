# Linux-testmiljøet på hermes

Den ekte Tauri-appen (WebKitGTK, Wayland) kjørt på hermes, Ubuntu 24.04 med GNOME. Satt opp 2026-12-15
for B1 (vindusbytte med halvferdig tekst) og `ui/e2e-app`. Ingen push trengs: bygget skjer på hermes
fra en kopi av arbeidstreet.

## Kjøre
`sh ui/e2e-app/linux/kjor.sh [e2e-app/<fil>.test.mjs …]` fra macen. Uten filer kjøres alle i `e2e-app/`
(ca. halvannet minutt uten bygget). Skriptet speiler sporede og
nye filer (også ucommittede endringer) til `~/.local/share/setika-linux-test/repo` på hermes, bygger
UI-et og appen med `custom-protocol,e2e-webdriver` (debug, `e2e-app/bygg.sh`; første bygg 3,5 min,
senere bygg er inkrementelle) og kjører testene. Loggen lagres i `<git-common-dir>/linux-e2e/`.
Valg: `E2E_LINUX_BYGG=0` (hopp over bygget), `E2E_LINUX_OPPLOSNING=BxH` (standard 1280x800),
`E2E_LINUX_SKJERMBILDER=1` (skjermbildene fra `ui-review.mjs` til `ui/e2e-app/skjermbilder/linux/`).
`e2e-webdriver` er bare i dette debug-bygget på hermes, aldri i et bygg som sendes ut.

Delene (`ui/e2e-app/linux/`): `kjor.sh` (macen), `e2e.sh` (kjører på hermes), `tastatur.py` (virtuelt tastatur).

## Hvorfor en egen mutter
- **Hermes har ingen skjerm koblet til** (alle DRM-utganger er `disconnected`). GNOME-økta der har derfor
  ingen monitor, og WebKit regner alle vinduer som skjulte: `document.visibilityState` er `hidden`, 3D
  tegner ikke og 2D-grafikken mangler (første forsøk: aksenavn-testen fant ingen boks). [kjørt]
- `e2e.sh` starter i stedet en egen økt-buss (`dbus-launch`) og en headless mutter (`mutter --headless
  --wayland --no-x11 --virtual-monitor 1280x800`, samme kompositor som GNOME) på et eget Wayland-socket.
  Appen kjører som en ekte Wayland-klient (`GDK_BACKEND=wayland`). Brukerens GNOME-økt røres ikke. Alt
  stoppes på PID når skriptet avslutter (kontrollert: ingen igjenstående prosesser etter kjøringene).
- Uten tastatur på setet gir mutter aldri tastaturfokus: `document.hasFocus()` er `false`, og et vindusbytte
  gir ingen `blur`/`focus`. `tastatur.py` åpner en `org.gnome.Mutter.RemoteDesktop`-økt og trykker Shift
  én gang, så finnes tastaturet; testene sender ekte tastetrykk gjennom den via en FIFO.
- `E2E_APP_FOCUS=1` er satt (appen i bakgrunnsmodus `focused(false)` får aldri fokus å miste).
- Det trengs verken `tauri-driver` eller `WebKitWebDriver`: appen har WebDriver-serveren i seg
  (`tauri-plugin-wdio-webdriver`, `driverProvider: "embedded"`, WebKitGTK-støtte i `platform/linux.rs`).
  Oppgaven nevnte `webkit2gtk-driver` og `tauri-driver`; de er **ikke** installert, fordi de ikke brukes.

## Installert på hermes (2026-12-15, apt, med sudo)
| Pakke | Hvorfor |
|---|---|
| `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev`, `libssl-dev`, `patchelf`, `pkg-config` | byggeavhengighetene til Tauri 2 på Linux |
| `mutter` (46.2), `dbus-x11` | headless Wayland-kompositor og `dbus-launch` |
| `xdotool`, `wmctrl`, `grim`, `imagemagick`, `rsync` | kom med i første installasjon; **ikke brukt** (`xdotool`/`wmctrl` styrer bare X11, `grim` er ikke prøvd mot mutter). Kan fjernes |
`zenity` (var der fra før) er det «andre vinduet» i B1-testen. Rust, Node og pnpm kom fra mise fra før.
Verktøy utenom apt er ikke lagt i `maskin`, siden ingenting nytt ble installert med mise. Et bygg bruker
ca. 4,8 GB i `~/.local/share/setika-linux-test/` (mest `target/`).

## B1 på Linux (kjørt 2026-12-15, app fra e2cb83e6 pluss testene her)
Ekte vindusbytte: zenity åpner et vindu og tar fokus, appen får `blur`; zenity lukkes, appen får fokus
tilbake. Ekte tastetrykk i feltet før byttet. Hendelsene nettsiden ser, i rekkefølge (fra loggen):

| Felt | Bytte bort | Retur |
|---|---|---|
| aksenavn, sannsynlighet, regnearkcelle (likt i alle tre) | `blur` (feltet), `blur` (window) | `focus` (window), `focus` (feltet), og så en gang til `focus` (window), `focus` (feltet) |

- Ingen `change`, `focusout` eller `visibilitychange` ved byttet. **Rekkefølgen er en annen enn på macOS** (der
  kom `change` først, deretter `blur` på feltet og på window): i WebKitGTK sendes ingen `change` ved
  vindusbytte, så B1-feilen (innsending ved bytte) kan ikke oppstå der. [kjørt]
- `focus` kommer **to ganger** ved retur (hver gang først på window, så på feltet). Appen tåler det. [kjørt]
- Teksten står i feltet både under byttet og etter returen, `document.activeElement` er fortsatt feltet,
  parameteren er ikke sendt inn, og Enter sender inn. 3 av 3 i `vindusbytte-linux.test.mjs`; de 4 syntetiske
  testene i `vindusbytte.test.mjs` er også grønne.

## `ui/e2e-app` på Linux (hele katalogen, ca. halvannet minutt uten bygget)
39 av 39 bestått (2026-12-15, etter at PDF-eksporten ble bygget): `aksenavn`, `gjennomgang` (16),
`oppgaver`, `pdf` (5), `smoke` (5, inkludert 3D/WebGL med innhold i skjermbildet og «Om Setika») og
de to vindusbytte-filene. Skjermbildene fra
`ui-review.mjs` (15 stk., 1280 × 800) viser 2D, 3D (WebGL tegner flaten og kula), regneark, Python,
sannsynlighet og kalkulator uten synlige feil; de ligger utenfor repoet i `ui/e2e-app/skjermbilder/linux/`.
`skjermleser/` (VoiceOver) er macOS-testen og er ikke kjørt.

## PDF-eksporten (kjørt 2026-12-15)
`pdf.rs` skriver ut med `WebKitPrintOperation` til GTK sin «skriv til fil»-skriver. To forskjeller fra
macOS og Windows gjelder bare appen på Linux: sidene er 2 px lavere i utskriften (ellers kommer en tom
side etter hver; `WEBKITGTK_PRINT` i `ui/src/answers/delivery.ts`), og regnearkcellene har ikke
`tabular-nums`, verken i forhåndsvisningen, når radene måles eller i utskriften (ellers får sifrene
ingen Unicode-verdi i PDF-en; `.d-webkitgtk` i `delivery.css`). PDF-ene fra testen på 1, 3, 13 og
20 sider ble sett over på hermes (`pdfinfo`, `pdftotext`, `pdftoppm`): A4, ingen tomme sider, ingenting
klippet, toppteksten i samme høyde på alle sidene. Rester står i [gjenstar.md](gjenstar.md), E73.
GTK oversetter navnet på «skriv til fil»-skriveren. Hermes har bare engelske GTK-oversettelser, så testen
er også kjørt med `gtk30.mo` fra `language-pack-gnome-nb-base` (hentet med `apt-get download`, ikke
installert, og pekt på med et midlertidig `LD_PRELOAD`-bibliotek): skriveren het «Skriv ut til fil», 5/5.
Mac-`clippy` kompilerer aldri Linux-koden; kjør `cargo clippy -p setika-app --all-targets -- -D warnings`
i kopien på hermes når `#[cfg(target_os = "linux")]` endres.

## Rettet i testkoden (ikke i appen)
- `e2e-app/linux/e2e.sh`: ryddingen stoppet ved første hjelpeprosess som alt var borte (`set -e`), så
  mutter og økt-bussen ble liggende. Skriptet venter nå også på Mutters `RemoteDesktop`-tjeneste før
  tastaturet startes (en kjøring feilet fordi tjenesten ikke var registrert ennå).
- `e2e-app/app.mjs`, `guardLifetime`: Linux-`ps` har ikke `-E`, så vakta som dreper en app som er igjen, feilet
  stille med «unsupported SysV option». Linux bruker nå `ps axeww` (BSD-formen viser miljøet).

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
