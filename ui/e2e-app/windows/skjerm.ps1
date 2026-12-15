# Hele skrivebordet (alle piksler, ogsaa ved skalering over 100 %) som PNG: skjerm.ps1 <fil.png>
# ASCII med vilje (PowerShell 5.1 uten BOM).
param([Parameter(Mandatory)][string]$Out)
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type -TypeDefinition 'using System.Runtime.InteropServices; public static class SkjermApi { [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(System.IntPtr c); }'
# Per-monitor v2 (-4): ellers faar vi et nedskalert bilde, siden skaleringen settes etter paalogging.
[void][SkjermApi]::SetProcessDpiAwarenessContext([System.IntPtr]-4)
$b = [System.Windows.Forms.SystemInformation]::VirtualScreen
$bmp = New-Object System.Drawing.Bitmap $b.Width, $b.Height
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.CopyFromScreen($b.Left, $b.Top, 0, 0, $bmp.Size)
$bmp.Save($Out, [System.Drawing.Imaging.ImageFormat]::Png)
$g.Dispose(); $bmp.Dispose()
"$($b.Width)x$($b.Height)"
