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

# KR15 (docs/tao.md): TAO henter tilstanden til en PCI bare når den ber om den (stateupdate), og med
# standardoppsettet skjer det ikke før eleven går videre. localItemState.triggerUpdate.interval får TAO til å
# hente den hvert tredje sekund, så arbeidet overlever en omlasting. Oppsettet lages fra en mal ved oppstart,
# så malen endres i containeren og TAO startes på nytt.
lagring() {
  docker exec setika-tao-tao-1 sh -c '
    f=/usr/local/libexec/tao-ce/setup/apps/files/tenant-data.libsonnet
    grep -q triggerUpdate "$f" && exit 1
    sed -i "s/^\( *\)localItemState: {\$/&\n\1  triggerUpdate: { interval: 3000 },/" "$f"' &&
    docker restart setika-tao-tao-1 >/dev/null || true
}

case "${1:-}" in
  start) caddyfile && dc -f compose.headere.yml up -d && lagring ;;
  start-uten) dc up -d --force-recreate tao && lagring ;;
  stopp) dc stop ;;
  fjern) dc down -v ;;
  *) echo "bruk: tao.sh start|start-uten|stopp|fjern" >&2; exit 2 ;;
esac
