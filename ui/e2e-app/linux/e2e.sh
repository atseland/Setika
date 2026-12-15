#!/bin/sh
# Kjører ui/e2e-app mot den ekte Linux-appen (WebKitGTK) på hermes. Kjøres PÅ hermes, fra ui/:
#
#   sh e2e-app/linux/e2e.sh [testfiler relativt til ui/ ...]     (uten filer: alle testfilene i e2e-app/)
#
# Hermes har ingen skjerm koblet til, så GNOME-økta der har ingen monitor, og WebKit regner alle
# vinduer som skjulte (`visibilityState` er «hidden», WebGL tegner ikke). Brukerens økt røres ikke:
# skriptet starter sin egen økt-buss og en headless mutter (samme Wayland-kompositor som GNOME) med
# én virtuell skjerm på et eget Wayland-socket, og appen kjører som en ekte Wayland-klient der.
# `tastatur.py` gir mutter et virtuelt tastatur, ellers får vinduet aldri tastaturfokus og tester
# av vindusbytte får ingen focus/blur. Alt som startes, stoppes på PID når skriptet avslutter.
#
# Det finnes ingen tauri-driver eller WebKitWebDriver her: appen har WebDriver-serveren i seg
# (featuren `e2e-webdriver`, `tauri-plugin-wdio-webdriver`).
#
# Valg: E2E_LINUX_OPPLOSNING=<BxH> (standard 1280x800), E2E_LINUX_BYGG=0 hopper over bygget,
# E2E_LINUX_SKJERMBILDER=1 tar skjermbildene til ui-review.mjs i stedet for å kjøre testene
# (til e2e-app/skjermbilder/linux/ på hermes; kjor.sh henter dem).
set -eu
here=$(cd "$(dirname "$0")" && pwd)
ui=$(cd "$here/../.." && pwd)
cd "$ui"
export PATH="$HOME/.local/share/mise/shims:$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
export XDG_RUNTIME_DIR="/run/user/$(id -u)"
files=${*:-$(echo e2e-app/*.test.mjs)}
oppl=${E2E_LINUX_OPPLOSNING:-1280x800}

if [ "${E2E_LINUX_BYGG:-1}" = 1 ]; then
  pnpm install --frozen-lockfile >/dev/null
  sh e2e-app/bygg.sh
fi

name="skolecas-linux-$$"
work=$(mktemp -d "${TMPDIR:-/tmp}/skolecas-linux-XXXXXX")
mutter_pid=""
kbd_pid=""
cleanup() {
  # `|| true`: en prosess som alt er borte, skal ikke stoppe ryddingen (`set -e`).
  [ -n "$kbd_pid" ] && kill "$kbd_pid" 2>/dev/null || true
  [ -n "$mutter_pid" ] && kill "$mutter_pid" 2>/dev/null || true
  [ -n "${DBUS_SESSION_BUS_PID:-}" ] && kill "$DBUS_SESSION_BUS_PID" 2>/dev/null || true
  rm -f "$XDG_RUNTIME_DIR/$name" "$XDG_RUNTIME_DIR/$name.lock"
  rm -rf "$work"
  return 0
}
trap cleanup EXIT
trap 'exit 130' INT TERM HUP

# Egen økt-buss: mutter og appen skal ikke snakke med brukerens GNOME Shell.
eval "$(dbus-launch --sh-syntax)"
mutter --headless --wayland --no-x11 --wayland-display="$name" --virtual-monitor "$oppl" >"$work/mutter.log" 2>&1 &
mutter_pid=$!
tries=0
until [ -S "$XDG_RUNTIME_DIR/$name" ]; do
  tries=$((tries + 1))
  [ "$tries" -le 50 ] || { echo "mutter startet ikke:" >&2; cat "$work/mutter.log" >&2; exit 1; }
  sleep 0.2
done

# Socketen finnes før mutter har registrert tjenesten `tastatur.py` bruker.
gdbus wait --session --timeout 10 org.gnome.Mutter.RemoteDesktop
mkfifo "$work/tast"
python3 "$here/tastatur.py" "$work/tast" >"$work/tastatur.log" 2>&1 &
kbd_pid=$!
tries=0
until grep -q klart "$work/tastatur.log" 2>/dev/null; do
  tries=$((tries + 1))
  [ "$tries" -le 50 ] || { echo "virtuelt tastatur startet ikke:" >&2; cat "$work/tastatur.log" >&2; exit 1; }
  sleep 0.2
done

export WAYLAND_DISPLAY="$name" GDK_BACKEND=wayland GTK_USE_PORTAL=0 NO_AT_BRIDGE=1
unset DISPLAY
# Vinduet må ha fokus (som bakgrunnsmodusen ellers fjerner) for at vindusbytte skal gi focus/blur.
export E2E_APP_FOCUS=1 E2E_LINUX_TASTER="$work/tast"
echo "oppløsning $oppl, Wayland-socket $name, $(echo "$files" | wc -w | tr -d ' ') testfil(er)"
code=0
if [ "${E2E_LINUX_SKJERMBILDER:-0}" = 1 ]; then
  node e2e-app/ui-review.mjs e2e-app/skjermbilder/linux || code=$?
else
  # shellcheck disable=SC2086
  node --test --test-concurrency=1 $files || code=$?
fi
echo "exit $code"
exit "$code"
