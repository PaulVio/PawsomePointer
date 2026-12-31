# Uses the wheel, the buttons and a drag of the real pointer over a window of its own, and photographs the cat.
# Close your own cat first. Only starts when nobody has touched the computer for five seconds; the pointer goes back after.
# tools/mouse.ps1 [-Exe target\release\pawsomepointer.exe] [-Out out\mouse.png]
param([string]$Exe = '', [string]$Out = 'out/mouse.png')
$ErrorActionPreference = 'Stop'
if (-not $Exe) { $Exe = Join-Path $PSScriptRoot '..\target\release\pawsomepointer.exe' }
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type @'
using System;using System.Runtime.InteropServices;
public static class M {
  public struct R { public int l, t, r, b; } public struct I { public int size; public uint time; }
  [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern IntPtr FindWindowW(string c,string t);
  [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr h,uint m,IntPtr w,IntPtr l);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("user32.dll")] public static extern void mouse_event(uint f,int x,int y,int d,IntPtr e);
  [DllImport("user32.dll")] public static extern bool GetLastInputInfo(ref I i);
  [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr c);
  public static double Idle() { I i = new I(); i.size = 8; GetLastInputInfo(ref i); return unchecked((uint)Environment.TickCount - i.time) / 1000.0; }
}
'@
[void][M]::SetProcessDpiAwarenessContext([IntPtr](-4))
if ([M]::FindWindowW('PawsomePointer', 'PawsomePointer') -ne [IntPtr]::Zero) { throw 'a cat is already running' }
if ([M]::Idle() -lt 5) { 'SKIPPED: somebody is using the computer'; exit }
$from = [System.Windows.Forms.Cursor]::Position; $area = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
$form = New-Object System.Windows.Forms.Form
$form.FormBorderStyle = 'None'; $form.StartPosition = 'Manual'; $form.ShowInTaskbar = $false; $form.TopMost = $true; $form.BackColor = 'White'
$form.SetBounds($area.Width / 2 - 500, $area.Height / 2 - 300, 1000, 600); $form.Show(); $pics = @()
function Rest($ms) { $w = [Diagnostics.Stopwatch]::StartNew(); while ($w.ElapsedMilliseconds -lt $ms) { [System.Windows.Forms.Application]::DoEvents(); Start-Sleep -Milliseconds 5 } }
function Look { $r = New-Object M+R; [void][M]::GetWindowRect($h, [ref]$r); $b = New-Object System.Drawing.Bitmap 175, 175; $g = [System.Drawing.Graphics]::FromImage($b); $g.CopyFromScreen($r.l, $r.t, 0, 0, $b.Size)
    $c = [System.Windows.Forms.Cursor]::Position; $g.FillEllipse([System.Drawing.Brushes]::Red, $c.X - $r.l - 3, $c.Y - $r.t - 3, 6, 6); $g.Dispose(); $script:pics += $b }
try {
    [System.Windows.Forms.Cursor]::Position = New-Object System.Drawing.Point ($area.Width / 2 - 200), ($area.Height / 2)
    $p = Start-Process $Exe -PassThru; [void]$p.Handle; Rest 1800; $h = [M]::FindWindowW('PawsomePointer', 'PawsomePointer'); Look
    [M]::mouse_event(0x20, 0, 0, 0, [IntPtr]::Zero); [M]::mouse_event(0x40, 0, 0, 0, [IntPtr]::Zero); Rest 150; Look; Rest 700      # middle
    [M]::mouse_event(0x800, 0, 0, -120, [IntPtr]::Zero); Rest 260; Look; Rest 700                                                   # wheel
    [M]::mouse_event(2, 0, 0, 0, [IntPtr]::Zero); foreach ($i in 1..40) { [M]::mouse_event(1, 8, 0, 0, [IntPtr]::Zero); Rest 12; if ($i -in 20, 34) { Look } }; Rest 600; Look   # drag
    [M]::mouse_event(4, 0, 0, 0, [IntPtr]::Zero); Rest 900; Look
    foreach ($i in 1..60) { [M]::mouse_event(1, $(if ([Math]::Floor($i / 5) % 2) { 16 } else { -16 }), 0, 0, [IntPtr]::Zero); Rest 25 }; Look; Rest 300; Look                    # stroke
    [void][M]::PostMessageW($h, 0x10, [IntPtr]::Zero, [IntPtr]::Zero); "quits: $($p.WaitForExit(4000))"
} finally { [M]::mouse_event(4, 0, 0, 0, [IntPtr]::Zero); [System.Windows.Forms.Cursor]::Position = $from; $form.Close(); if ($p -and -not $p.HasExited) { $p.Kill() } }
$all = New-Object System.Drawing.Bitmap (180 * $pics.Count), 175; $g = [System.Drawing.Graphics]::FromImage($all)
for ($i = 0; $i -lt $pics.Count; $i++) { $g.DrawImage($pics[$i], $i * 180, 0) }; $g.Dispose(); $all.Save((Join-Path (Get-Location) $Out)); "$($pics.Count) pictures"
