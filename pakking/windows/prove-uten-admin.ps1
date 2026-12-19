# KR16: installer Setika stille som en vanlig bruker uten administratorrettigheter, sjekk og
# avinstaller. Kjoeres i Windows-VM-en paa hermes (docs/utrulling.md, "Proeven i VM-en"):
#   powershell -ExecutionPolicy Bypass -File prove-uten-admin.ps1 -Pakke Z:\Setika_0.1.0_x64-setup.exe
# Lager (eller bruker) den lokale standardbrukeren `setikaprove`, som ikke er med i Administratorer.
# Aa lage brukeren krever en administrator med fulle rettigheter; selve installasjonen kjoeres som
# `setikaprove` gjennom sekundaer paalogging (Start-Process -Credential). Passordet lages per kjoering
# og lagres ikke. ASCII med vilje: PowerShell 5.1 leser skript uten BOM som ANSI.
param([Parameter(Mandatory = $true)][string]$Pakke)
$ErrorActionPreference = 'Stop'
$user = 'setikaprove'
$out = Join-Path $env:TEMP 'setika-prove'
New-Item -ItemType Directory -Force $out | Out-Null
icacls $out /grant "Everyone:(OI)(CI)F" | Out-Null
Copy-Item $Pakke $out -Force
# Intune-kommandoene er det som proeves; de ligger ved siden av pakken, som i Intune-pakken.
Copy-Item (Join-Path $PSScriptRoot 'intune\*') $out -Force

$chars = [char[]]'abcdefghijkmnpqrstuvwxyzABCDEFGHJKLMNPQRSTUVWXYZ23456789'
$plain = -join (1..20 | ForEach-Object { $chars | Get-Random }) + '!9a'
$secure = ConvertTo-SecureString $plain -AsPlainText -Force
if (Get-LocalUser -Name $user -ErrorAction SilentlyContinue) {
  Set-LocalUser -Name $user -Password $secure
} else {
  New-LocalUser -Name $user -Password $secure -PasswordNeverExpires -AccountNeverExpires | Out-Null
  Add-LocalGroupMember -SID 'S-1-5-32-545' -Member $user
}
$admins = Get-LocalGroupMember -SID 'S-1-5-32-544' | Where-Object { $_.Name -like "*\$user" }
if ($admins) { throw "$user er administrator; proeven gjelder bare en vanlig bruker" }
$cred = New-Object System.Management.Automation.PSCredential("$env:COMPUTERNAME\$user", $secure)

function Som-Bruker([string]$command, [string]$name) {
  # Kommandoen gaar som en egen skriptfil: Start-Process slaar argumentene sammen til en linje, og
  # -Command ville da miste anfoerselstegnene inne i kommandoen.
  $script = Join-Path $out "$name.ps1"
  Set-Content -Path $script -Value $command -Encoding ASCII
  $p = Start-Process powershell -Credential $cred -LoadUserProfile -WorkingDirectory $out -Wait -PassThru `
    -ArgumentList '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "`"$script`"" `
    -RedirectStandardOutput (Join-Path $out "$name.txt") -RedirectStandardError (Join-Path $out "$name.err")
  # Out-Host: alt annet en funksjon skriver ut, blir en del av returverdien.
  "== $name (kode $($p.ExitCode))" | Out-Host
  Get-Content (Join-Path $out "$name.txt"), (Join-Path $out "$name.err") -ErrorAction SilentlyContinue | Out-Host
  return $p.ExitCode
}

# Bevis: brukeren og gruppene den kjoerer med (ingen BUILTIN\Administrators).
$null = Som-Bruker 'whoami; whoami /groups /fo csv | ConvertFrom-Csv | ForEach-Object { $_."Group Name" + " | " + $_.Attributes }' 'grupper'
$install = Som-Bruker "cmd /c `"$out\install.cmd`"; exit `$LASTEXITCODE" 'installer'
$check = Som-Bruker @'
$ErrorActionPreference = 'Stop'
$exe = Join-Path $env:LOCALAPPDATA 'Setika\setika-app.exe'
$key = Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Setika'
$assoc = (Get-ItemProperty 'HKCU:\Software\Classes\.setika' -ErrorAction SilentlyContinue).'(default)'
"exe: $exe finnes=$(Test-Path $exe)"
"versjon: $($key.DisplayVersion)  avinstaller: $($key.UninstallString)"
"tilknytning .setika: $assoc"
"maskinomfattende Uninstall-nokkel: $(Test-Path 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Setika')"
"Program Files: $(Test-Path (Join-Path $env:ProgramFiles 'Setika'))"
$app = Start-Process $exe -PassThru
Start-Sleep -Seconds 15
$running = -not $app.HasExited
"appen kjoerer etter 15 s: $running"
if ($running) { Stop-Process -Id $app.Id } else { "appen avsluttet med kode $($app.ExitCode)" }
Start-Sleep -Seconds 2
# Alle vilkaar maa holde: programfila, noekkelen, tilknytningen og at appen ikke krasjet.
$ok = (Test-Path $exe) -and $key.DisplayVersion -and ($assoc -ne $null -and $assoc -ne '') -and $running
if ($ok) { exit 0 } else { exit 1 }
'@ 'sjekk'
$detect = Som-Bruker "& '$out\detect.ps1'; exit `$LASTEXITCODE" 'deteksjon-etter-installasjon'
$uninstall = Som-Bruker "cmd /c `"$out\uninstall.cmd`"; `$c = `$LASTEXITCODE; Start-Sleep 5; exit `$c" 'avinstaller'
$gone = Som-Bruker "& '$out\detect.ps1'; if (`$LASTEXITCODE -eq 0) { exit 1 } else { 'borte etter avinstallering'; exit 0 }" 'deteksjon-etter-avinstallering'

$ok = ($install -eq 0) -and ($check -eq 0) -and ($detect -eq 0) -and ($uninstall -eq 0) -and ($gone -eq 0)
Write-Output "RESULTAT: $(if ($ok) { 'OK' } else { 'FEIL' })"
if ($ok) { exit 0 } else { exit 1 }
