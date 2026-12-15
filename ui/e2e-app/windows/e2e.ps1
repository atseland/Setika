# En e2e-kjoering i VM-en, sendt av kjor.sh. JOB og FILES byttes ut av kjor.sh (bare [A-Za-z0-9._/-]).
# Testene, appen og ui-filene ligger i Shared\kjoringer\JOB, saa to innsendinger ikke deler filer.
# SKALA (prosent, 0 = uendret) setter Windows-skjermskaleringen foer testene og setter den tilbake etterpaa;
# OPPL (BxH, 0 = uendret) setter skjermopploesningen foer skaleringen og setter den tilbake; Windows tillater
# 150 % bare paa en storre skjerm enn VM-ens 1280x800. BILDER (0/1) tar i tillegg skjermbilder av hovedflatene (ui-review.mjs) med hele skrivebordet ved siden av.
# Node og avhengighetene fra ui/pnpm-lock.yaml legges i C:\e2e foerste gang (uten installasjonsskript,
# saa Pyodide hentes ikke); appen og testene kopieres til lokal disk foer kjoeringen.
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$share = Resolve-Path "$PSScriptRoot\..\.."
$data = "$share\kjoringer\JOB"
$exe = 'C:\e2e\skolecas-app-e2e.exe'
$node = 'v26.15.0'

# Bare appen denne koeen starter (full sti), aldri andre prosesser med samme navn.
function Get-OurApp { Get-Process skolecas-app-e2e -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $exe } }

New-Item -ItemType Directory -Force C:\e2e\ui | Out-Null
if (-not (Test-Path C:\e2e\node\node.exe)) {
  Invoke-WebRequest -UseBasicParsing "https://nodejs.org/dist/$node/node-$node-win-x64.zip" -OutFile C:\e2e\node.zip
  Expand-Archive C:\e2e\node.zip C:\e2e -Force
  Rename-Item "C:\e2e\node-$node-win-x64" node
  Remove-Item C:\e2e\node.zip
}
$env:Path = "C:\e2e\node;$env:Path"

$lock = (Get-FileHash "$data\ui\pnpm-lock.yaml").Hash
if (-not (Test-Path C:\e2e\ui\node_modules) -or ((Get-Content C:\e2e\lock.hash -ErrorAction SilentlyContinue) -ne $lock)) {
  Copy-Item "$data\ui\*" C:\e2e\ui -Force
  Set-Location C:\e2e\ui
  cmd /c "npx -y pnpm@12.25.1 install --frozen-lockfile --ignore-scripts 2>&1"
  if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
  Set-Content C:\e2e\lock.hash $lock
}

Get-OurApp | Stop-Process -Force
if (Test-Path C:\e2e\ui\e2e-app) { Remove-Item -Recurse -Force C:\e2e\ui\e2e-app }
Copy-Item -Recurse "$data\e2e-app" C:\e2e\ui\e2e-app
Copy-Item -Force "$data\skolecas-app-e2e.exe" $exe
Copy-Item -Force "$data\NOTICE" C:\e2e\NOTICE
$want = (Get-Content "$data\sha256").Trim()
$have = (Get-FileHash $exe).Hash.ToLower()
if ($have -ne $want) { "appen har feil sha256: $have, ventet $want"; exit 4 }
"app sha256 $have"

$env:E2E_APP_BIN = $exe
Set-Location C:\e2e\ui
$skala = SKALA
$bilder = BILDER
$oppl = 'OPPL'
$before = $null
$resBefore = $null
$ErrorActionPreference = 'Continue'
try {
  if ($oppl -ne '0') {
    $resBefore = & "$data\e2e-app\windows\oppl.ps1"
    "opploesning foer: $resBefore"
    "opploesning satt: $(& "$data\e2e-app\windows\oppl.ps1" $oppl)"
  }
  if ($skala -gt 0) {
    $before = & "$data\e2e-app\windows\skala.ps1"
    "skalering foer: $before %"
    $now = & "$data\e2e-app\windows\skala.ps1" $skala
    "skalering satt: $now %"
    if ($now -ne $skala) { "skaleringen ble ikke $skala %"; exit 6 }
  }
  cmd /c "node --test --test-concurrency=1 FILES 2>&1"
  $code = $LASTEXITCODE
  if ($bilder -eq 1) {
    $env:UI_REVIEW_DESKTOP = '1'
    $env:E2E_APP_FOCUS = '1'
    foreach ($set in @('', 'extra')) {
      $env:UI_REVIEW_SET = $set
      $dir = if ($set) { "C:\e2e\ui\e2e-app\skjermbilder\ui-review-$set" } else { 'C:\e2e\ui\e2e-app\skjermbilder\ui-review' }
      cmd /c "node e2e-app\ui-review.mjs $dir 2>&1"
      if ($LASTEXITCODE -ne 0 -and $code -eq 0) { $code = 5 }
      Get-OurApp | Stop-Process -Force
    }
  }
} finally {
  if ($null -ne $before) { "skalering tilbake: $(& "$data\e2e-app\windows\skala.ps1" $before) %" }
  if ($null -ne $resBefore) { "opploesning tilbake: $(& "$data\e2e-app\windows\oppl.ps1" $resBefore)" }
}

if (Test-Path C:\e2e\ui\e2e-app\skjermbilder) { Copy-Item -Recurse C:\e2e\ui\e2e-app\skjermbilder "$data\skjermbilder" }
$left = Get-OurApp
if ($left) { "appen kjoerer fortsatt etter testene: $($left.Id -join ', ')"; $left | Stop-Process -Force; if ($code -eq 0) { $code = 3 } }
exit $code
