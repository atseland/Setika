# Hjelpere for KR11-proven: klikk, tast og skjermbilde i skrivebordsokta.
Add-Type -AssemblyName System.Windows.Forms
Add-Type @"
using System; using System.Runtime.InteropServices;
public static class M { [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
[DllImport("user32.dll")] public static extern void mouse_event(int f, int x, int y, int d, int e); }
"@
function Klikk($x, $y) { [M]::SetCursorPos($x, $y) | Out-Null; Start-Sleep -Milliseconds 150; [M]::mouse_event(2,0,0,0,0); [M]::mouse_event(4,0,0,0,0); Start-Sleep -Milliseconds 400 }
function Tast($t) { [System.Windows.Forms.SendKeys]::SendWait($t); Start-Sleep -Milliseconds 300 }
function Bilde($n) { powershell -NoProfile -ExecutionPolicy Bypass -File Z:\kr11-skjerm.ps1 "Z:\$n.png" | Out-Null }
function Lager { $c = "$env:LOCALAPPDATA\SafeExamBrowser\Cache"; if (Test-Path $c) { Get-ChildItem $c -Recurse -File | Where-Object { $_.FullName -match "IndexedDB|Local Storage|File System|CacheStorage|Service Worker" } | ForEach-Object { "{0,9} {1:HH:mm:ss} {2}" -f $_.Length, $_.LastWriteTime, $_.FullName.Substring($c.Length) } } else { "ingen Cache-mappe" } }
function Nokler {
  # Fanenes id-er (uuid) i Setikas IndexedDB og localStorage-merkene, lest rett fra leveldb-filene.
  $c = "$env:LOCALAPPDATA\SafeExamBrowser\Cache\Default"
  foreach ($d in "IndexedDB\https_cas.lektorseland.no_0.indexeddb.leveldb", "Local Storage\leveldb") {
    $ids = @{}
    Get-ChildItem (Join-Path $c $d) -File -ErrorAction SilentlyContinue | ForEach-Object {
      $fs = [IO.File]::Open($_.FullName, 'Open', 'Read', 'ReadWrite,Delete'); $b = New-Object byte[] $fs.Length; $fs.Read($b, 0, $b.Length) | Out-Null; $fs.Close()
      $t = [Text.Encoding]::GetEncoding(28591).GetString($b) + [Text.Encoding]::Unicode.GetString($b)
      [regex]::Matches($t, '(setika\.closed\.)?[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}') | ForEach-Object { $ids[$_.Value] = 1 }
      if ($t.Contains('kr11')) { $ids["(teksten kr11 i $($_.Name))"] = 1 }
    }
    "$d : $($ids.Keys -join ', ')"
  }
}
