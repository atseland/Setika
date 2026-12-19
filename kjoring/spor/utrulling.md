# Spor `utrulling` (KR16, D354, D355)

Gren `t3/school-deployment-packaging`. Hovedagent Opus 5.5 medium.

## Ferdig
- `src-tauri/src/update.rs`: automatisk oppdatering med tauri-plugin-updater 2.14, registrert bare når konfigen
  har `plugins.updater.pubkey` og `endpoints` (malen `pakking/oppdatering/tauri.updater.conf.json`, tom nøkkel).
  Sjekk ved oppstart, nedlasting i bakgrunnen, installasjon bare ved vanlig avslutning og aldri under eksamen.
  Skolens valg (HKLM/HKCU `Software\Policies\Setika\AutoUpdate`, macOS managed preferences `AutoUpdate`,
  Linux `/etc/setika/policy.json`) går foran elevens (fila `oppdatering-av` i datamappen).
  Kommandoene `update_settings` og `set_auto_update` i skallet (ikke kontrakten). Tester i `update.rs`.
  Lisenslista laget på nytt (`python3 ui/scripts/licenses.py`).

## Pågår
- Bryter i innstillingene og personvernteksten.
- `pakking/` (Intune, macOS-pkg, MSIX, Flatpak), `docs/utrulling.md`, VM-prøve uten admin.

## Forkastet
- Sjekk fra JS-pluginen: ville krevd CSP-endring (og Caddyfile). Sjekken går fra Rust.

## Avtaler med PL
- Windows-prøven krever et pushet bygg; meldes med hash.

## Neste
- UI-bryter, pakking, docs.
