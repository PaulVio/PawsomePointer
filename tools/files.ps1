# Adds characters from files with the button of the window, good ones and bad ones, rolls twice from the menu, and turns the lights off.
# The program runs in a new folder of its own. For the dark colours the setting of Windows is changed for about a second and put back; only our window is told.
# Close your own PawsomePointer first. tools/files.ps1 [-Exe target\work\release\pawsomepointer.exe] [-Out out\window\files]
param([string]$Exe = 'target\work\release\pawsomepointer.exe', [string]$Out = 'out/window/files')
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'tell.ps1')
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System;using System.Text;using System.Runtime.InteropServices;
public static class F { public struct R { public int l, t, r, b; }
  delegate bool Each(IntPtr h, IntPtr d);
  [DllImport("user32.dll")] static extern bool EnumWindows(Each f, IntPtr d);
  [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern int GetClassNameW(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern IntPtr FindWindowW(string c,string t);
  [DllImport("user32.dll")] public static extern int GetWindowThreadProcessId(IntPtr h,out int p);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern bool PostThreadMessageW(int t,uint m,IntPtr w,IntPtr l);
  [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr h,uint m,IntPtr w,IntPtr l);
  [DllImport("user32.dll")] public static extern IntPtr SendMessageW(IntPtr h,uint m,IntPtr w,IntPtr l);
  [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern IntPtr SendDlgItemMessageW(IntPtr h,int i,uint m,IntPtr w,string l);
  [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern int GetDlgItemTextW(IntPtr h, int i, StringBuilder s, int n);
  [DllImport("user32.dll")] public static extern IntPtr GetDlgItem(IntPtr h, int i);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint f);
  [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr c);
  public static string Text(IntPtr h) { var s = new StringBuilder(900); GetDlgItemTextW(h, 65535, s, 900); return s.ToString(); }
  // The question or the list of files that a program has open.
  public static IntPtr Dialog(int process) { var found = IntPtr.Zero; EnumWindows((h, d) => { int p; GetWindowThreadProcessId(h, out p); var s = new StringBuilder(40); GetClassNameW(h, s, 40); if (p == process && s.ToString() == "#32770" && IsWindowVisible(h)) { found = h; return false; } return true; }, IntPtr.Zero); return found; } }
'@
[void][F]::SetProcessDpiAwarenessContext([IntPtr](-4))
function Pet { [F]::FindWindowW('PawsomePointer', 'PawsomePointer') }
function Panel { [F]::FindWindowW('PawsomePointerSettings', 'PawsomePointer') }
if ((Pet) -ne [IntPtr]::Zero -or (Panel) -ne [IntPtr]::Zero) { throw 'PawsomePointer is already running' }
$bad = 0; $none = [IntPtr]::Zero
function Check($what, $ok, $more) { if (-not $ok) { $script:bad++ }; '{0}  {1}  {2}' -f $(if ($ok) { 'ok  ' } else { 'FAIL' }), $what, $more }
function Until($f, $ms = 5000) { $w = [Diagnostics.Stopwatch]::StartNew(); while ($w.ElapsedMilliseconds -lt $ms) { if (& $f) { return $true }; Start-Sleep -Milliseconds 15 }; $false }
function Click($x, $y, $ms = 350) { $r = New-Object F+R; [void][F]::GetWindowRect($h, [ref]$r); $z = ($r.r - $r.l) / 1000; $at = [IntPtr]([int]($x * $z) -bor ([int]($y * $z) -shl 16)); [void][F]::PostMessageW($h, 0x200, $none, $at); [void][F]::PostMessageW($h, 0x201, [IntPtr]1, $at); [void][F]::PostMessageW($h, 0x202, $none, $at); Start-Sleep -Milliseconds $ms }
function Picture($name) { $r = New-Object F+R; [void][F]::GetWindowRect($h, [ref]$r); $b = New-Object System.Drawing.Bitmap ($r.r - $r.l), ($r.b - $r.t); $g = [System.Drawing.Graphics]::FromImage($b); $dc = $g.GetHdc(); [void][F]::PrintWindow($h, $dc, 2); $g.ReleaseHdc($dc); $g.Dispose(); $b.Save([IO.Path]::GetFullPath("$Out/$name.png")); $b }
# The colours in a part of the window, as one long word.
function Part($b, $x0, $y0, $x1, $y1) { $z = $b.Width / 1000; $t = ''; for ($y = $y0; $y -lt $y1; $y += 9) { for ($x = $x0; $x -lt $x1; $x += 9) { $t += $b.GetPixel([int]($x * $z), [int]($y * $z)).ToArgb().ToString('x8') } }; $t }
function Says($name) { if ([IO.File]::ReadAllText($cfg) -match "(?m)^$name = (.+?)\s*(#.*)?$") { $Matches[1].Trim('"') } }
function Dialog { $script:d = [F]::Dialog($own); $script:d -ne $none }
# Opens the list of files and chooses one.
function Add-File($file) { Click 938 494 50; if (-not (Until { (Dialog) -and [F]::GetDlgItem($script:d, 0x47C) -ne $none })) { throw 'no list of files' }; Start-Sleep -Milliseconds 400; [void][F]::SendDlgItemMessageW($d, 0x47C, 0xC, $none, $file); [void][F]::PostMessageW($d, 0x111, [IntPtr]1, $none); $list = $d; [void](Until { -not [F]::IsWindowVisible($list) }); Start-Sleep -Milliseconds 500 }
function Asked($button) { if (-not (Until { Dialog } 1500)) { return '' }; $t = [F]::Text($d); [void][F]::PostMessageW($d, 0x111, [IntPtr]$button, $none); Start-Sleep -Milliseconds 500; $t }
function Animal($file, $id, $name, $base) { [IO.File]::WriteAllText($file, "format = 1`nid = `"$id`"`nname = `"$name`"`n[coat]`nbase = `"$base`"`nbelly = `"$base`"`n[ears]`nshape = `"long`"`n") }
$base = Join-Path ([IO.Path]::GetFullPath($env:TEMP)) "paw-files-$PID"; $Dir = "$base\program"; $cfg = "$Dir\config.toml"; $folder = "$Dir\characters"
$thai = -join [char[]](0x0E15, 0x0E31, 0x0E27, 0x20, 0x0E43, 0x0E2B, 0x0E21, 0x0E48); $theme = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize'; $light = $null
try {
    [void](New-Item -ItemType Directory $Dir); [void](New-Item -ItemType Directory $Out -Force); [void](New-Item -ItemType Directory "$base\$thai"); Copy-Item $Exe "$Dir\pawsomepointer.exe"; $from = "$base\$thai"
    Start-Process "$Dir\pawsomepointer.exe" -WorkingDirectory $env:windir; [void](Until { (Panel) -ne $none -and [F]::IsWindowVisible((Panel)) }); Start-Sleep -Milliseconds 700; $h = Panel; $own = 0; [void][F]::GetWindowThreadProcessId($h, [ref]$own); $id = 0; $t = [F]::GetWindowThreadProcessId((Pet), [ref]$id)
    Tell $cfg @{ language = '"english"' }; Start-Sleep -Milliseconds 400

    Animal "$from\red.toml" 'probe' 'Probe' '#D03030'; Add-File "$from\red.toml"
    Check 'a file is added, and chosen' ((Says character) -eq 'probe' -and (Test-Path "$folder\probe.toml")); $b = Picture 'added'; $c = $b.GetPixel([int]($b.Width * .5), [int]($b.Height * .3)); $b.Dispose(); Check 'and is on the stage' ($c.R -gt $c.G + 60) "$c"
    Add-File "$from\red.toml"; Check 'the same again asks nothing' (-not (Dialog))
    Animal "$from\green.toml" 'probe' 'Probe' '#30B040'; Add-File "$from\green.toml"; $q = Asked 7; Check 'another one with that id asks' ($q -match 'probe') $q; Check 'no: the old one stays' ([IO.File]::ReadAllText("$folder\probe.toml") -match 'D03030')
    Add-File "$from\green.toml"; [void](Asked 6); $b = Picture 'replaced'; $c = $b.GetPixel([int]($b.Width * .5), [int]($b.Height * .3)); $b.Dispose(); Check 'yes: the new one is there, and on the stage' ([IO.File]::ReadAllText("$folder\probe.toml") -match '30B040' -and $c.G -gt $c.R + 40) "$c"
    # Kept in another folder, two animals may have the same number.
    foreach ($k in @('#D03030', 'mine-1'), @('#30B040', 'mine-2')) { Animal "$from\mine-1.toml" 'mine-1' 'Kept' $k[0]; Add-File "$from\mine-1.toml"; Check "one that was kept elsewhere becomes $($k[1])" (-not (Dialog) -and (Says character) -eq $k[1]) }
    Check 'and the first one is still there' ([IO.File]::ReadAllText("$folder\mine-1.toml") -match 'D03030'); Animal "$from\red.toml" 'probe' 'Probe' '#D03030'; Add-File "$from\red.toml"; [void](Asked 6)
    $n = @(Get-ChildItem $folder).Count
    Animal "$from\som.toml" 'som' 'Som' '#D03030'; Add-File "$from\som.toml"; $q = Asked 2; Check 'one with the id of an animal of the program is refused' ($q -match '"som"') $q
    [IO.File]::WriteAllText("$from\broken.toml", "format = 1`nid = `"x`"`n[coat]`nbase = `"rouge`"`n"); Add-File "$from\broken.toml"; $q = Asked 2; Check 'a broken one is refused, and it says why' ($q -match 'broken.toml' -and $q.Length -gt 60) ($q -replace '\s+', ' ')
    [IO.File]::WriteAllBytes("$from\picture.toml", [byte[]](0x89, 0x50, 0x4E, 0x47, 0, 255, 254, 1, 2)); Add-File "$from\picture.toml"; $q = Asked 2; Check 'so is something else altogether' ($q -match 'picture.toml') ($q -replace '\s+', ' ')
    Check 'none of these was put into the folder' (@(Get-ChildItem $folder).Count -eq $n -and (Says character) -eq 'probe')
    Click 938 494 50; [void](Until { (Dialog) -and [F]::GetDlgItem($script:d, 0x47C) -ne $none }); Start-Sleep -Milliseconds 400; [void][F]::PostMessageW($d, 0x111, [IntPtr]2, $none); Start-Sleep -Milliseconds 400; Check 'cancelled, nothing happens' (-not (Dialog) -and (Says character) -eq 'probe')

    # Rolled from the menu of the pet: the window shows each of them, on both of its pages.
    $seen = @(); foreach ($i in 1..3) { [void][F]::PostThreadMessageW($t, 0x8003, [IntPtr]9, $none); Start-Sleep -Milliseconds 900; $b = Picture "roll$i"; $seen += Part $b 380 130 620 380; $b.Dispose() }
    Check 'every roll from the menu is on the stage' (@($seen | Select-Object -Unique).Count -eq 3)
    Click 876 26; $seen = @(); foreach ($i in 1..3) { [void][F]::PostThreadMessageW($t, 0x8003, [IntPtr]9, $none); Start-Sleep -Milliseconds 900; $b = Picture "nap$i"; $seen += Part $b 400 440 600 585; $b.Dispose() }
    Check 'and on the page with the settings' (@($seen | Select-Object -Unique).Count -eq 3); Click 52 88

    $light = (Get-ItemProperty $theme).AppsUseLightTheme; $b = Picture 'light'; $c0 = $b.GetPixel(300, 20); $b.Dispose()
    Set-ItemProperty $theme AppsUseLightTheme 0; [void][F]::SendMessageW($h, 0x1A, $none, $none); Start-Sleep -Milliseconds 600; $b = Picture 'dark'; $c1 = $b.GetPixel(300, 20); $b.Dispose(); Click 876 26; (Picture 'darkgear').Dispose(); Click 52 88
    Set-ItemProperty $theme AppsUseLightTheme 1; [void][F]::SendMessageW($h, 0x1A, $none, $none); Start-Sleep -Milliseconds 600; $b = Picture 'light2'; $c2 = $b.GetPixel(300, 20); $b.Dispose()
    Check 'dark when Windows is, and light again' ($c0.GetBrightness() -gt .8 -and $c1.GetBrightness() -lt .3 -and $c2 -eq $c0) "$($c0.Name) $($c1.Name) $($c2.Name)"
    [void][F]::PostMessageW((Pet), 0x10, $none, $none); Check 'quits' (Until { (Pet) -eq $none -and (Panel) -eq $none })
} finally {
    if ($null -ne $light) { Set-ItemProperty $theme AppsUseLightTheme $light }
    Get-Process pawsomepointer -ErrorAction SilentlyContinue | Where-Object { $_.Path -like "$Dir\*" } | Stop-Process -Force; Start-Sleep -Milliseconds 300; Remove-Item $base -Recurse -ErrorAction SilentlyContinue
}
if ($bad) { "$bad wrong" } else { 'all as it should be' }; exit $bad
