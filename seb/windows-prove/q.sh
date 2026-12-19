#!/bin/sh
# Skjermen i Windows-VM-en slik den faktisk ser ut (QEMU screendump), til $TMPDIR/kr11-vm/<navn>.png.
d=${TMPDIR:-/tmp}/kr11-vm; mkdir -p "$d"
ssh hermes "docker exec windows-test sh -c 'echo screendump /tmp/s.ppm | nc -U -w2 /dev/shm/monitor.sock >/dev/null; cat /tmp/s.ppm'" > "$d/q.ppm"
sips -s format png "$d/q.ppm" --out "$d/${1:-q}.png" >/dev/null && echo "$d/${1:-q}.png"
