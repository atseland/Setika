# Prøveverktøy for SEB i Windows-VM-en

Bare til prøver i Windows-VM-en på hermes (KR11, [kjoring/spor/eksamen.md](../../kjoring/spor/eksamen.md)).

- `prove.seb` er **bare til prøver og skal aldri deles eller brukes på eksamen**: den tillater virtuelle maskiner, lager
  ingen egen skrivebordsflate og lar SEB avsluttes uten passord. De ekte filene (KR14) ligger i `seb/`.
- `jobb.sh` kjører et PowerShell-skript i VM-en gjennom jobbkøen ([docs/windows-test.md](../../docs/windows-test.md)), med
  hjelperne i `ui.ps1` (klikk, lagringsfilene til SEB).
- SEB stenger skjermopptak fra Windows og tastetrykk fra SendKeys: se skjermen med `q.sh` (QEMU screendump) og tast med
  `tast.sh` (QEMU sendkey, norsk tastatur).
