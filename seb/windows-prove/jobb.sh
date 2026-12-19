#!/bin/sh
# KR11-prøven i SEB for Windows (kjoring/spor/eksamen.md): kjør et PowerShell-skript i Windows-VM-en på
# hermes gjennom jobbkøen (docs/windows-test.md), med hjelperne i ui.ps1 lastet først.
# Første gang: scp ui.ps1 hermes:.local/share/windows-test/shared/kr11-ui.ps1,
#   scp ../../ui/e2e-app/windows/skjerm.ps1 hermes:.local/share/windows-test/shared/kr11-skjerm.ps1 og
#   scp prove.seb hermes:.local/share/windows-test/shared/kr11.seb.
#   sh jobb.sh <navn> [bilde ...] < skript.ps1
# SEB stenger skjermopptak og innsatte tastetrykk (SendKeys): se skjermen med q.sh og tast med tast.sh.
d=${TMPDIR:-/tmp}/kr11-vm; mkdir -p "$d"; n=$1; shift
{ echo '. Z:\kr11-ui.ps1'; cat; } > "$d/$n.ps1"
scp -q "$d/$n.ps1" hermes:.local/share/windows-test/shared/jobb/$n.ps1
ssh hermes "cd ~/.local/share/windows-test/shared/jobb; for i in \$(seq 1 100); do [ -f $n.ferdig ] && break; sleep 3; done; cat $n.ferdig $n.log"
for b in "$@"; do scp -q hermes:.local/share/windows-test/shared/$b.png "$d/$b.png"; done
