# Drags the window with the settings to a screen that enlarges differently and back, and takes the pet along. It moves the mouse for about ten seconds.
# Needs two screens with different scales. Close your own PawsomePointer first.
# tools/screens.ps1 [-Exe target\work\release\pawsomepointer.exe] [-Out out\window\screens]
param([string]$Exe = 'target\work\release\pawsomepointer.exe', [string]$Out = 'out/window/screens')
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System;using System.Collections.Generic;using System.Runtime.InteropServices;
public static class S { public struct R { public int l, t, r, b; } public struct P { public int x, y; }
  public class Screen { public R at; public uint dpi; }
  delegate bool Each(IntPtr m, IntPtr dc, ref R r, IntPtr d);
  [DllImport("user32.dll")] static extern bool EnumDisplayMonitors(IntPtr dc, IntPtr clip, Each f, IntPtr d);
  [DllImport("shcore.dll")] static extern int GetDpiForMonitor(IntPtr m, int t, out uint x, out uint y);
  [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern IntPtr FindWindowW(string c,string t);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint f);
  [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr h,uint m,IntPtr w,IntPtr l);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern bool GetCursorPos(out P p);
  [DllImport("user32.dll")] public static extern void mouse_event(uint f, int x, int y, int d, IntPtr e);
  [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr c);
  public static List<Screen> All() { var all = new List<Screen>(); EnumDisplayMonitors(IntPtr.Zero, IntPtr.Zero, (IntPtr m, IntPtr dc, ref R r, IntPtr d) => { uint x, y; GetDpiForMonitor(m, 0, out x, out y); all.Add(new Screen { at = r, dpi = x }); return true; }, IntPtr.Zero); return all; } }
