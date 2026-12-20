# Intune-deteksjon (kjoeres som brukeren, "Run script as 32-bit" av). Skriver noe og gir 0 naar
# Setika er installert for brukeren i minst versjonen under, med .setika-tilknytningen; ellers ingenting.
# ASCII med vilje: PowerShell 5.1 leser skript uten BOM som ANSI.
$minimum = [version]'0.1.0'
$key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Setika'
$exe = Join-Path $env:LOCALAPPDATA 'Setika\setika-app.exe'
$assoc = Test-Path 'HKCU:\Software\Classes\.setika'
$installed = (Get-ItemProperty -Path $key -Name DisplayVersion -ErrorAction SilentlyContinue).DisplayVersion
if ($installed -and (Test-Path $exe) -and $assoc -and ([version]$installed -ge $minimum)) {
  Write-Output "Setika $installed"
  exit 0
}
exit 1
