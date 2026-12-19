# Lager en usignert Setika.msix av et releasebygg (docs/utrulling.md, "MSIX"). Krever Windows SDK
# (makeappx.exe). Signering (signtool) og Identity fra Partner Center er eierens steg.
#   powershell -File lag-msix.ps1 -Exe ..\..\..\target\release\setika-app.exe -Versjon 0.1.0
# ASCII med vilje.
param([Parameter(Mandatory = $true)][string]$Exe, [Parameter(Mandatory = $true)][string]$Versjon)
$ErrorActionPreference = 'Stop'
$root = Resolve-Path (Join-Path $PSScriptRoot '..\..\..')
$dir = Join-Path $env:TEMP 'setika-msix'
Remove-Item $dir -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force (Join-Path $dir 'Assets') | Out-Null
Copy-Item $Exe (Join-Path $dir 'setika-app.exe')
$icons = Join-Path $root 'src-tauri\icons'
Copy-Item (Join-Path $icons 'StoreLogo.png') (Join-Path $dir 'Assets\StoreLogo.png')
Copy-Item (Join-Path $icons 'Square150x150Logo.png') (Join-Path $dir 'Assets\Square150x150Logo.png')
Copy-Item (Join-Path $icons 'Square44x44Logo.png') (Join-Path $dir 'Assets\Square44x44Logo.png')
$manifest = Get-Content (Join-Path $PSScriptRoot 'AppxManifest.xml') -Raw
$manifest = $manifest -replace 'Version="0\.0\.0\.0"', "Version=`"$Versjon.0`""
Set-Content (Join-Path $dir 'AppxManifest.xml') $manifest -Encoding UTF8
$makeappx = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\makeappx.exe" | Sort-Object FullName | Select-Object -Last 1
& $makeappx.FullName pack /o /d $dir /p (Join-Path $PSScriptRoot 'Setika.msix')
exit $LASTEXITCODE
