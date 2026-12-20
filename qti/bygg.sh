#!/bin/sh
# Bygger QTI-pakken (KR15, docs/tao.md) til qti/setika-qti.zip, og registreringspakken for TAOs PCI-register
# til qti/setika-pci.zip (fra samme kjøredel): QTI 2.2 med IMS PCI (TAO CE importerer ikke QTI 3.0).
# pakke/ har manifestet og oppgaven, setika-pci/ kjøredelen av PCI-en. SETIKA_URL setter adressen rammen åpner
# (standard: proxyen fra qti/proving/ramme.mjs). PROVE setter prøvens navn, så hvert forsøk i TAO kan få sitt eget.
set -eu
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cp -R pakke/. "$tmp/"
sed "s|<property key=\"url\">[^<]*<|<property key=\"url\">${SETIKA_URL:-http://localhost:8701/app/}<|" \
  pakke/setika-oppgave/qti.xml >"$tmp/setika-oppgave/qti.xml"
sed "s|title=\"Setika-prøve\"|title=\"${PROVE:-Setika-prøve}\"|" pakke/setika-prove.xml >"$tmp/setika-prove.xml"
mkdir -p "$tmp/setika-oppgave/setika/runtime"
cp setika-pci/setika/runtime/setika.js "$tmp/setika-oppgave/setika/runtime/"
rm -f setika-qti.zip
(cd "$tmp" && zip -qr "$OLDPWD/setika-qti.zip" .)
rm -f setika-pci.zip
(cd setika-pci && zip -qr ../setika-pci.zip imsPciCreator.json setika)
echo "qti/setika-qti.zip qti/setika-pci.zip"
