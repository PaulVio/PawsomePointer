# Times how long the arrow on the screen takes to change after an entry of the menu is picked, in a copy of the program that
# Windows has never seen. A small window lies under the mouse meanwhile. Close your own cat first. The mouse is not moved; leave it alone.
# powershell -File tools/pointer.ps1 [-Exe target\release\pawsomepointer.exe] [-Copies 3] [-Wait 2500]
param([string]$Exe = (Join-Path $PSScriptRoot '..\target\release\pawsomepointer.exe'), [int]$Copies = 3, [int]$Wait = 2500, [int]$Most = 100)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type -ReferencedAssemblies System.Windows.Forms @'
using System;using System.Windows.Forms;using System.Diagnostics;using System.Runtime.InteropServices;using System.Threading;
public static class Quick {
  [StructLayout(LayoutKind.Sequential)] struct Info { public int icon; public int x, y; public IntPtr mask, color; }
  [StructLayout(LayoutKind.Sequential)] struct Shown { public int size, flags; public IntPtr cursor; public int x, y; }
  [DllImport("user32.dll")] static extern bool GetCursorInfo(ref Shown s);
  [DllImport("user32.dll")] static extern IntPtr LoadCursorW(IntPtr m, IntPtr n);
  [DllImport("user32.dll")] static extern bool GetIconInfo(IntPtr i, out Info o);
  [DllImport("gdi32.dll")] static extern bool DeleteObject(IntPtr o);
  [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern IntPtr FindWindowW(string c,string t);
  [DllImport("user32.dll")] public static extern int GetWindowThreadProcessId(IntPtr h,out int p);
  [DllImport("user32.dll")] static extern bool PostThreadMessageW(int t,uint m,IntPtr w,IntPtr l);
  [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr h,uint m,IntPtr w,IntPtr l);
  [DllImport("user32.dll")] static extern IntPtr SendMessageTimeoutW(IntPtr h,uint m,IntPtr w,IntPtr l,uint f,uint t,out IntPtr r);
  // What the eye sees: Windows may show that a program is starting instead of the arrow.
  public static string Kind() {
    var s = new Shown(); s.size = Marshal.SizeOf(typeof(Shown)); if (!GetCursorInfo(ref s) || s.cursor == IntPtr.Zero) return "?";
    if (s.cursor == LoadCursorW(IntPtr.Zero, (IntPtr)32650)) return "busy";
    return Looks(s.cursor);
  }
  static string Looks(IntPtr c) { Info i; if (!GetIconInfo(c, out i)) return "?"; DeleteObject(i.mask); DeleteObject(i.color); return i.x >= 16 && i.y >= 16 ? "dot" : i.x >= 8 && i.y >= 8 ? "paw" : "arrow"; }
  public static string Seen;
  // Milliseconds until the arrow looks like that, and the longest time the cat did not answer.
  public static double[] Pick(IntPtr h, int thread, int entry, string kind) {
    var w = Stopwatch.StartNew(); string seen = ""; Seen = ""; double still = 0, last = 0; IntPtr r;
    PostThreadMessageW(thread, 0x8003, (IntPtr)entry, IntPtr.Zero);
    while (w.ElapsedMilliseconds < 20000) {
      Application.DoEvents(); string k = Kind(); if (k != seen) { Seen += " " + k + "@" + w.ElapsedMilliseconds; seen = k; }
      if (k == kind) { SendMessageTimeoutW(h, 0, IntPtr.Zero, IntPtr.Zero, 0, 20000, out r); still = Math.Max(still, w.Elapsed.TotalMilliseconds - last); return new double[] { last, still }; }
      SendMessageTimeoutW(h, 0, IntPtr.Zero, IntPtr.Zero, 0, 20000, out r);
      still = Math.Max(still, w.Elapsed.TotalMilliseconds - last); last = w.Elapsed.TotalMilliseconds; Thread.Sleep(2);
    }
    return new double[] { -1, still };
  }
}
'@
if ([Quick]::FindWindowW('PawsomePointer', 'PawsomePointer') -ne [IntPtr]::Zero) { throw 'a cat is already running' }
$bad = 0
$form = New-Object System.Windows.Forms.Form
$form.FormBorderStyle = 'None'; $form.StartPosition = 'Manual'; $form.ShowInTaskbar = $false; $form.TopMost = $true
$at = [System.Windows.Forms.Cursor]::Position; $form.SetBounds($at.X - 150, $at.Y - 150, 300, 300); $form.Show()
function Rest($ms) { $s = [Diagnostics.Stopwatch]::StartNew(); while ($s.ElapsedMilliseconds -lt $ms) { [System.Windows.Forms.Application]::DoEvents(); Start-Sleep -Milliseconds 15 } }
foreach ($n in 1..$Copies) {
    $dir = Join-Path ([IO.Path]::GetTempPath()) "paw-new-$PID-$n"; [void](New-Item -ItemType Directory $dir); $new = Join-Path $dir 'pawsomepointer.exe'
    # A few bytes more at the end, and it is another file to whoever checks files.
    [IO.File]::WriteAllBytes($new, [byte[]]([IO.File]::ReadAllBytes((Resolve-Path $Exe).Path) + [Guid]::NewGuid().ToByteArray()))
    try {
        $w = [Diagnostics.Stopwatch]::StartNew(); $p = Start-Process $new -PassThru; [void]$p.Handle
        while (($h = [Quick]::FindWindowW('PawsomePointer', 'PawsomePointer')) -eq [IntPtr]::Zero -and $w.ElapsedMilliseconds -lt 20000) { Start-Sleep -Milliseconds 5 }
        $up = $w.ElapsedMilliseconds; Rest $Wait
        $id = 0; $t = [Quick]::GetWindowThreadProcessId($h, [ref]$id); if ($id -ne $p.Id) { throw 'not our cat' }
        $line = "new copy ${n}: cat after $up ms"
        foreach ($k in @(501, 'dot'), @(500, 'arrow'), @(502, 'paw'), @(501, 'dot'), @(500, 'arrow')) {
            $r = [Quick]::Pick($h, $t, $k[0], $k[1]); $line += ', {0} {1:N0} (still {2:N0}){3}' -f $k[1], $r[0], $r[1], $(if ($r[0] -gt $Most -or $r[0] -lt 0) { ' saw' + [Quick]::Seen })
            if ($r[0] -lt 0 -or $r[0] -gt $Most -or $r[1] -gt $Most) { $bad++ }
            Rest 300
        }
        $line
        [void][Quick]::PostMessageW($h, 0x10, [IntPtr]::Zero, [IntPtr]::Zero); [void]$p.WaitForExit(4000)
    } finally { if ($p -and -not $p.HasExited) { $p.Kill() }; Start-Sleep -Milliseconds 700; Remove-Item -Recurse -Force $dir -ErrorAction SilentlyContinue }
}
"$bad slower than $Most ms; the arrow is now: $([Quick]::Kind())"
$form.Close()
exit $bad
