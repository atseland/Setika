#!/bin/sh
# Lager Setika.pkg til Jamf og andre MDM-er av en ferdig Setika.app (docs/utrulling.md, "macOS").
# Pakken legger appen i /Programmer; MDM-en installerer den som root, så eleven trenger ikke
# administratorrettigheter. Usignert: `productsign` med «Developer ID Installer» er eierens steg.
#   sh pakking/macos/lag-pkg.sh target/release/bundle/macos/Setika.app [ut.pkg]
set -eu
app=${1:?bruk: lag-pkg.sh <Setika.app> [ut.pkg]}
out=${2:-Setika.pkg}
version=$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$app/Contents/Info.plist")
root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
ditto "$app" "$root/Setika.app"
pkgbuild --root "$root" --install-location /Applications --identifier no.setika.desktop \
  --version "$version" --component-plist /dev/stdin "$out" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><array><dict>
  <key>RootRelativeBundlePath</key><string>Setika.app</string>
  <key>BundleIsRelocatable</key><false/>
  <key>BundleIsVersionChecked</key><true/>
  <key>BundleHasStrictIdentifier</key><true/>
  <key>BundleOverwriteAction</key><string>upgrade</string>
</dict></array></plist>
PLIST
echo "$out (Setika $version)"
