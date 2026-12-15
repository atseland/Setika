# Skjermopploesningen til hovedskjermen.
#   oppl.ps1            skriver gjeldende opploesning (BxH)
#   oppl.ps1 -Liste     skriver alle opploesninger Windows tilbyr
#   oppl.ps1 1920x1080  setter opploesningen og skriver den nye
# Windows tillater bare skalering som gir minst ca. 1024x640 effektivt, saa 150 % krever en stoerre
# skjerm enn VM-ens 1280x800. ASCII med vilje (PowerShell 5.1 uten BOM).
param([string]$Set = '', [switch]$Liste)
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class OpplApi {
  [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Ansi)]
  public struct DEVMODE {
    [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string dmDeviceName;
    public short dmSpecVersion, dmDriverVersion, dmSize, dmDriverExtra;
    public int dmFields;
    public int dmPositionX, dmPositionY, dmDisplayOrientation, dmDisplayFixedOutput;
    public short dmColor, dmDuplex, dmYResolution, dmTTOption, dmCollate;
    [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string dmFormName;
    public short dmLogPixels;
    public int dmBitsPerPel, dmPelsWidth, dmPelsHeight, dmDisplayFlags, dmDisplayFrequency;
    public int dmICMMethod, dmICMIntent, dmMediaType, dmDitherType, dmReserved1, dmReserved2, dmPanningWidth, dmPanningHeight;
  }
  [DllImport("user32.dll", CharSet = CharSet.Ansi)] static extern bool EnumDisplaySettings(string dev, int mode, ref DEVMODE dm);
  [DllImport("user32.dll", CharSet = CharSet.Ansi)] static extern int ChangeDisplaySettings(ref DEVMODE dm, int flags);
  static DEVMODE New() { var d = new DEVMODE(); d.dmSize = (short)Marshal.SizeOf(typeof(DEVMODE)); return d; }
  public static string Current() { var d = New(); EnumDisplaySettings(null, -1, ref d); return d.dmPelsWidth + "x" + d.dmPelsHeight; }
  public static string All() {
    var seen = new System.Collections.Generic.SortedSet<string>(); var d = New();
    for (int i = 0; EnumDisplaySettings(null, i, ref d); i++) seen.Add(d.dmPelsWidth + "x" + d.dmPelsHeight);
    return string.Join(" ", seen);
  }
  public static int Put(int w, int h) {
    var d = New(); EnumDisplaySettings(null, -1, ref d);
    d.dmPelsWidth = w; d.dmPelsHeight = h; d.dmFields = 0x80000 | 0x100000; // DM_PELSWIDTH | DM_PELSHEIGHT
    return ChangeDisplaySettings(ref d, 1); // CDS_UPDATEREGISTRY: ogsaa etter avlogging
  }
}
'@
if ($Liste) { [OpplApi]::All(); exit 0 }
if ($Set) {
  $w, $h = $Set -split 'x'
  $r = [OpplApi]::Put([int]$w, [int]$h)
  if ($r -ne 0) { "ChangeDisplaySettings feilet: $r"; exit 1 }
  Start-Sleep -Seconds 3
}
[OpplApi]::Current()
