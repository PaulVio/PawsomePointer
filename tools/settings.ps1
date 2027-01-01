# Changes the settings of a cat that really runs, as its window does, and looks at the screen to see whether that did what it says.
# Close your own cat first. It runs a copy in a temporary folder, so your settings are left alone.
# tools/settings.ps1 [-Exe target\release\pawsomepointer.exe] [-Out out\settings.png] [-Sleep 28000: after so many ms it sleeps]
param([string]$Exe = '', [string]$Out = 'out/settings.png', [int]$Sleep = 28000)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'tell.ps1')
if (-not $Exe) { $Exe = Join-Path $PSScriptRoot '..\target\release\pawsomepointer.exe' }
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type @'
using System;using System.Runtime.InteropServices;
public static class U {
  public struct R { public int l, t, r, b; }
  [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern IntPtr FindWindowW(string c,string t);
  [DllImport("user32.dll")] public static extern int GetWindowThreadProcessId(IntPtr h,out int p);
  [DllImport("user32.dll")] public static extern bool PostThreadMessageW(int t,uint m,IntPtr w,IntPtr l);
  [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr h,uint m,IntPtr w,IntPtr l);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr a, int x, int y, int w, int t, uint f);
  [DllImport("user32.dll")] public static extern void SwitchToThisWindow(IntPtr h, bool tab);
  [DllImport("user32.dll")] public static extern void keybd_event(byte k,byte s,uint f,IntPtr e);
  [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr c);
  [DllImport("user32.dll")] static extern void mouse_event(uint f, int x, int y, int d, IntPtr e);
  // Keeps the mouse trembling and picks an entry of the menu in the middle of it.
  public static void PickMoving(int t, int entry) { var w = System.Diagnostics.Stopwatch.StartNew(); var picked = false; for (int i = 0; w.ElapsedMilliseconds < 400; i++) { mouse_event(1, i % 2 * 2 - 1, 0, 0, IntPtr.Zero); System.Threading.Thread.SpinWait(4000); if (!picked && w.ElapsedMilliseconds > 200) { PostThreadMessageW(t, 0x8003, (IntPtr)entry, IntPtr.Zero); picked = true; } } }
}
'@
[void][U]::SetProcessDpiAwarenessContext([IntPtr](-4))
if ([U]::FindWindowW('PawsomePointer', 'PawsomePointer') -ne [IntPtr]::Zero) { throw 'a cat is already running' }
# A copy of its own, so that the user's settings are never in the way.
$Dir = Join-Path ([IO.Path]::GetFullPath($env:TEMP)) "paw-settings-$PID"; [void](New-Item -ItemType Directory $Dir)
Copy-Item (Resolve-Path $Exe).Path $Dir; $Exe = Join-Path $Dir (Split-Path $Exe -Leaf); $cfg = Join-Path $Dir 'config.toml'; Not-First $Dir
$area = [System.Windows.Forms.Screen]::FromPoint([System.Windows.Forms.Cursor]::Position).Bounds
$form = New-Object System.Windows.Forms.Form
$form.FormBorderStyle = 'None'; $form.StartPosition = 'Manual'; $form.ShowInTaskbar = $false; $form.BackColor = 'White'; $form.TopMost = $true
$form.SetBounds($area.X + 1, $area.Y + 1, $area.Width - 2, $area.Height - 2); $form.Show(); $form.Activate(); [U]::SwitchToThisWindow($form.Handle, $true)
function Rest($ms) { $w = [Diagnostics.Stopwatch]::StartNew(); while ($w.ElapsedMilliseconds -lt $ms) { [System.Windows.Forms.Application]::DoEvents(); Start-Sleep -Milliseconds 15 } }
$pics = @(); $bad = 0
function Look {   # width of the window, and how much the cat stands out from the white behind it
    $r = New-Object U+R; [void][U]::GetWindowRect($h, [ref]$r); $w = $r.r - $r.l; $t = $r.b - $r.t
    $bmp = New-Object System.Drawing.Bitmap $w, $t; $g = [System.Drawing.Graphics]::FromImage($bmp); $g.CopyFromScreen($r.l, $r.t, 0, 0, $bmp.Size); $g.Dispose()
    $sum = 0; for ($y = 0; $y -lt $t; $y += 4) { for ($x = 0; $x -lt $w; $x += 4) { $sum += 255 - $bmp.GetPixel($x, $y).B } }
    $script:pics += $bmp; [pscustomobject]@{ Width = $w; Ink = $sum; Visible = [U]::IsWindowVisible($h) }
}
function Check($what, $ok, $more) { if (-not $ok) { $script:bad++ }; '{0}  {1}  {2}' -f $(if ($ok) { 'ok  ' } else { 'FAIL' }), $what, $more }
function Pick($n, $ms = 900) { [void][U]::PostThreadMessageW($t, 0x8003, [IntPtr]$n, [IntPtr]::Zero); Rest $ms }
function Have($what, $ms = 900) { Tell $cfg $what; Rest $ms }
try {
    $p = Start-Process $Exe -PassThru; [void]$p.Handle; Rest 2500
    $h = [U]::FindWindowW('PawsomePointer', 'PawsomePointer'); $id = 0; $t = [U]::GetWindowThreadProcessId($h, [ref]$id)
    if ($id -ne $p.Id) { throw 'not our cat' }
    $a = Look; Check 'shows up' ($a.Visible -and $a.Ink -gt 20000) $a
    Pick 1001; $b = Look; Check 'another character' ([Math]::Abs($b.Ink - $a.Ink) -gt 3000) $b
    $a = $b; Have @{ size = 200 }; $b = Look; Check 'larger' ([Math]::Abs($b.Width / $a.Width - 200 / 128) -lt 0.15) $b
    Have @{ size = 128 }; Pick 1000; $c = Look
    Have @{ opacity = 40 }; $b = Look; Check 'see-through' ($b.Ink -lt $c.Ink * 0.55 -and $b.Ink -gt $c.Ink * 0.25) $b
    Have @{ opacity = 100 }; Pick 4; Check 'pause' (-not [U]::IsWindowVisible($h)); Pick 4; Check 'and back' ([U]::IsWindowVisible($h))
    $most = 0; foreach ($i in 1..6) { [U]::PickMoving($t, 4); Rest 200; $p.Refresh(); $c0 = $p.TotalProcessorTime; Rest 500; $p.Refresh(); $most = [Math]::Max($most, ($p.TotalProcessorTime - $c0).TotalMilliseconds); Pick 4 300 }
    Check 'does nothing while it rests, also when the mouse was moving' ($most -lt 50) "at most $most ms of CPU in 500 ms"
    Have @{ hide_from_screenshots = 'true' }; $b = Look; Check 'left out of screenshots, though on the screen' ($b.Ink -lt 500 -and $b.Visible) $b; Have @{ hide_from_screenshots = 'false' }; $b = Look; Check 'and back in them' ($b.Ink -gt 20000) $b
    $at = [System.Windows.Forms.Cursor]::Position
    # Windows lets a program to the front that has just had a key pressed; F24 does nothing anywhere.
    [U]::keybd_event(0x87, 0, 0, [IntPtr]::Zero); [U]::keybd_event(0x87, 0, 2, [IntPtr]::Zero); [U]::SwitchToThisWindow($form.Handle, $true); $form.Activate(); [void][U]::SetWindowPos($h, [IntPtr](-1), 0, 0, 0, 0, 0x13); Rest 300   # the cat in front of it again
    if ([U]::GetForegroundWindow() -eq $form.Handle) {
        Rest 5200; $c = Look   # the key just now counts as typing too
        foreach ($i in 1..8) { [U]::keybd_event(0x87, 0, 0, [IntPtr]::Zero); [U]::keybd_event(0x87, 0, 2, [IntPtr]::Zero); Rest 250 }   # F24, into our own window
        $b = Look; Check 'fades while typing' ($b.Ink -lt $c.Ink * 0.55) "$b  mouse moved: $($at -ne [System.Windows.Forms.Cursor]::Position)"
        Rest 5500; $b = Look; Check 'and comes back' ($b.Ink -gt $c.Ink * 0.8) $b
        # It has to take the same time whatever the cat is doing: from the first key until it is clearly paler.
        $took = foreach ($wait in 200, 1400, 2600, $Sleep) { Rest (5000 + $wait); $c = Look; $w = [Diagnostics.Stopwatch]::StartNew(); $next = 0; $s = 0
            while ($w.ElapsedMilliseconds -lt 6000) { if ($w.ElapsedMilliseconds -ge $next) { $next += 160; [U]::keybd_event(0x87, 0, 0, [IntPtr]::Zero); [U]::keybd_event(0x87, 0, 2, [IntPtr]::Zero) }; if ((Look).Ink -lt $c.Ink * 0.7) { $s = $w.ElapsedMilliseconds; break } }; $pics = $pics[0..8]; $s }
        $l = $took | Measure-Object -Minimum -Maximum; Check 'as soon in a cat that sleeps as in one that is awake' ($l.Minimum -gt 0 -and $l.Maximum -lt 900) "ms: $took"
        $form.Bounds = $area; Rest 900; Check 'stays over a full screen' ([U]::IsWindowVisible($h))
        Have @{ hide_on_full_screen = 'true' } 1200; Check 'hides from a full screen' (-not [U]::IsWindowVisible($h))
        $form.SetBounds($area.X + 100, $area.Y + 100, $area.Width - 200, $area.Height - 200); Rest 1300; Check 'and comes back after it' ([U]::IsWindowVisible($h))
    } else { 'SKIPPED typing and full screen: our window did not get to the front' }
    [void][U]::PostMessageW($h, 0x10, [IntPtr]::Zero, [IntPtr]::Zero); Check 'quits' ($p.WaitForExit(4000))
    Get-Content $cfg -Encoding utf8 | Where-Object { $_ -notmatch '^#' }
} finally {
    $form.Close(); if ($p -and -not $p.HasExited) { $p.Kill(); $p.WaitForExit() }
    Remove-Item $Dir -Recurse -Force
}
$all = New-Object System.Drawing.Bitmap (260 * $pics.Count), 260; $g = [System.Drawing.Graphics]::FromImage($all)
for ($i = 0; $i -lt $pics.Count; $i++) { $g.DrawImage($pics[$i], $i * 260, 0) }; $g.Dispose(); $all.Save((Join-Path (Get-Location) $Out))
"$bad failed"
