# Spor `utrulling` (KR16, D354, D355)

Gren `t3/school-deployment-packaging`. Hovedagent Opus 5.5 medium. Kart for IT-ansvarlige: `docs/utrulling.md`.

## Ferdig
- **Automatisk oppdatering** `src-tauri/src/update.rs` (tauri-plugin-updater 2.14): registreres bare når konfigen har
  `plugins.updater.pubkey` og `endpoints` (malen `pakking/oppdatering/tauri.updater.conf.json`, tom nøkkel). Sjekk
  ved oppstart, nedlasting i bakgrunnen, installasjon bare ved vanlig avslutning (`RunEvent::Exit`, etter siste
  sikkerhetskopi), aldri under eksamen. Skolens valg (HKLM/HKCU `Software\Policies\Setika\AutoUpdate`, macOS
  tvungen managed preference `AutoUpdate`, Linux `/etc/setika/policy.json`) går foran elevens (fila
  `oppdatering-av` i datamappen). Skallkommandoene `update_settings`, `set_auto_update` (ikke kontrakten).
  Tester: `the_school_decides_before_the_student_and_the_exam_before_both`, `the_shipped_config_has_no_updater`,
  `the_template_needs_a_key_and_an_address_before_it_counts`, `the_linux_policy_file_sets_or_leaves_the_choice`,
  `the_student_choice_is_a_file_in_the_data_folder`. Feilkodene `update.locked`, `update.noFolder`.
- **UI:** bryter under Innstillinger → Generelt → Oppdatering, bare i bygg med oppdatering, låst når skolen har
  bestemt; `privacy.update` i «Om Setika» bare i slike bygg. `docs/personvern.md` har raden.
  Skjermbilde `kjoring/skjermbilder/KR16/innstillinger-oppdatering.png` (mørkt tema: macen står i mørkt, og
  klikk med System Events er ikke tillatt).
- **pakking/**: Intune (`install.cmd`, `uninstall.cmd`, `detect.ps1`), ADMX/ADML og `av.reg`, MSIX
  (`AppxManifest.xml`, `lag-msix.ps1`), macOS (`lag-pkg.sh`, `appstore.entitlements`, `tauri.appstore.conf.json`,
  `no.setika.desktop.mobileconfig`), Linux (Flatpak-manifest og AppStream), VM-prøven `prove-uten-admin.ps1`.
- **Workflows:** `pakking.yml` (macOS-pkg, AppImage, .deb, Flatpak) og MSIX-steg i `windows-installer.yml`.
- **Kjørt på macen:** `lag-pkg.sh` på debug-`.app`; App Store-sandkassen (ad hoc-signert) starter og regner, og
  sikkerhetskopien overlever omstart; uten `network.client` var vinduet tomt. Bygg med dummy-nøkkel: bryteren
  vises, sjekken mot ugyldig adresse feiler stille i stderr.
- Tester etter fletting av main: clippy workspace, nextest setika-app 47/47, messages 4/4, `pnpm -C ui build`,
  e2e:files (7 filer) 68 ok, `e2e:app` 52/52, `smoke:web` 11 ok.

- Etter advisor-runden (648060ce): oppdatering bare når eleven kan bytte ut appen selv (`installable`; pluginen
  ber ellers om administratorpassord på macOS og bruker pkexec/sudo for .deb); `choose` testet rundt; malen lest
  som pluginens `Config`; `install.cmd` gir installasjonens kode; VM-prøven kjører Intune-kommandoene; MSIX og
  Flatpak går etter de andre pakkene i workflowene. Windows-registerkoden kryss-sjekket alene mot
  `x86_64-pc-windows-msvc` (kladdcrate); hele appen kan ikke kryss-sjekkes fra macen (`ring` trenger Windows-SDK).
  `e2e:app` 52/52 på 648060ce. Skjermbildet er i mørkt tema (avvik fra briefen: temaet kan ikke byttes uten klikk).

## Pågår
- Venter på PL: flett og push (G3), så kjører sporet `windows-installer.yml` og prøven uten admin i VM-en.

## Forkastet
- Sjekk fra JS-pluginen: ville krevd CSP-endring (og Caddyfile). Sjekken går fra Rust.
- MSI: krever administrator.

## Avtaler med PL
- Windows-prøven krever et pushet bygg; meldes med hash.

## Neste
- I VM-en: `gh workflow run windows-installer.yml --ref main`; `gh run download <id> -n setika-windows-installer
  -D <scratch>`; `scp -r pakking/windows <pakke> hermes:~/.local/share/windows-test/shared/`; kjør i VM-en som jobb
  (jobbkøen installerte SEB med `/quiet`, så den har trolig full rett; ellers et PowerShell-vindu som
  administrator via noVNC): `prove-uten-admin.ps1 -Pakke Z:\Setika_0.1.0_x64-setup.exe`. Les `RESULTAT:` og
  gruppelista i loggen; legg resultatet i `docs/utrulling.md` og P5 i rapporten. Første bygg kompilerer også
  Windows-koden i `update.rs` for første gang. MSIX-steget i workflowen
  prøves samtidig. `pakking.yml` kan kjøres for macOS- og Linux-pakkene.
- Etter testen: `~/Library/Containers/no.setika.desktop` på macen er laget av sandkasseprøven.
