# Reads the menu of a cat that really runs, in both languages, and rolls and keeps characters through it.
# The program runs as on another computer: nothing but the exe, in a new folder far from the project.
# Close your own cat first.
# tools/menu.ps1 [-Exe target\work\release\pawsomepointer.exe] [-Out out\menu.png]
param([string]$Exe = 'target\work\release\pawsomepointer.exe', [string]$Out = 'out/menu.png')
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'tell.ps1')
$base = Join-Path ([IO.Path]::GetFullPath($env:TEMP)) "paw-menu-$PID"
$Dir = "$base\My $([char]0x0E41)$([char]0x0E21)$([char]0x0E27)\PawsomePointer"; $folder = "$Dir\characters"; $cfg = "$Dir\config.toml"   # a space and Thai letters
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type @'
using System;using System.Text;using System.Runtime.InteropServices;
public static class M { public struct R { public int l, t, r, b; } [StructLayout(LayoutKind.Sequential)] struct Info { public int icon; public int x, y; public IntPtr mask, color; }
  [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern IntPtr FindWindowW(string c,string t);
  [DllImport("user32.dll")] public static extern int GetWindowThreadProcessId(IntPtr h,out int p);
  [DllImport("user32.dll")] public static extern bool PostThreadMessageW(int t,uint m,IntPtr w,IntPtr l);
  [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr h,uint m,IntPtr w,IntPtr l);
  [DllImport("user32.dll")] static extern IntPtr SendMessageW(IntPtr h,uint m,IntPtr w,IntPtr l);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr c);
  [DllImport("user32.dll")] static extern int GetMenuItemCount(IntPtr m);
  [DllImport("user32.dll")] static extern IntPtr GetSubMenu(IntPtr m, int i);
  [DllImport("user32.dll")] static extern int GetMenuState(IntPtr m, int i, int f);
  [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern int GetMenuStringW(IntPtr m, int i, StringBuilder s, int n, int f);
  [DllImport("user32.dll")] static extern IntPtr LoadCursorW(IntPtr m, IntPtr n);
  [DllImport("user32.dll")] static extern bool GetIconInfo(IntPtr i, out Info o);
  public static string Pointer() { Info i; GetIconInfo(LoadCursorW(IntPtr.Zero, (IntPtr)32512), out i); return i.x >= 16 ? "dot" : i.x >= 8 ? "paw" : "arrow"; }
  static string List(IntPtr m, string indent) { var all = ""; for (int i = 0; i < GetMenuItemCount(m); i++) { var s = new StringBuilder(200); GetMenuStringW(m, i, s, 200, 0x400); if (s.Length == 0) continue; var sub = GetSubMenu(m, i); all += indent + ((GetMenuState(m, i, 0x400) & 3) != 0 ? "- " : sub == IntPtr.Zero && (GetMenuState(m, i, 0x400) & 8) != 0 ? "* " : "  ") + s + "\n"; if (sub != IntPtr.Zero) all += List(sub, indent + "    "); } return all; }
  [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern int GetDlgItemTextW(IntPtr h, int i, StringBuilder s, int n);
  public static string Text(IntPtr h) { var s = new StringBuilder(600); GetDlgItemTextW(h, 65535, s, 600); return s.ToString(); }
  public static string Read(IntPtr w) { return List(SendMessageW(w, 0x1E1, IntPtr.Zero, IntPtr.Zero), ""); } }
'@
[void][M]::SetProcessDpiAwarenessContext([IntPtr](-4))
if ([M]::FindWindowW('PawsomePointer', 'PawsomePointer') -ne [IntPtr]::Zero) { throw 'a cat is already running' }
$form = New-Object System.Windows.Forms.Form; $area = [System.Windows.Forms.Screen]::FromPoint([System.Windows.Forms.Cursor]::Position).Bounds
$form.FormBorderStyle = 'None'; $form.StartPosition = 'Manual'; $form.ShowInTaskbar = $false; $form.BackColor = 'White'; $form.TopMost = $true
$form.SetBounds($area.X + 1, $area.Y + 1, $area.Width - 2, $area.Height - 2); $form.Show()
function Rest($ms) { $w = [Diagnostics.Stopwatch]::StartNew(); while ($w.ElapsedMilliseconds -lt $ms) { [System.Windows.Forms.Application]::DoEvents(); Start-Sleep -Milliseconds 15 } }
$pics = @(); $bad = 0
function Snap($w) { $r = New-Object M+R; [void][M]::GetWindowRect($w, [ref]$r); $b = New-Object System.Drawing.Bitmap ($r.r - $r.l), ($r.b - $r.t); $g = [System.Drawing.Graphics]::FromImage($b); $g.CopyFromScreen($r.l, $r.t, 0, 0, $b.Size); $g.Dispose(); $script:pics += $b }
function Check($what, $ok, $more) { if (-not $ok) { $script:bad++ }; '{0}  {1}  {2}' -f $(if ($ok) { 'ok  ' } else { 'FAIL' }), $what, $more }
function Pick($n, $ms = 900) { [void][M]::PostThreadMessageW($t, 0x8003, [IntPtr]$n, [IntPtr]::Zero); Rest $ms }
function Have($what, $ms = 900) { Tell $cfg $what; Rest $ms }
function Menu { [void][M]::PostThreadMessageW($t, 0x8005, [IntPtr]::Zero, [IntPtr]::Zero); Rest 700; $w = [M]::FindWindowW('#32768', $null); $s = [M]::Read($w); Snap $w; [void][M]::PostMessageW($h, 0x1F, [IntPtr]::Zero, [IntPtr]::Zero); Rest 400; $s }
function Dialog { [M]::FindWindowW('#32770', 'PawsomePointer') }
function Answer($d, $button) { [void][M]::PostMessageW($d, 0x111, [IntPtr]$button, [IntPtr]::Zero); Rest 900 }
function Text($f) { [IO.File]::ReadAllText("$folder\$f") }
$thai = '[\u0E00-\u0E7F]'
try {
    New-Item -ItemType Directory $Dir, "$base\characters" | Out-Null; Copy-Item $Exe "$Dir\pawsomepointer.exe"
    [IO.File]::WriteAllText("$base\characters\stranger.toml", "format = 1`nid = `"stranger`"`nname = `"Stranger`"`n")   # not ours
    $p = Start-Process "$Dir\pawsomepointer.exe" -WorkingDirectory $env:windir -PassThru; [void]$p.Handle; Rest 1500; Check 'the first start opens the window' ([Note]::ClosePanel()); Rest 500
    $h = [M]::FindWindowW('PawsomePointer', 'PawsomePointer'); $id = 0; $t = [M]::GetWindowThreadProcessId($h, [ref]$id)
    function Is-Thai($m) { @($m -split "`n" | Where-Object { $_ -match $thai }).Count -gt 12 }
    $m = Menu; Check 'starts in the language of Windows' ((Is-Thai $m) -eq (((Get-UICulture).LCID -band 0x3ff) -eq 0x1e)) (Get-UICulture).Name
    Have @{ language = '"thai"' }; $m = Menu; $m; Check 'can be Thai' (Is-Thai $m)
    Check 'all twelve are inside the exe, and nobody else' (@(($m -split '\n')[2..13] | Where-Object { $_ -match '^    ' }).Count -eq 12 -and $m -notmatch 'Stranger')
    Check 'it is short' (@($m -split '\n' | Where-Object { $_ -match '^(  |\* |- )\S' }).Count -eq 5)
    Have @{ language = '"english"' }; $m = Menu; $m
    $left = @($m -split "`n" | Where-Object { $_ -match $thai }); Check 'all English' ($left.Count -eq 0) ($left -join ' |')
    foreach ($n in 1..4) { Pick 9; Snap $h; if ($n -gt 1) { Check "roll $n is another one" ((Text random.toml) -ne $was) }; $was = Text random.toml }
    Pick 10; Check 'kept under a name of its own' ((Text mine-1.toml) -match 'id = "mine-1"' -and [IO.File]::ReadAllText($cfg) -match 'character = "mine-1"')
    $kept = Text mine-1.toml; Pick 9; Check 'and not touched by the next roll' ((Text mine-1.toml) -eq $kept -and (Text random.toml) -ne $was)
    $m = Menu; Check 'both are in the menu' ($m -match '\* .* \(random\)' -and $m -match 'Keep this random one')
    # Far more animals than fit below each other: the list of them must stay on the screen, with every one in it.
    foreach ($n in 2..120) { [IO.File]::WriteAllText("$folder\mine-$n.toml", ($kept.Replace('"mine-1"', "`"mine-$n`"") -replace '(?m)^name_en = .*$', "name_en = `"Kept $n`"")) }
    [void][M]::PostThreadMessageW($t, 0x8005, [IntPtr]::Zero, [IntPtr]::Zero); Rest 700
    foreach ($key in 0x28, 0x28, 0x27) { [void][M]::PostMessageW($h, 0x100, [IntPtr]$key, [IntPtr]::Zero); Rest 500 }   # down twice, right: opens the list
    $w = [M]::FindWindowW('#32768', $null); $s = [M]::Read($w); $q = New-Object M+R; [void][M]::GetWindowRect($w, [ref]$q); Snap $w
    $where = [System.Windows.Forms.Screen]::FromPoint((New-Object System.Drawing.Point $q.l, $q.t)).Bounds
    [void][M]::PostMessageW($h, 0x1F, [IntPtr]::Zero, [IntPtr]::Zero); Rest 400
    Check 'all of 120 kept ones are listed' ([regex]::Matches($s, 'Kept ').Count -eq 119) "$([regex]::Matches($s, 'Kept ').Count) of 119"
    Check 'in the order they were kept' ($s -match '(?s)Kept 2\n.*Kept 10\n')
    Check 'and need no scrolling' (($q.b - $q.t) -lt $where.Height * 0.75 -and ($q.r - $q.l) -lt $where.Width * 0.75) "$($q.r - $q.l) x $($q.b - $q.t) on $($where.Width) x $($where.Height)"
    Pick 1131; Check 'the last one can be picked' ([IO.File]::ReadAllText($cfg) -match 'character = "mine-120"')
    [void](icacls $folder /deny "$($env:USERNAME):(WD,AD)"); Pick 9 600; $d = Dialog; $said = [M]::Text($d); Answer $d 2; [void](icacls $folder /remove:d $env:USERNAME)
    Check 'says so when it may not write' ($said -match 'another folder' -and -not $p.HasExited) ($said -replace '\s+', ' ')
    Have @{ pointer = '"paw"' }; Check 'paw' ([M]::Pointer() -eq 'paw'); Have @{ pointer = '"dot"' }; Check 'dot' ([M]::Pointer() -eq 'dot'); Have @{ pointer = '"paw"' }; Have @{ pointer = '"arrow"' }; Check 'arrow' ([M]::Pointer() -eq 'arrow'); Have @{ pointer = '"paw"' }
    [void][M]::PostMessageW($h, 0x10, [IntPtr]::Zero, [IntPtr]::Zero); Check 'quits' ($p.WaitForExit(4000)); Rest 700; Check 'and gives the arrow back' ([M]::Pointer() -eq 'arrow')
    $c = [IO.File]::ReadAllText($cfg); Check 'remembers' ($c -match 'pointer = "paw"' -and $c -match 'language = "english"' -and $c -match 'character = "mine-120"')
    Check 'everything is in its own folder' (@(Get-ChildItem $Dir | ForEach-Object Name) -join ' ' -eq 'characters config.toml pawsomepointer.exe' -and @(Get-ChildItem "$base\characters").Count -eq 1)
} finally { $form.Close(); if ($p -and -not $p.HasExited) { $p.Kill() }; Start-Sleep 1; if (Test-Path $base) { Remove-Item -LiteralPath $base -Recurse -Force } }
$w = 0; $tall = 1; foreach ($q in $pics) { $w += $q.Width + 10; $tall = [Math]::Max($tall, $q.Height) }
$all = New-Object System.Drawing.Bitmap $w, $tall; $g = [System.Drawing.Graphics]::FromImage($all); $g.Clear([System.Drawing.Color]::Gray); $x = 0
foreach ($q in $pics) { $g.DrawImage($q, $x, 0); $x += $q.Width + 10 }; $g.Dispose(); $all.Save((Join-Path (Get-Location) $Out)); "$bad failed"
