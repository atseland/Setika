#!/bin/sh
# T7 (docs/tao.md): start, stopp eller fjern TAO Community Edition til prøving av Setika i TAO.
#   sh qti/tao/tao.sh start        TAO med COOP og COEP i sin egen Caddyfile (Setika får isolering)
#   sh qti/tao/tao.sh start-uten   TAO slik den kommer, uten headerne
#   sh qti/tao/tao.sh stopp        stopper containerne, beholder data
#   sh qti/tao/tao.sh fjern        fjerner containerne og volumene (all TAO-data)
# Prosjektnavnet er setika-tao; bare det prosjektet røres.
set -eu
cd "$(dirname "$0")"
RELEASE=2026.05-v1.1.1-public
IMAGE=quay.io/tao-ce/tao-ce@sha256:9093b5348d2132df68218aa63dac5253784e35b1c05a3a4d6105ae717602eff7
[ -f docker-compose.yml ] || curl -fsSLo docker-compose.yml \
  "https://github.com/tao-ce/tao-ce/releases/download/$RELEASE/docker-compose.yml"
dc() { docker compose -p setika-tao -f docker-compose.yml -f compose.override.yml "$@"; }

# TAOs egen Caddyfile med én blokk til: headerne gjelder alle svar fra TAO-domenet.
caddyfile() {
  docker run --rm --entrypoint cat "$IMAGE" /etc/tao-ce/config/Caddyfile >Caddyfile.tao
  awk '
    /^\tredir \/ \/portal\/ 302$/ && !done {
      print "\t# Setika (T7, docs/tao.md): isolering for Setika i en PCI-ramme."
      print "\theader {"
      print "\t\tCross-Origin-Opener-Policy same-origin"
      print "\t\tCross-Origin-Embedder-Policy require-corp"
      print "\t}"
      print ""
      done = 1
    }
    { print }
    END { if (!done) exit 1 }
  ' Caddyfile.tao >Caddyfile
  rm Caddyfile.tao
}

case "${1:-}" in
  start) caddyfile && dc -f compose.headere.yml up -d ;;
  start-uten) dc up -d --force-recreate tao ;;
  stopp) dc stop ;;
  fjern) dc down -v ;;
  *) echo "bruk: tao.sh start|start-uten|stopp|fjern" >&2; exit 2 ;;
esac
