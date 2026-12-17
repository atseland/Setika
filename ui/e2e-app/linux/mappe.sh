#!/bin/sh
# Sørger for at testmappen ($1, relativ til hjemmemappen) er en ekte mappe under hjemmemappen, uten
# symbolske lenker på veien, før kjor.sh speiler med `rsync --delete`, som ellers kunne slettet
# utenfor den. Kjøres på hermes: `ssh hermes sh -s -- <mappe> < mappe.sh`. Kode 3: ikke trygt, og
# ingenting er gjort utover å lage manglende mapper i stien.
set -eu
rel=${1:-}
case $rel in "" | /* | *..*) echo "ugyldig testmappe: $rel" >&2; exit 3 ;; esac
home=$(cd "$HOME" && pwd -P)
p=$home
set -f
IFS=/
for c in $rel; do
  [ -n "$c" ] || continue
  p=$p/$c
  if [ -L "$p" ]; then echo "symbolsk lenke i stien til testmappen: $p" >&2; exit 3; fi
  [ -e "$p" ] || mkdir "$p"
  if [ ! -d "$p" ]; then echo "ikke en mappe: $p" >&2; exit 3; fi
done
if [ "$(cd "$p" && pwd -P)" != "$p" ]; then echo "testmappen ligger ikke under $home: $p" >&2; exit 3; fi
