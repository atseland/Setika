#!/bin/sh
# `pnpm -C ui a11y:voiceover`: tar den eksklusive låsen (VoiceOver er én på maskinen, så to kjøringer må
# ikke styre den samtidig), rydder etter en tidligere kjøring som døde, kjører forhåndssjekken og så
# testen via køen, og rydder og slipper låsen etterpå uansett utfall, også ved INT/TERM.
cd "$(dirname "$0")/../.." || exit 1

node e2e-app/skjermleser/laas.mjs ta $$ >/dev/null || exit 1
child=
cleanup() {
  node e2e-app/skjermleser/rydd.mjs
  node e2e-app/skjermleser/laas.mjs slipp $$
}
trap 'trap - EXIT; [ -n "$child" ] && kill "$child" 2>/dev/null; [ -n "$child" ] && wait "$child" 2>/dev/null; cleanup; exit 143' INT TERM
trap 'cleanup' EXIT

node e2e-app/skjermleser/rydd.mjs || exit 1
node e2e-app/skjermleser/forhandssjekk.mjs || exit 1

sh e2e/testkjor.sh --uten-gjenbruk --bygg 'sh e2e-app/bygg.sh' -- sh e2e-app/skjermleser/kjor.sh &
child=$!
wait "$child"
kode=$?
child=
exit "$kode"
