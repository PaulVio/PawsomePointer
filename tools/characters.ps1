# Installs a character while a cat runs, picks it in the menu, changes the file, breaks it and removes it, and looks at the screen.
# Close your own cat first. Works in a characters folder of its own next to the programs, which must not exist yet.
# tools/characters.ps1 [-Dir target\work\release] [-Out out\characters.png]
param([string]$Dir = 'target\work\release', [string]$Out = 'out/characters.png')
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'tell.ps1')
$Dir = (Resolve-Path $Dir).Path; $folder = Join-Path $Dir 'characters'; $cfg = Join-Path $Dir 'config.toml'
if (Test-Path $folder) { throw "$folder exists" }; if (Test-Path $cfg) { throw "$cfg exists" }
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type @'
using System;using System.Runtime.InteropServices;
public static class C { public struct R { public int l, t, r, b; }
  [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern IntPtr FindWindowW(string c,string t);
  [DllImport("user32.dll")] public static extern int GetWindowThreadProcessId(IntPtr h,out int p);
  [DllImport("user32.dll")] public static extern bool PostThreadMessageW(int t,uint m,IntPtr w,IntPtr l);
  [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr h,uint m,IntPtr w,IntPtr l);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr c); }
'@
[void][C]::SetProcessDpiAwarenessContext([IntPtr](-4))
if ([C]::FindWindowW('PawsomePointer', 'PawsomePointer') -ne [IntPtr]::Zero) { throw 'a cat is already running' }
$area = [System.Windows.Forms.Screen]::FromPoint([System.Windows.Forms.Cursor]::Position).Bounds
$form = New-Object System.Windows.Forms.Form
$form.FormBorderStyle = 'None'; $form.StartPosition = 'Manual'; $form.ShowInTaskbar = $false; $form.BackColor = 'White'; $form.TopMost = $true
$form.SetBounds($area.X + 1, $area.Y + 1, $area.Width - 2, $area.Height - 2); $form.Show()
function Rest($ms) { $w = [Diagnostics.Stopwatch]::StartNew(); while ($w.ElapsedMilliseconds -lt $ms) { [System.Windows.Forms.Application]::DoEvents(); Start-Sleep -Milliseconds 15 } }
$pics = @(); $bad = 0
function Look { $r = New-Object C+R; [void][C]::GetWindowRect($h, [ref]$r); $b = New-Object System.Drawing.Bitmap ($r.r - $r.l), ($r.b - $r.t); $g = [System.Drawing.Graphics]::FromImage($b); $g.CopyFromScreen($r.l, $r.t, 0, 0, $b.Size); $g.Dispose(); $script:pics += $b
    $n = @{ red = 0; green = 0 }; for ($y = 0; $y -lt $b.Height; $y += 2) { for ($x = 0; $x -lt $b.Width; $x += 2) { $c = $b.GetPixel($x, $y); if ($c.R -gt $c.G + 70 -and $c.R -gt $c.B + 70) { $n.red++ }; if ($c.G -gt $c.R + 40 -and $c.G -gt $c.B + 40) { $n.green++ } } }; $n }
function Check($what, $ok, $more) { if (-not $ok) { $script:bad++ }; '{0}  {1}  {2}' -f $(if ($ok) { 'ok  ' } else { 'FAIL' }), $what, $more }
function Animal($base) { [IO.File]::WriteAllText("$Dir\draft.toml", "format = 1`nid = `"probe`"`nname = `"Probe`"`n[coat]`nbase = `"$base`"`nbelly = `"$base`"`n[ears]`nshape = `"long`"`n") }
try {
    Not-First $Dir; $p = Start-Process "$Dir\pawsomepointer.exe" -PassThru; [void]$p.Handle; Rest 1500
    $h = [C]::FindWindowW('PawsomePointer', 'PawsomePointer'); $id = 0; $t = [C]::GetWindowThreadProcessId($h, [ref]$id)
    New-Item -ItemType Directory $folder | Out-Null; Animal '#D03030'; $said = & "$Dir\paw-studio.exe" install "$Dir\draft.toml"; $said
    [void][C]::PostThreadMessageW($t, 0x8005, [IntPtr]::Zero, [IntPtr]::Zero); Rest 700; [void][C]::PostMessageW($h, 0x1F, [IntPtr]::Zero, [IntPtr]::Zero); Rest 300   # opening the menu reads the folder
    [void][C]::PostThreadMessageW($t, 0x8003, [IntPtr]1012, [IntPtr]::Zero); Rest 1000
    $n = Look; Check 'installed while it runs, and picked in the menu' ($n.red -gt 300) "red $($n.red)"
    Animal '#30B040'; $said = & "$Dir\paw-studio.exe" install --replace "$Dir\draft.toml"; Rest 2600
    $n = Look; Check 'changes when the file does' ($n.green -gt 300 -and $n.red -lt 100) "green $($n.green)"
    [IO.File]::WriteAllText("$folder\probe.toml", 'nonsense ['); Rest 2600; $n = Look; Check 'keeps its looks when the file breaks' ($n.green -gt 300 -and -not $p.HasExited) "green $($n.green)"
    Animal '#D03030'; Copy-Item "$Dir\draft.toml" "$folder\probe.toml"; Rest 2600; $n = Look; Check 'takes the repaired file' ($n.red -gt 300) "red $($n.red)"
    Remove-Item "$folder\probe.toml"; Rest 2600; Check 'goes on without the file' (-not $p.HasExited)
    [void][C]::PostMessageW($h, 0x10, [IntPtr]::Zero, [IntPtr]::Zero); Check 'quits' ($p.WaitForExit(4000)); Get-Content $cfg -Encoding utf8 | Where-Object { $_ -match '^character' }
} finally { $form.Close(); if ($p -and -not $p.HasExited) { $p.Kill() }; foreach ($f in $cfg, "$Dir\draft.toml", $folder) { if (Test-Path $f) { Remove-Item $f -Recurse } } }
$all = New-Object System.Drawing.Bitmap (200 * $pics.Count), 200; $g = [System.Drawing.Graphics]::FromImage($all)
for ($i = 0; $i -lt $pics.Count; $i++) { $g.DrawImage($pics[$i], $i * 200, 0) }; $g.Dispose(); $all.Save((Join-Path (Get-Location) $Out)); "$bad failed"