'@
[void][S]::SetProcessDpiAwarenessContext([IntPtr](-4))
$all = [S]::All(); $all | ForEach-Object { 'screen {0},{1} to {2},{3} at {4} %' -f $_.at.l, $_.at.t, $_.at.r, $_.at.b, ($_.dpi / .96) }
$a = $all | Where-Object { $_.at.l -eq 0 -and $_.at.t -eq 0 } | Select-Object -First 1; $b = $all | Where-Object { $_.dpi -ne $a.dpi } | Select-Object -First 1
if (-not $b) { 'SKIPPED: all screens enlarge the same'; exit 0 }
function Pet { [S]::FindWindowW('PawsomePointer', 'PawsomePointer') }
function Panel { [S]::FindWindowW('PawsomePointerSettings', 'PawsomePointer') }
if ((Pet) -ne [IntPtr]::Zero -or (Panel) -ne [IntPtr]::Zero) { throw 'PawsomePointer is already running' }
$bad = 0
function Check($what, $ok, $more) { if (-not $ok) { $script:bad++ }; '{0}  {1}  {2}' -f $(if ($ok) { 'ok  ' } else { 'FAIL' }), $what, $more }
function Rect($h) { $r = New-Object S+R; [void][S]::GetWindowRect($h, [ref]$r); $r }
function Wide($h) { $r = Rect $h; $r.r - $r.l }
function Near($x, $y) { [Math]::Abs($x - $y) -le 3 }
function Glide($x, $y, $steps = 40) { $p = New-Object S+P; [void][S]::GetCursorPos([ref]$p); foreach ($i in 1..$steps) { [void][S]::SetCursorPos([int]($p.x + ($x - $p.x) * $i / $steps), [int]($p.y + ($y - $p.y) * $i / $steps)); [S]::mouse_event(1, 0, 0, 0, [IntPtr]::Zero); Start-Sleep -Milliseconds 16 } }
function Snap($name) { $r = Rect $h; $m = New-Object System.Drawing.Bitmap ($r.r - $r.l), ($r.b - $r.t); $g = [System.Drawing.Graphics]::FromImage($m); $dc = $g.GetHdc(); [void][S]::PrintWindow($h, $dc, 2); $g.ReleaseHdc($dc); $g.Dispose(); $m.Save([IO.Path]::GetFullPath("$Out/$name.png")); $m.Dispose() }
$before = New-Object S+P; [void][S]::GetCursorPos([ref]$before); $down = $false
$Dir = Join-Path ([IO.Path]::GetFullPath($env:TEMP)) "paw-screens-$PID"; $mid = { param($s) [int](($s.at.l + $s.at.r) / 2), [int](($s.at.t + $s.at.b) / 2) }
try {
    [void](New-Item -ItemType Directory $Dir); [void](New-Item -ItemType Directory $Out -Force); Copy-Item $Exe "$Dir\pawsomepointer.exe"
    [void][S]::SetCursorPos((& $mid $a)[0], (& $mid $a)[1]); Start-Process "$Dir\pawsomepointer.exe"; Start-Sleep -Milliseconds 1500; $h = Panel; $za = $a.dpi / 96; $zb = $b.dpi / 96
    Check 'the window is as large as its screen wants it' (Near (Wide $h) (1000 * $za)) (Wide $h); $pa = Wide (Pet); Snap 'a'
    $r = Rect $h; [void][S]::SetCursorPos([int]($r.l + 500 * $za), [int]($r.t + 26 * $za)); Start-Sleep -Milliseconds 100; [S]::mouse_event(2, 0, 0, 0, [IntPtr]::Zero); $down = $true; Start-Sleep -Milliseconds 100
    $y = [int]($b.at.t + 150); Glide (& $mid $b)[0] $y; Start-Sleep -Milliseconds 400
    Check 'takes the size of the other one while it is still held' (Near (Wide $h) (1000 * $zb)) (Wide $h)
    $r = Rect $h; $p = New-Object S+P; [void][S]::GetCursorPos([ref]$p); Check 'and stays in the hand' ($p.y -ge $r.t -and $p.y -le $r.t + 52 * $zb -and $p.x -gt $r.l -and $p.x -lt $r.r) "hand $($p.x),$($p.y) window $($r.l),$($r.t) to $($r.r)"
    [S]::mouse_event(4, 0, 0, 0, [IntPtr]::Zero); $down = $false; Start-Sleep -Milliseconds 400; $q = Rect $h
    Check 'let go, it stays where it is' ((Near $q.l $r.l) -and (Near $q.t $r.t) -and (Near (Wide $h) (1000 * $zb))) "$($q.l),$($q.t)"; Snap 'b'
    Glide ((& $mid $b)[0] + 100) ((& $mid $b)[1]) 20; Start-Sleep -Milliseconds 1500; $pb = Wide (Pet)
    Check 'the pet takes the size of that screen too' ([Math]::Abs($pb / $pa - $zb / $za) -lt 0.03) "$pa -> $pb"
    # To and fro over the edge between the screens it must not flicker from one size to the other.
    $r = Rect $h; [void][S]::SetCursorPos([int]($r.l + 500 * $zb), [int]($r.t + 26 * $zb)); Start-Sleep -Milliseconds 100; [S]::mouse_event(2, 0, 0, 0, [IntPtr]::Zero); $down = $true; Start-Sleep -Milliseconds 100
    $edge = if ($b.at.r -eq $a.at.l) { $a.at.l } elseif ($b.at.l -eq $a.at.r) { $a.at.r } else { [int](($a.at.l + $a.at.r) / 2) }
    Glide ($edge - 250) 300 15; $sizes = @(Wide $h); foreach ($x in -200..200 | Where-Object { $_ % 8 -eq 0 }) { [void][S]::SetCursorPos($edge + $x, 300); [S]::mouse_event(1, 0, 0, 0, [IntPtr]::Zero); Start-Sleep -Milliseconds 25; $w = Wide $h; if ($w -ne $sizes[-1]) { $sizes += $w } }
    Check 'slowly over the edge, it changes once' ($sizes.Count -le 2) ($sizes -join ' ')
    Glide (& $mid $a)[0] ((& $mid $a)[1] - 250) 20; Start-Sleep -Milliseconds 300; [S]::mouse_event(4, 0, 0, 0, [IntPtr]::Zero); $down = $false; Start-Sleep -Milliseconds 300
    Check 'and back to what it was' (Near (Wide $h) (1000 * $za)) (Wide $h); Glide (& $mid $a)[0] (& $mid $a)[1] 10; Start-Sleep -Milliseconds 1200; Check 'the pet as well' (Near (Wide (Pet)) $pa) (Wide (Pet)); Snap 'back'
    [void][S]::PostMessageW((Pet), 0x10, [IntPtr]::Zero, [IntPtr]::Zero); Start-Sleep -Milliseconds 900; Check 'quits' ((Pet) -eq [IntPtr]::Zero -and (Panel) -eq [IntPtr]::Zero)
} finally {
    if ($down) { [S]::mouse_event(4, 0, 0, 0, [IntPtr]::Zero) }; [void][S]::SetCursorPos($before.x, $before.y)
    Get-Process pawsomepointer -ErrorAction SilentlyContinue | Where-Object { $_.Path -like "$Dir\*" } | Stop-Process -Force; Start-Sleep -Milliseconds 300; Remove-Item $Dir -Recurse -ErrorAction SilentlyContinue
}
if ($bad) { "$bad wrong" } else { 'all as it should be' }; exit $bad
