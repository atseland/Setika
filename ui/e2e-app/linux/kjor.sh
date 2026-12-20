#!/bin/sh
# Kjører ui/e2e-app mot den ekte Linux-appen (WebKitGTK) på hermes (docs/linux-test.md).
#
#   sh ui/e2e-app/linux/kjor.sh [testfiler relativt til ui/ ...]
#
# Speiler arbeidstreet (sporede og nye filer, også ucommittede endringer) til en egen mappe på
# hermes, bygger appen der med e2e-webdriver (debug) og kjører testene i en headless mutter, se
# linux/e2e.sh. Uten testfiler kjøres alle i e2e-app/. Loggen lagres i <git-common-dir>/linux-e2e/.
# Valg: E2E_LINUX_HOST (hermes), E2E_LINUX_OPPLOSNING (1280x800), E2E_LINUX_BYGG=0 (hopp over bygget),
# E2E_LINUX_SKJERMBILDER=1 (skjermbilder av hovedflatene i stedet for tester, til ui/e2e-app/skjermbilder/linux/).
set -eu
host=${E2E_LINUX_HOST:-hermes}
dir=.local/share/setika-linux-test/repo
ui=$(cd "$(dirname "$0")/../.." && pwd)
root=$(git -C "$ui" rev-parse --show-toplevel)
files=${*:-}
for f in $files; do
  case $f in *[!A-Za-z0-9._/-]* | *..*) echo "ugyldig testfil: $f" >&2; exit 2 ;; esac
  case $f in e2e-app/*.test.mjs) ;; *) echo "ikke en testfil i e2e-app/: $f" >&2; exit 2 ;; esac
  [ -f "$ui/$f" ] || { echo "finnes ikke: ui/$f" >&2; exit 2; }
done
oppl=${E2E_LINUX_OPPLOSNING:-1280x800}
case $oppl in [0-9]*x[0-9]*) ;; *) echo "ugyldig E2E_LINUX_OPPLOSNING (BxH): $oppl" >&2; exit 2 ;; esac

# `rsync --delete` sletter i målmappen: den må være en ekte mappe under hjemmemappen (mappe.sh).
ssh "$host" sh -s -- "$dir" < "$ui/e2e-app/linux/mappe.sh"
# Speil arbeidstreet: filer som ikke finnes her lenger (også rester fra et annet spor som brukte mappen),
# fjernes. Det .gitignore utelater (target/, node_modules/, dist/), er unntatt og blir stående.
(cd "$root" && rsync -a --delete --exclude=.git --filter=':- .gitignore' ./ "$host:$dir/")
echo "tester fra $(git -C "$root" rev-parse --short HEAD)$(git -C "$root" diff --quiet HEAD -- . || echo ' (med ucommittede endringer)')"
log="$(git -C "$ui" rev-parse --path-format=absolute --git-common-dir)/linux-e2e"
mkdir -p "$log"
log="$log/$(date +%Y%m%d-%H%M%S).log"
# mise.toml i repoet (KR6) må være godkjent i klonen, ellers stopper mise før testene.
ssh "$host" "export MISE_TRUSTED_CONFIG_PATHS=\$HOME/$dir && cd $dir/ui && E2E_LINUX_OPPLOSNING=$oppl E2E_LINUX_BYGG=${E2E_LINUX_BYGG:-1} E2E_LINUX_SKJERMBILDER=${E2E_LINUX_SKJERMBILDER:-0} sh e2e-app/linux/e2e.sh $files" 2>&1 | tee "$log" || true
if [ "${E2E_LINUX_SKJERMBILDER:-0}" = 1 ]; then
  rm -rf "$ui/e2e-app/skjermbilder/linux"
  mkdir -p "$ui/e2e-app/skjermbilder"
  rsync -a "$host:$dir/ui/e2e-app/skjermbilder/linux/" "$ui/e2e-app/skjermbilder/linux/"
fi
echo "logg: $log"
code=$(sed -n 's/^exit //p' "$log" | tail -1)
exit "${code:-1}"
