#!/bin/sh
# SEB-prøven i docs/webapp.md: isolering, en CAS-rad, omlasting som SEB gjør den og window.print().
#   pnpm -C ui build:web && pnpm -C ui serve:web &
#   sh ui/e2e-ekte/wkwebview/seb.sh [url] [--seb]
url=${1:-http://127.0.0.1:4173}
[ $# -gt 0 ] && shift

rad() { # rad-nummer, tekst
  echo "window.__setikaRpc('cas_eval', { row: $1, text: '$2', mode: 'exact', request: 10$1 }).then((r) => r.error ?? r.ok.status)"
}
rader="window.__setikaRpc('cas_rows', {}).then((r) => r.ok ? r.ok.map((row) => row.output?.text ?? null) : r.error)"
tilstand="({ type: performance.getEntriesByType('navigation')[0]?.type, historyLength: history.length, tab: sessionStorage.getItem('setika.tab') })"

exec swift "$(dirname "$0")/prove.swift" "$url" "$@" \
  "({ crossOriginIsolated: globalThis.crossOriginIsolated, SharedArrayBuffer: typeof SharedArrayBuffer })" \
  "$(rad 1 1+1)" "$(rad 2 'a := 5')" "$rader" \
  "new Promise((ferdig) => setTimeout(() => ferdig('kopien er tatt'), 2000))" \
  "$tilstand" --reload "$tilstand" "$rader" \
  "window.print()"
