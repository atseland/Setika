#!/bin/sh
# Kjører skjermlesertestene (VoiceOver) én om gangen og rydder etterpå uansett utfall. VoiceOver er
# bare én på maskinen, så filene kjøres serielt. Startes av `pnpm -C ui a11y:voiceover` (via køen).
cd "$(dirname "$0")/../.." || exit 1
node --test --test-concurrency=1 e2e-app/skjermleser/*.test.mjs
kode=$?
node e2e-app/skjermleser/rydd.mjs || [ "$kode" -ne 0 ] || kode=1
exit "$kode"
