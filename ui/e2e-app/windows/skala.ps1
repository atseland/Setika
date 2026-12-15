# Windows-skjermskalering for hovedskjermen (Innstillinger > System > Skjerm > Skala), uten avlogging.
#   skala.ps1          skriver gjeldende skalering i prosent (100, 125, 150 ...)
#   skala.ps1 150      setter skaleringen til 150 og skriver den nye verdien
# Bruker DisplayConfigSetDeviceInfo (typene -3 og -4); verdiene er relative til skaleringen Windows
# anbefaler. Gjelder programmer som startes etterpaa. ASCII med vilje (PowerShell 5.1 uten BOM).
param([int]$Set = 0)
$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class SkalaApi {
  [StructLayout(LayoutKind.Sequential)] struct Header { public int Type; public int Size; public uint AdLow; public int AdHigh; public uint Id; }
  [StructLayout(LayoutKind.Sequential)] struct GetInfo { public Header H; public int Min; public int Cur; public int Max; }
  [StructLayout(LayoutKind.Sequential)] struct SetInfo { public Header H; public int Rel; }
  [DllImport("user32.dll")] static extern int GetDisplayConfigBufferSizes(uint flags, out uint paths, out uint modes);
  [DllImport("user32.dll")] static extern int QueryDisplayConfig(uint flags, ref uint paths, byte[] pathInfo, ref uint modes, byte[] modeInfo, IntPtr topology);
  [DllImport("user32.dll")] static extern int DisplayConfigGetDeviceInfo(ref GetInfo info);
  [DllImport("user32.dll")] static extern int DisplayConfigSetDeviceInfo(ref SetInfo info);
  public static readonly int[] Steps = { 100, 125, 150, 175, 200, 225, 250, 300, 350, 400, 450, 500 };
  static Header Source() {
    uint pc, mc;
    if (GetDisplayConfigBufferSizes(2, out pc, out mc) != 0) throw new Exception("GetDisplayConfigBufferSizes");
    var paths = new byte[pc * 72]; var modes = new byte[mc * 64];
    if (QueryDisplayConfig(2, ref pc, paths, ref mc, modes, IntPtr.Zero) != 0) throw new Exception("QueryDisplayConfig");
    var h = new Header();
    h.AdLow = BitConverter.ToUInt32(paths, 0); h.AdHigh = BitConverter.ToInt32(paths, 4); h.Id = BitConverter.ToUInt32(paths, 8);
    return h;
  }
  public static int[] Get() {
    var g = new GetInfo(); g.H = Source(); g.H.Type = -3; g.H.Size = Marshal.SizeOf(typeof(GetInfo));
    if (DisplayConfigGetDeviceInfo(ref g) != 0) throw new Exception("DisplayConfigGetDeviceInfo");
    int rec = -g.Min;
    return new int[] { Steps[rec + g.Cur], rec, g.Max };
  }
  public static void Put(int percent) {
    int idx = Array.IndexOf(Steps, percent);
    if (idx < 0) throw new Exception("ugyldig skalering " + percent);
    var info = Get(); var rec = info[1];
    // Windows tillater ikke mer skalering enn skjermopploesningen gir plass til (effektivt minst ca. 1024x640).
    if (idx - rec > info[2]) throw new Exception("Windows tillater ikke " + percent + " % paa denne opploesningen (storste: " + Steps[rec + info[2]] + " %)");
    var s = new SetInfo(); s.H = Source(); s.H.Type = -4; s.H.Size = Marshal.SizeOf(typeof(SetInfo)); s.Rel = idx - rec;
    if (DisplayConfigSetDeviceInfo(ref s) != 0) throw new Exception("DisplayConfigSetDeviceInfo");
  }
}
'@
if ($Set -gt 0) { [SkalaApi]::Put($Set); Start-Sleep -Seconds 3 }
[SkalaApi]::Get()[0]
