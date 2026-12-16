#!/bin/sh
# Bygger den ekte appen for e2e-app/: debug-binær (ikke --release) med UI innebygd og WebDriver-pluginen.
# - `custom-protocol` gjør at binæren laster ui/dist i stedet for devUrl (localhost:1420).
# - `e2e-webdriver` tar med tauri-plugin-wdio-webdriver; featuren er avslått ellers (eksamensmodus).
# Ingen capability trengs: pluginen har ingen IPC-kommandoer. Isolasjon av tilstand (datamappe og
# webviewens lagring) skjer i appen når testen setter SETIKA_E2E_TEMP_DATA, se app.mjs.
set -e
cd "$(dirname "$0")/.."
pnpm build
cd ..
cargo build -p setika-app --features custom-protocol,e2e-webdriver
# Testene starter bare denne kopien: et vanlig debug-bygg kan erstatte target/debug/setika-app når
# som helst, og uten featuren ignorerer appen testens datamappe og åpner brukerens ekte data.
cp target/debug/setika-app target/debug/setika-app-e2e
