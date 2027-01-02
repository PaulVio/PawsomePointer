# Uses the window with the settings of a pet that really runs: every button, the sliders, the shelf, and how it closes.
# The program runs as on another computer: nothing but the exe, in a new folder far from the project.
# The clicks are sent to the window only. Leave the mouse alone meanwhile: while a slider is held, the window listens to it too. Close your own PawsomePointer first.
# tools/window.ps1 [-Exe target\work\release\pawsomepointer.exe] [-Out out\window\live]
param([string]$Exe = 'target\work\release\pawsomepointer.exe', [string]$Out = 'out/window/live')
$ErrorActionPreference = 'Stop'
$base = Join-Path ([IO.Path]::GetFullPath($env:TEMP)) "paw-window-$PID"
$Dir = "$base\My $([char]0x0E41)$([char]0x0E21)$([char]0x0E27)\PawsomePointer"; $folder = "$Dir\characters"; $cfg = "$Dir\config.toml"
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System;using System.Text;using System.Runtime.InteropServices;
public static class W { public struct P { public int x, y; } public struct R { public int l, t, r, b; }
  [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern IntPtr FindWindowW(string c,string t);
  [DllImport("user32.dll")] public static extern int GetWindowThreadProcessId(IntPtr h,out int p);
  [DllImport("user32.dll")] public static extern bool PostThreadMessageW(int t,uint m,IntPtr w,IntPtr l);
  [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr h,uint m,IntPtr w,IntPtr l);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint f);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr h);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int n);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern void keybd_event(byte k, byte s, uint f, IntPtr e);
  [DllImport("user32.dll")] public static extern void SwitchToThisWindow(IntPtr h, bool tab);
  [DllImport("user32.dll")] public static extern bool GetCursorPos(out P p);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr c); }
