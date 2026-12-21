#!/bin/sh
# Lenker eierens lokale filer (som git ignorerer) fra hovedmappen inn i en ny worktree, slik at agentene der får
# samme oppsett. T3 Code kjører skriptet når en worktree lages (t3.json); det kan også kjøres for hånd i en worktree.
# Finnes ikke filene i hovedmappen (andres kloner), gjør skriptet ingenting.
set -eu

wt="$(git rev-parse --show-toplevel)"
hoved="$(cd "$(git rev-parse --git-common-dir)/.." && pwd -P)"
[ "$(cd "$wt" && pwd -P)" = "$hoved" ] && exit 0

for sti in CLAUDE.local.md kjoring .claude/agents .claude/hooks .claude/settings.local.json; do
  [ -e "$hoved/$sti" ] || continue
  [ -e "$wt/$sti" ] || [ -L "$wt/$sti" ] && continue
  mkdir -p "$(dirname "$wt/$sti")"
  ln -s "$hoved/$sti" "$wt/$sti"
  echo "oppsett-worktree: $sti -> $hoved/$sti"
done
