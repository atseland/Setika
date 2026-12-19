#!/bin/sh
# Bygger QTI-pakken (KR15, docs/tao.md) til qti/setika-qti.zip: QTI 2.2 med IMS PCI (TAO CE importerer ikke QTI 3.0).
# pakke/ har manifestet og oppgaven, setika-pci/ kjøredelen av PCI-en. SETIKA_URL setter adressen rammen åpner
# (standard: proxyen fra qti/proving/ramme.mjs).
set -eu
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cp -R pakke/. "$tmp/"
sed "s|<pci:property key=\"url\">[^<]*<|<pci:property key=\"url\">${SETIKA_URL:-http://localhost:8701/app/}<|" \
  pakke/setika-oppgave/qti.xml >"$tmp/setika-oppgave/qti.xml"
mkdir -p "$tmp/setika-oppgave/setika/runtime"
cp setika-pci/setika/runtime/setika.js "$tmp/setika-oppgave/setika/runtime/"
rm -f setika-qti.zip
(cd "$tmp" && zip -qr "$OLDPWD/setika-qti.zip" .)
echo "qti/setika-qti.zip"