'@
[void][W]::SetProcessDpiAwarenessContext([IntPtr](-4)); $mouse = New-Object W+P; [void][W]::GetCursorPos([ref]$mouse)
function Pet { [W]::FindWindowW('PawsomePointer', 'PawsomePointer') }
function Panel { [W]::FindWindowW('PawsomePointerSettings', 'PawsomePointer') }
function Dialog { [W]::FindWindowW('#32770', 'PawsomePointer') }
if ((Pet) -ne [IntPtr]::Zero -or (Panel) -ne [IntPtr]::Zero) { throw 'PawsomePointer is already running' }
$bad = 0
function Check($what, $ok, $more) { if (-not $ok) { $script:bad++ }; '{0}  {1}  {2}' -f $(if ($ok) { 'ok  ' } else { 'FAIL' }), $what, $more }
function Until($f, $ms = 4000) { $w = [Diagnostics.Stopwatch]::StartNew(); while ($w.ElapsedMilliseconds -lt $ms) { if (& $f) { return $true }; Start-Sleep -Milliseconds 10 }; $false }
function Rect($h) { $r = New-Object W+R; [void][W]::GetWindowRect($h, [ref]$r); $r }
function Wide($h) { $r = Rect $h; $r.r - $r.l }
# Places are in the points of the design, 1000 by 672.
function At($x, $y) { $z = (Wide $script:h) / 1000; [IntPtr]([int]($x * $z) -bor ([int]($y * $z) -shl 16)) }
function Down($x, $y) { [void][W]::PostMessageW($script:h, 0x200, [IntPtr]0, (At $x $y)); [void][W]::PostMessageW($script:h, 0x201, [IntPtr]1, (At $x $y)) }
# The real mouse goes along, as in a hand: Windows tells the window of it by itself whenever something moves below it.
function Pull($x, $y) { $r = Rect $script:h; $z = ($r.r - $r.l) / 1000; [void][W]::SetCursorPos($r.l + $x * $z, $r.t + $y * $z); [void][W]::PostMessageW($script:h, 0x200, [IntPtr]1, (At $x $y)) }
function Up($x, $y) { [void][W]::PostMessageW($script:h, 0x202, [IntPtr]0, (At $x $y)) }
function Click($x, $y, $ms = 250) { Down $x $y; Up $x $y; Start-Sleep -Milliseconds $ms }
function Key($k, $ms = 120) { [void][W]::PostMessageW($script:h, 0x100, [IntPtr]$k, [IntPtr]0); Start-Sleep -Milliseconds $ms }
function Answer($button) { $d = [IntPtr]::Zero; [void](Until { $script:d = Dialog; $script:d -ne [IntPtr]::Zero }); [void][W]::PostMessageW($script:d, 0x111, [IntPtr]$button, [IntPtr]0); Start-Sleep -Milliseconds 700 }
function Says($name) { $t = ''; try { $t = [IO.File]::ReadAllText($cfg) } catch {}; if ($t -match "(?m)^$name = (.+?)\s*(#.*)?$") { $Matches[1].Trim('"') } }
function Snap($name) { $r = Rect $script:h; $b = New-Object System.Drawing.Bitmap ($r.r - $r.l), ($r.b - $r.t); $g = [System.Drawing.Graphics]::FromImage($b); $dc = $g.GetHdc(); [void][W]::PrintWindow($script:h, $dc, 2); $g.ReleaseHdc($dc); $g.Dispose(); $b.Save([IO.Path]::GetFullPath("$Out/$name.png")); $b.Dispose() }
function Id($h) { $i = 0; [void][W]::GetWindowThreadProcessId($h, [ref]$i); $i }
function Cpu($id, $secs) { $p = Get-Process -Id $id; $a = $p.TotalProcessorTime; $w = [Diagnostics.Stopwatch]::StartNew(); Start-Sleep -Milliseconds ($secs * 1000); $p.Refresh(); ($p.TotalProcessorTime - $a).TotalMilliseconds / $w.ElapsedMilliseconds / [Environment]::ProcessorCount * 100 }
# The pet and the window. A third one may be there to put the arrow of Windows back.
function Both { @(Get-CimInstance Win32_Process -Filter "Name='pawsomepointer.exe'" | Where-Object { $_.CommandLine -notmatch '--guard' }).Count }
$run = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
function Starts { (Get-ItemProperty $run -ErrorAction SilentlyContinue).PawsomePointer }
$mine = Starts
$tabs = 60, 150, 205, 265, 340, 420
try {
    New-Item -ItemType Directory $Dir -Force | Out-Null; New-Item -ItemType Directory $Out -Force | Out-Null; Copy-Item $Exe "$Dir\pawsomepointer.exe"; $exe2 = "$Dir\pawsomepointer.exe"
    Start-Process $exe2 -WorkingDirectory $env:windir
    Check 'the first start opens the window' (Until { ((Panel) -ne [IntPtr]::Zero) -and [W]::IsWindowVisible((Panel)) }); $h = Panel; $pet = Id (Pet); $own = Id $h
    Start-Sleep -Milliseconds 700; Snap 'first'; Check 'two processes, and one file with the settings' ($pet -ne $own -and (Test-Path $cfg))
    Click 700 26; Click 700 26   # nothing there
    if ((Says language) -eq 'english') { Click 790 26 }; Check 'Thai' (Until { (Says language) -eq 'thai' }); Click 630 433; Snap 'main'
    Click 790 26; Check 'English' (Until { (Says language) -eq 'english' }); Snap 'english'; Click 790 26

    $size = Wide (Pet); $before = [IO.File]::GetLastWriteTimeUtc($cfg)
    Down 856 208; foreach ($x in 870, 890, 910, 925, 938) { Pull $x 208; Start-Sleep -Milliseconds 60 }
    Check 'the pet grows while the slider is pulled' (Until { Pull 938 208; Start-Sleep -Milliseconds 50; (Wide (Pet)) -gt $size * 1.8 }) "$size -> $(Wide (Pet))"
    Snap 'size'; Start-Sleep -Milliseconds 2000
    Check 'nothing is written as long as it is held' ([IO.File]::GetLastWriteTimeUtc($cfg) -eq $before -and (Says size) -eq '128')
    Up 938 208; Check 'let go, it is kept' (Until { (Says size) -eq '256' }) (Says size)
    Down 938 208; Pull 856 208; Up 856 208; Check 'back to the usual size' (Until { (Says size) -eq '128' }) (Says size)
    Down 938 284; Pull 774 284; Up 774 284; Check 'opacity' (Until { (Says opacity) -eq '20' }) (Says opacity)
    Down 774 284; Pull 938 284; Up 938 284; [void](Until { (Says opacity) -eq '100' })
    Down 856 360; Pull 938 360; Start-Sleep -Milliseconds 400; Snap 'speed'; Up 938 360; Check 'speed' (Until { (Says speed) -eq 'eager' }) (Says speed)
    Down 938 360; Pull 900 360; Up 900 360; Check 'a speed in between' (Until { (Says speed) -match '^\d+$' }) (Says speed)

    Click 180 575; Check 'another animal' (Until { (Says character) -eq 'mek' }) (Says character)
    # The stage only moves while the window is in front. Windows lets it there after a key was pressed; F24 does nothing anywhere.
    [W]::keybd_event(0x87, 0, 0, [IntPtr]0); [W]::keybd_event(0x87, 0, 2, [IntPtr]0); [W]::SwitchToThisWindow($h, $true); Start-Sleep -Milliseconds 300
    foreach ($k in 0..7) { if ($k -eq 3) { $front = [W]::GetForegroundWindow() -eq $h }; Click (86 + 116 * ($k % 2)) (118 + 92 * [Math]::Floor($k / 2)) 650; Snap "move$k" }
    if ($front) { $seen = 0..7 | ForEach-Object { $b = New-Object System.Drawing.Bitmap ([IO.Path]::GetFullPath("$Out/move$_.png")); $t = ''; $z = $b.Width / 1000; for ($y = 80; $y -lt 410; $y += 15) { for ($x = 340; $x -lt 670; $x += 15) { $t += $b.GetPixel([int]($x * $z), [int]($y * $z)).R.ToString('x2') } }; $b.Dispose(); $t }; Check 'every move looks different on the stage' (@($seen | Select-Object -Unique).Count -eq 8) } else { 'SKIPPED the moves on the stage: our window did not get to the front' }
    foreach ($t in $tabs) { Click $t 494 }; Snap 'nobody'
    Click 487 574 900; Check 'rolled from the empty shelf' ((Says character) -eq 'random' -and (Test-Path "$folder\random.toml")); Snap 'rolled'
    Click 452 433 600; Check 'not wanted: the one before comes back' ((Says character) -eq 'mek' -and -not (Test-Path "$folder\random.toml"))
    Click 850 494 900; $one = [IO.File]::ReadAllText("$folder\random.toml"); Key 0x1B
    Check 'rolled from the button' ((Says character) -eq 'random')
    # Where the buttons are depends on the name, so these are found with the keyboard: switch, language, gear, moves, three sliders, and then they come.
    foreach ($i in 1..10) { Key 9 30 }; Snap 'focus'; Key 0x0D 900; Check 'kept' ((Says character) -eq 'mine-1' -and (Test-Path "$folder\mine-1.toml")); Snap 'kept'
    Key 0x1B; foreach ($i in 1..8) { Key 9 30 }; Key 0x0D 100; Answer 7; Check 'asks before it removes' (Test-Path "$folder\mine-1.toml")
    Key 0x0D 100; Answer 6; Check 'removes it' (-not (Test-Path "$folder\mine-1.toml") -and (Says character) -eq 'som'); Snap 'removed'
    $binned = @((New-Object -ComObject Shell.Application).Namespace(10).Items() | Where-Object { $_.ExtendedProperty('System.Recycle.DeletedFrom') -eq $folder }); Check 'into the Recycle Bin' ($binned.Count -eq 1)
    foreach ($b in $binned) { Remove-Item -LiteralPath $b.Path, ($b.Path -replace '\\\$R([^\\]+)$', '\$$I$1') }   # our own, of this run only
    Key 0x1B; foreach ($i in 1..40) { Key 9 15 }   # the keyboard goes round without harm
    Snap 'keyboard'

    Click 215 26; Check 'takes a break' (Until { -not [W]::IsWindowVisible((Pet)) }); Snap 'rests'
    Down 856 208; Pull 880 208; Check 'comes out while its size is set' (Until { [W]::IsWindowVisible((Pet)) }); Up 880 208; Check 'and goes again' (Until { -not [W]::IsWindowVisible((Pet)) })
    Click 215 26; Check 'comes back' (Until { [W]::IsWindowVisible((Pet)) })

    Click 876 26; Snap 'gear'
    Click 432 184; Check 'paw' (Until { (Says pointer) -eq 'paw' }); Click 360 184; Check 'dot' (Until { (Says pointer) -eq 'dot' }); Click 288 184; Check 'arrow' (Until { (Says pointer) -eq 'arrow' })
    Click 443 376; Check 'no shortcut' (Until { (Says menu_key) -eq 'off' }); Snap 'gear2'; Click 443 376; Check 'shortcut' (Until { (Says menu_key) -eq 'ctrl+alt+shift+p' })
    $was = (Says fade_when_typing), (Says hide_on_full_screen), (Says hide_from_screenshots)
    foreach ($k in 0..2) { Click 923 (184 + 96 * $k) }
    $now = (Says fade_when_typing), (Says hide_on_full_screen), (Says hide_from_screenshots); Check 'three switches' (@(0..2 | Where-Object { $was[$_] -ne $now[$_] }).Count -eq 3) "$was -> $now"
    if (-not $mine) { Click 443 280 500; $there = Starts; Click 443 280 500; Check 'starts with Windows, and no more' ("$there" -eq "`"$exe2`"" -and -not (Starts)) }
    Click 820 636 100; Answer 6; Check 'reset' ((Says fade_when_typing) -eq 'true' -and (Says hide_from_screenshots) -eq 'false' -and (Says character) -eq 'som' -and (Says language) -eq 'thai')
    Click 52 88

    Start-Process $exe2; Start-Sleep -Milliseconds 900; Check 'started again, there is still one of each' ((Both) -eq 2) (Both)
    Click 931 26 500; Check 'small' ([W]::IsIconic($h)); Start-Process $exe2; Check 'started again, it comes back' (Until { -not [W]::IsIconic($h) })
    [void][W]::PostMessageW((Pet), 0x8001, [IntPtr]1, [IntPtr]0x202); Start-Sleep -Milliseconds 400; Check 'a click on the icon finds it' ((Both) -eq 2)

    Start-Sleep -Milliseconds 300; $mb = (Get-Process -Id $own).PrivateMemorySize64 / 1MB; $mbp = (Get-Process -Id $pet).PrivateMemorySize64 / 1MB
    [W]::SwitchToThisWindow($h, $true); Start-Sleep -Milliseconds 300; $front = [W]::GetForegroundWindow() -eq $h
    Click 86 118 50; $busy = Cpu $own 3; Check 'moving, at most 2 % of the computer' ($front -and $busy -le 2 -and $busy -gt 0.1) ('{0:N2} %' -f $busy)
    $two = (Get-Process -Id $own), (Get-Process -Id $pet); $c0 = ($two | ForEach-Object { $_.TotalProcessorTime.TotalMilliseconds }); $w = [Diagnostics.Stopwatch]::StartNew(); Down 856 208
    while ($w.ElapsedMilliseconds -lt 3000) { Pull (856 + 82 * [Math]::Sin($w.ElapsedMilliseconds / 300)) 208; Start-Sleep -Milliseconds 12 }
    $two | ForEach-Object { $_.Refresh() }; $used = 0, 1 | ForEach-Object { ($two[$_].TotalProcessorTime.TotalMilliseconds - $c0[$_]) / $w.ElapsedMilliseconds / [Environment]::ProcessorCount * 100 }; Up 856 208
    'while the size is pulled to and fro: window {0:N2} %, pet {1:N2} %' -f $used[0], $used[1]
    [void][W]::ShowWindow($h, 6); Start-Sleep -Milliseconds 300; $still = Cpu $own 3; Check 'small, nothing at all' ($still -lt 0.05) ('{0:N2} %' -f $still); [void][W]::ShowWindow($h, 9)
    Check 'at most 25 MB' ($mb -le 25) ('{0:N1} MB, the pet {1:N1} MB' -f $mb, $mbp)

    Click 977 26 600; Check 'closed, its process has gone and the pet stays' (-not (Get-Process -Id $own -ErrorAction SilentlyContinue) -and (Get-Process -Id $pet))
    $w = [Diagnostics.Stopwatch]::StartNew(); [void][W]::PostMessageW((Pet), 0x8001, [IntPtr]1, [IntPtr]0x202); [void](Until { ((Panel) -ne [IntPtr]::Zero) -and [W]::IsWindowVisible((Panel)) }); $ms = $w.ElapsedMilliseconds; $h = Panel; $own = Id $h
    Check 'opens within half a second' ($ms -le 500) "$ms ms"; Start-Sleep -Milliseconds 600
    # Picked in the menu of the pet, it shows here too; the picture of the window tells.
    $i = 0; [void][W]::PostThreadMessageW([W]::GetWindowThreadProcessId((Pet), [ref]$i), 0x8003, [IntPtr]1002, [IntPtr]0); Start-Sleep -Milliseconds 700; Snap 'menu'
    $b = New-Object System.Drawing.Bitmap ([IO.Path]::GetFullPath("$Out/menu.png")); $c = $b.GetPixel([int]($b.Width * .47), [int]($b.Height * .25)); $b.Dispose(); Check 'the menu and the window agree' ((Says character) -eq 'muek' -and $c.R -lt 60) "$c"
    # The pet falls over: the window keeps what is chosen, and can call it back.
    Stop-Process -Id $pet -Force; Start-Sleep -Milliseconds 500; Down 856 208; Pull 774 208; Up 774 208; Check 'without the pet the window keeps the settings' (Until { (Says size) -eq '64' }); Snap 'alone'
    Click 215 26; Check 'and calls it back' (Until { (Pet) -ne [IntPtr]::Zero -and [W]::IsWindowVisible((Pet)) }); Start-Sleep -Milliseconds 500; Check 'as it was set' ((Wide (Pet)) -lt $size * 0.6) (Wide (Pet))
    [void][W]::PostMessageW((Pet), 0x10, [IntPtr]0, [IntPtr]0); Check 'the pet quits, and the window with it' (Until { @(Get-Process pawsomepointer -ErrorAction SilentlyContinue).Count -eq 0 })
}
finally { [void][W]::SetCursorPos($mouse.x, $mouse.y);
    Get-Process pawsomepointer -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq "$Dir\pawsomepointer.exe" } | Stop-Process
    Start-Sleep -Milliseconds 500
    if (-not $mine -and (Starts)) { Remove-ItemProperty $run PawsomePointer }
    if ($base -like '*\paw-window-*') { Remove-Item -Recurse -Force $base -ErrorAction SilentlyContinue }
}
if ($bad) { "$bad wrong"; exit 1 } else { 'all as it should be' }
