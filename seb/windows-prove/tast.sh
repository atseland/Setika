#!/bin/sh
# Tastetrykk i Windows-VM-en på maskinvarenivå (QEMU sendkey; VM-en har norsk tastatur, så «+» er
# minus, «:» er shift-dot og «=» er shift-0). Eksempel: sh tast.sh 1 minus 1 ret
for k in "$@"; do ssh hermes "docker exec windows-test sh -c 'echo sendkey $k | nc -U -w1 /dev/shm/monitor.sock >/dev/null'"; done
