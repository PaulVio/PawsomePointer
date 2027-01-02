# Two copies of the program in two folders, and a pet that is asking something: nobody may write the settings of somebody else.
# The clicks are sent to the windows only. Close your own PawsomePointer first. tools/copies.ps1 [-Exe target\work\release\pawsomepointer.exe]
param([string]$Exe = 'target\work\release\pawsomepointer.exe')
$ErrorActionPreference = 'Stop'
Add-Type @'
using System;using System.Collections.Generic;using System.Runtime.InteropServices;
public static class C { public struct R { public int l, t, r, b; }
  [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern IntPtr FindWindowExW(IntPtr p,IntPtr a,string c,string t);
  [DllImport("user32.dll")] public static extern int GetWindowThreadProcessId(IntPtr h,out int p);
  [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr h,uint m,IntPtr w,IntPtr l);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr c);
  public static IntPtr[] All(string c) { var l = new List<IntPtr>(); var h = IntPtr.Zero; while ((h = FindWindowExW(IntPtr.Zero, h, c, "PawsomePointer")) != IntPtr.Zero) if (IsWindowVisible(h)) l.Add(h); return l.ToArray(); } }
'@
[void][C]::SetProcessDpiAwarenessContext([IntPtr](-4)); $none = [IntPtr]::Zero
if (@(Get-Process pawsomepointer -ErrorAction SilentlyContinue).Count) { throw 'PawsomePointer is already running' }
$bad = 0
function Check($what, $ok, $more) { if (-not $ok) { $script:bad++ }; '{0}  {1}  {2}' -f $(if ($ok) { 'ok  ' } else { 'FAIL' }), $what, $more }
function Until($f, $ms = 5000) { $w = [Diagnostics.Stopwatch]::StartNew(); while ($w.ElapsedMilliseconds -lt $ms) { if (& $f) { return $true }; Start-Sleep -Milliseconds 15 }; $false }
function Home($h) { $i = 0; [void][C]::GetWindowThreadProcessId($h, [ref]$i); $p = (Get-Process -Id $i -ErrorAction SilentlyContinue).Path; if ($p) { Split-Path (Split-Path $p) -Leaf } } # it may just be ending
# The window with the settings of copy A or B.
function Panel($of) { foreach ($h in [C]::All('PawsomePointerSettings')) { if ((Home $h) -eq $of) { return $h } }; $none }
function Box { $b = [C]::All('#32770'); if ($b.Count) { $b[0] } else { $none } }
function Click($h, $x, $y, $ms = 400) { $r = New-Object C+R; [void][C]::GetWindowRect($h, [ref]$r); $z = ($r.r - $r.l) / 1000; $at = [IntPtr]([int]($x * $z) -bor ([int]($y * $z) -shl 16)); foreach ($m in 0x200, 0x201, 0x202) { [void][C]::PostMessageW($h, $m, [IntPtr][int]($m -eq 0x201), $at) }; Start-Sleep -Milliseconds $ms }
function Shut($h) { if ($h -ne $none) { [void][C]::PostMessageW($h, 0x10, $none, $none) } }
function Count { @(Get-Process pawsomepointer -ErrorAction SilentlyContinue | Where-Object { $_.Path -like "$base\*" }).Count }
# The pet may be writing it at this very moment.
function Text($of) { for ($i = 0; ; $i++) { try { return [IO.File]::ReadAllText("$base\$of\config.toml") } catch { if ($i -ge 20) { throw }; Start-Sleep -Milliseconds 50 } } }
# Ends all that this script has started.
function Stop-Here { foreach ($c in '#32770', 'PawsomePointerSettings') { foreach ($h in [C]::All($c)) { Shut $h } }; Shut ([C]::FindWindowExW($none, $none, 'PawsomePointer', 'PawsomePointer')); [void](Until { (Count) -eq 0 } 8000) }
$base = Join-Path ([IO.Path]::GetFullPath($env:TEMP)) "paw-copies-$PID"
try {
    foreach ($d in 'A', 'B') { [void](New-Item -ItemType Directory "$base\$d"); Copy-Item $Exe "$base\$d\pawsomepointer.exe"; [IO.File]::WriteAllText("$base\$d\config.toml", "size = 12$(if ($d -eq 'A') { 1 } else { 2 })`nlanguage = `"english`"`n") }
    $b = Text B
    Start-Process "$base\A\pawsomepointer.exe"; Start-Sleep -Milliseconds 900; Start-Process "$base\B\pawsomepointer.exe"
    Check 'the second copy opens the window of the one that runs' ((Until { (Panel A) -ne $none }) -and (Panel B) -eq $none); Start-Sleep -Milliseconds 700; Shut (Panel A); [void](Until { (Panel A) -eq $none })
    Start-Process "$base\B\pawsomepointer.exe" '--settings'; Check 'asked for by name, its own window comes' (Until { (Panel B) -ne $none }); Start-Sleep -Milliseconds 700
    $a = Text A; $h = Panel B; Click $h 876 26; Click $h 922 280 600
    Check 'what is chosen there is kept there' ((Text B) -match '(?m)^hide_on_full_screen = true' -and (Text B) -match '(?m)^size = 122'); Check 'and the other copy knows nothing of it' ((Text A) -eq $a)
    Start-Process "$base\A\pawsomepointer.exe"; Check 'both windows can be open' (Until { (Panel A) -ne $none -and (Panel B) -ne $none })
    Shut (Panel A); Shut (Panel B); foreach ($p in [C]::All('PawsomePointer')) { Shut $p }; [void](Until { (Count) -eq 0 } 8000)

    # The window is open, and the pet that starts has to ask something first.
    [IO.File]::WriteAllText("$base\A\config.toml", "character = `"nobody`"`nsize = 121`nlanguage = `"english`"`n"); $a = Text A
    Start-Process "$base\A\pawsomepointer.exe" '--settings'; if ((Until { (Box) -ne $none } 1200)) { Shut (Box) }; [void](Until { (Panel A) -ne $none }); Start-Sleep -Milliseconds 700
    Start-Process "$base\A\pawsomepointer.exe"; Check 'the pet misses its character and says so' (Until { (Box) -ne $none }); Start-Sleep -Milliseconds 300
    $h = Panel A; Click $h 876 26; Click $h 922 280 900; Check 'the window does not write meanwhile' ((Text A) -eq $a)
    [void][C]::PostMessageW((Box), 0x111, [IntPtr]2, $none)
    Check 'what was chosen arrives after the answer' (Until { (Text A) -match '(?m)^hide_on_full_screen = true' }); Check 'and the character that is missing stays chosen' ((Text A) -match '(?m)^character = "nobody"' -and (Text A) -match '(?m)^size = 121') 
    Start-Sleep -Milliseconds 800; Check 'it does not complain a second time' ((Box) -eq $none)
    Click $h 922 280 900; Check 'nor is it forgotten with the next choice' ((Text A) -match '(?m)^character = "nobody"' -and (Text A) -match '(?m)^hide_on_full_screen = false'); Stop-Here

    # Closed while the pet asks: what was chosen waits, and so does the window.
    Start-Process "$base\A\pawsomepointer.exe"; [void](Until { (Box) -ne $none }); Start-Process "$base\A\pawsomepointer.exe" '--settings'; [void](Until { (Panel A) -ne $none }); Start-Sleep -Milliseconds 700
    $h = Panel A; Click $h 876 26; Click $h 922 280; Shut $h; Check 'closed meanwhile it goes out of sight' (Until { (Panel A) -eq $none })
    Start-Process "$base\A\pawsomepointer.exe" '--settings'; Check 'and comes back when it is asked for' (Until { (Panel A) -eq $h }); Shut $h; [void][C]::PostMessageW((Box), 0x111, [IntPtr]2, $none)
    Check 'what was chosen arrives all the same' (Until { (Text A) -match '(?m)^hide_on_full_screen = true' }); Check 'and then the window ends' (Until { (Count) -eq 1 }); Stop-Here

    # The same folder by another way.
    [void](New-Item -ItemType Junction "$base\L" -Target "$base\A"); [IO.File]::WriteAllText("$base\A\config.toml", "language = `"english`"`n")
    Start-Process "$base\L\pawsomepointer.exe"; Start-Sleep -Milliseconds 900; Start-Process "$base\A\pawsomepointer.exe" '--settings'; [void](Until { [C]::All('PawsomePointerSettings').Count }); Start-Sleep -Milliseconds 700
    Start-Process "$base\L\pawsomepointer.exe" '--settings'; Start-Sleep -Milliseconds 900; Check 'through a link to its folder it is the same copy' ([C]::All('PawsomePointerSettings').Count -eq 1)
    Click ([C]::All('PawsomePointerSettings')[0]) 876 26; Click ([C]::All('PawsomePointerSettings')[0]) 933 636; Check 'and the window can quit the pet' (Until { (Count) -eq 0 })
} finally {
    foreach ($c in '#32770', 'PawsomePointerSettings', 'PawsomePointer') { foreach ($h in [C]::All($c)) { Shut $h } }
    foreach ($h in @([C]::FindWindowExW($none, $none, 'PawsomePointer', 'PawsomePointer'))) { Shut $h }
    [void](Until { (Count) -eq 0 } 8000); Get-Process pawsomepointer -ErrorAction SilentlyContinue | Where-Object { $_.Path -like "$base\*" } | Stop-Process -Force
    if (Test-Path "$base\L") { [IO.Directory]::Delete("$base\L") }
    for ($i = 0; $i -lt 20 -and (Test-Path $base); $i++) { Remove-Item $base -Recurse -Force -ErrorAction SilentlyContinue; Start-Sleep -Milliseconds 200 }
}
"$bad failed"
