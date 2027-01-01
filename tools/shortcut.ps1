# Presses the shortcut of the menu on a cat that really runs, also while another program has it.
# Close your own cat first.
# tools/shortcut.ps1 [-Exe target\work\release\pawsomepointer.exe]
param([string]$Exe = 'target\work\release\pawsomepointer.exe')
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'tell.ps1')
$Dir = Join-Path ([IO.Path]::GetFullPath($env:TEMP)) "paw-shortcut-$PID"; $cfg = "$Dir\config.toml"
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type @'
using System;using System.Text;using System.Runtime.InteropServices;
public static class M { public struct R { public int l, t, r, b; } [StructLayout(LayoutKind.Sequential)] struct Info { public int icon; public int x, y; public IntPtr mask, color; }
  [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern IntPtr FindWindowW(string c,string t);
  [DllImport("user32.dll")] public static extern int GetWindowThreadProcessId(IntPtr h,out int p);
  [DllImport("user32.dll")] public static extern bool PostThreadMessageW(int t,uint m,IntPtr w,IntPtr l);
  [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr h,uint m,IntPtr w,IntPtr l);
  [DllImport("user32.dll")] public static extern IntPtr SendMessageW(IntPtr h,uint m,IntPtr w,IntPtr l);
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
  [DllImport("user32.dll")] public static extern bool RegisterHotKey(IntPtr h, int id, uint mods, uint key);
  [DllImport("user32.dll")] public static extern bool UnregisterHotKey(IntPtr h, int id);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern void mouse_event(uint f, int x, int y, int d, IntPtr e);
  [DllImport("user32.dll")] public static extern bool SystemParametersInfoW(uint a, uint n, IntPtr p, uint f);
  [DllImport("user32.dll")] static extern void keybd_event(byte key, byte scan, uint flags, IntPtr more);
  public static void Press(byte key) { byte[] all = { 0x11, 0x12, 0x10, key }; foreach (var k in all) keybd_event(k, 0, 0, IntPtr.Zero); System.Threading.Thread.Sleep(40); Array.Reverse(all); foreach (var k in all) keybd_event(k, 0, 2, IntPtr.Zero); }
  public static string Read(IntPtr w) { return List(SendMessageW(w, 0x1E1, IntPtr.Zero, IntPtr.Zero), ""); } }
'@
[void][M]::SetProcessDpiAwarenessContext([IntPtr](-4))
if ([M]::FindWindowW('PawsomePointer', 'PawsomePointer') -ne [IntPtr]::Zero) { throw 'a cat is already running' }
$form = New-Object System.Windows.Forms.Form; $area = [System.Windows.Forms.Screen]::FromPoint([System.Windows.Forms.Cursor]::Position).Bounds
$form.FormBorderStyle = 'None'; $form.StartPosition = 'Manual'; $form.ShowInTaskbar = $false; $form.BackColor = 'White'; $form.TopMost = $true
$form.SetBounds($area.X + 1, $area.Y + 1, $area.Width - 2, $area.Height - 2); $form.Show(); $form.Activate()
[System.Windows.Forms.Cursor]::Position = New-Object System.Drawing.Point ($area.X + 400), ($area.Y + 400)
function Rest($ms) { $w = [Diagnostics.Stopwatch]::StartNew(); while ($w.ElapsedMilliseconds -lt $ms) { [System.Windows.Forms.Application]::DoEvents(); Start-Sleep -Milliseconds 15 } }
$bad = 0
function Check($what, $ok, $more) { if (-not $ok) { $script:bad++ }; '{0}  {1}  {2}' -f $(if ($ok) { 'ok  ' } else { 'FAIL' }), $what, $more }
function Shown { [M]::FindWindowW('#32768', $null) -ne [IntPtr]::Zero }
function Press($key) { [M]::Press([byte][char]$key); Rest 600 }
function Start-Cat { $script:p = Start-Process "$Dir\pawsomepointer.exe" -WorkingDirectory $env:windir -PassThru; [void]$p.Handle; Rest 1500; $script:h = [M]::FindWindowW('PawsomePointer', 'PawsomePointer'); $id = 0; $script:t = [M]::GetWindowThreadProcessId($h, [ref]$id); $form.Activate(); Rest 200 }
function Stop-Cat { [void][M]::PostMessageW($h, 0x10, [IntPtr]::Zero, [IntPtr]::Zero); if (-not $p.WaitForExit(5000)) { $p.Kill() } }
function Pick($n) { [void][M]::PostThreadMessageW($t, 0x8003, [IntPtr]$n, [IntPtr]::Zero); Rest 600 }
function Have($what) { Tell $cfg $what; Rest 600 }
function Close-Menu { [void][M]::PostMessageW($h, 0x1F, [IntPtr]::Zero, [IntPtr]::Zero); Rest 400 }
$all = 0x4007   # Ctrl, Alt, Shift, and no repeating
try {
    New-Item -ItemType Directory $Dir | Out-Null; Copy-Item $Exe "$Dir\pawsomepointer.exe"; Not-First $Dir
    foreach ($k in 'P', 'M', 'K', 'J') { if ([M]::RegisterHotKey([IntPtr]::Zero, 9, $all, [byte][char]$k)) { [void][M]::UnregisterHotKey([IntPtr]::Zero, 9) } else { throw "some program here has Ctrl+Alt+Shift+$k already" } }
    Start-Cat; $before = [M]::GetForegroundWindow()
    Press P; Check 'the keys open the menu' (Shown); $s = [M]::Read([M]::FindWindowW('#32768', $null)); Check 'the short one' (@($s -split "`n" | Where-Object { $_ -match '^(  |\* |- )\S' }).Count -eq 5) (($s -split "`n" | Where-Object { $_ -match '^(  |\* |- )\S' }) -join ' |')
    Press P; Check 'and close it again' (-not (Shown)); Check 'the program in front gets the keyboard back' ([M]::GetForegroundWindow() -eq $before)
    $other = New-Object System.Windows.Forms.Form; $other.FormBorderStyle = 'None'; $other.StartPosition = 'Manual'; $other.ShowInTaskbar = $false; $other.BackColor = 'LightGray'; $other.TopMost = $true
    $other.SetBounds($area.X + 100, $area.Y + 100, 150, 150); $other.Show($form); $form.Activate(); Rest 300; $at = [System.Windows.Forms.Cursor]::Position
    Press P; $open = Shown; [System.Windows.Forms.Cursor]::Position = New-Object System.Drawing.Point ($area.X + 150), ($area.Y + 150); Rest 100
    [M]::mouse_event(2, 0, 0, 0, [IntPtr]::Zero); [M]::mouse_event(4, 0, 0, 0, [IntPtr]::Zero); Rest 700
    Check 'a click on another window closes it, and that window keeps the keyboard' ($open -and -not (Shown) -and [M]::GetForegroundWindow() -eq $other.Handle)
    foreach ($rests in $false, $true) {
        if ($rests) { Pick 4 }
        $form.Activate(); [System.Windows.Forms.Cursor]::Position = $at; Rest 300; [void][M]::PostThreadMessageW($t, 0x8005, [IntPtr]::Zero, [IntPtr]::Zero); Rest 600   # not asked for by the user, as far as Windows knows
        $open = (Shown) -and [M]::GetForegroundWindow() -ne $h; [System.Windows.Forms.Cursor]::Position = New-Object System.Drawing.Point ($area.X + 150), ($area.Y + 150); Rest 100
        [M]::mouse_event(2, 0, 0, 0, [IntPtr]::Zero); [M]::mouse_event(4, 0, 0, 0, [IntPtr]::Zero); Rest 700
        Check "also when Windows did not let the menu come to the front$(if ($rests) { ', and while the cat rests' })" ($open -and -not (Shown)); if (Shown) { Close-Menu }
        if ($rests) { $p.Refresh(); $c0 = $p.TotalProcessorTime; Rest 500; $p.Refresh(); $used = ($p.TotalProcessorTime - $c0).TotalMilliseconds; Check 'and it rests on after that' ($used -lt 50) "$used ms of CPU in 500 ms"; Pick 4 }
    }
    $other.Close(); [System.Windows.Forms.Cursor]::Position = $at; $form.Activate(); Rest 300
    Have @{ pointer = '"paw"' }; $paw = [M]::Pointer(); Press P; $open = Shown; [void][M]::SystemParametersInfoW(0x57, 0, [IntPtr]::Zero, 0); [void][M]::SendMessageW($h, 0x1A, [IntPtr]0x57, [IntPtr]::Zero); Rest 300; $lost = [M]::Pointer(); Press P; Rest 300
    Check 'pointers loaded anew while the menu is open: the paw comes back after it' ($open -and $paw -eq 'paw' -and [M]::Pointer() -eq 'paw') "$paw, $lost, $([M]::Pointer())"; Have @{ pointer = '"arrow"' }
    Pick 4; Press P; Check 'also while the cat is hidden or resting' (Shown); Press P; Pick 4
    Have @{ menu_key = '"ctrl+alt+shift+k"' }; Press P; Check 'the old ones no longer do' (-not (Shown)); Press K; Check 'other keys can be chosen' (Shown); Press K
    Check 'and are kept' ([IO.File]::ReadAllText($cfg) -match 'menu_key = "ctrl\+alt\+shift\+k"')
    Have @{ menu_key = '"off"' }; Press K; Check 'or none at all' (-not (Shown)); Have @{ menu_key = '"ctrl+alt+shift+p"' }; Stop-Cat
    [void][M]::RegisterHotKey([IntPtr]::Zero, 9, $all, 0x50)   # now this script is another program that has them
    Start-Cat; Press P; Check 'taken by another program: those do nothing' (-not (Shown))
    Press M; Check 'and spare ones work' (Shown); Press M
    Check 'the choice itself stays' ([IO.File]::ReadAllText($cfg) -match 'menu_key = "ctrl\+alt\+shift\+p"')
    [void][M]::UnregisterHotKey([IntPtr]::Zero, 9); Press M; Press M; Rest 600; if (Shown) { Close-Menu }
    Press P; Check 'free again: the chosen ones come back' (Shown); Press P
    $c = $p.TotalProcessorTime; Check 'still running' (-not $p.HasExited) "$([int]$c.TotalMilliseconds) ms of CPU in all"
} finally { if ($p -and -not $p.HasExited) { Stop-Cat }; $form.Close(); Rest 300; if (Test-Path $Dir) { Remove-Item -Recurse -Force $Dir } }
"$bad failed"; exit $bad
