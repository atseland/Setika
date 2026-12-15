#!/bin/sh
# Kjører skjermlesertestene (VoiceOver) én om gangen og rydder etterpå uansett utfall, også når køen
# sender TERM eller INT. VoiceOver er bare én på maskinen, så filene kjøres serielt. Startes av
# `start.sh` (`pnpm -C ui a11y:voiceover`) via køen, mens start.sh holder låsen.
cd "$(dirname "$0")/../.." || exit 1

node --test --test-concurrency=1 e2e-app/skjermleser/*.test.mjs &
pid=$!
# Testprosessen stoppes på PID, og ryddingen kjøres før vi avslutter.
trap 'kill "$pid" 2>/dev/null; wait "$pid" 2>/dev/null; node e2e-app/skjermleser/rydd.mjs; exit 143' INT TERM
wait "$pid"
kode=$?
trap - INT TERM
node e2e-app/skjermleser/rydd.mjs || [ "$kode" -ne 0 ] || kode=1
exit "$kode"
