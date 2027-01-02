# Updates a copy of the program for real: looks, fetches, installs and starts again. The new version comes from this computer.
# The program runs in a new folder of its own, and the clicks are sent to its window only. Close your own PawsomePointer first.
# tools/update.ps1 -Build   makes the three programs for it, which trust a throwaway key and look at 127.0.0.1. Then
# tools/update.ps1          runs it all.
param([switch]$Build, [string]$Out = 'out/window/update')
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot; . (Join-Path $PSScriptRoot 'keys.ps1'); $ErrorActionPreference = 'Stop'
$made = "$root\target\update\trial"; $port = 47811; $drive = $null; $ask = 190, 636; $menu = 0x8001
if ($Build) {
    if (Test-Path $made) { Remove-Item $made -Recurse -Force }; [void](New-Item -ItemType Directory $made)
    $env:PAW_TEST_KEYS = New-Key "$made\trial.key"; $env:PAW_TEST_SITE = "http://127.0.0.1:$port"
    Push-Location $root
    try { foreach ($v in 'old', 'bad', 'new') { if ($v -ne 'old') { $env:PAW_TEST_VERSION = '9.9.9' }; $env:PAW_TEST_FAILS = if ($v -eq 'bad') { 'yes' } else { $null }; cargo build --release --workspace --locked --target-dir "$root\target\update"; if ($LASTEXITCODE) { throw 'the build failed' }; $to = "$made\$v"; [void](New-Item -ItemType Directory $to); Copy-Item "$root\target\update\release\pawsomepointer.exe", "$root\target\update\release\paw-studio.exe" $to } }
    finally { Pop-Location; Remove-Item Env:PAW_TEST_* }
    [IO.File]::WriteAllText("$made\new\LICENSE", 'new licence'); return
}
if (-not (Test-Path "$made\new\pawsomepointer.exe")) { throw 'run it with -Build first' }
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System;using System.IO;using System.Net;using System.Net.Sockets;using System.Text;using System.Threading;using System.Runtime.InteropServices;
public static class U { public struct R { public int l, t, r, b; }
  [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern IntPtr FindWindowW(string c,string t);
  [DllImport("user32.dll")] public static extern int GetWindowThreadProcessId(IntPtr h,out int p);
  [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr h,uint m,IntPtr w,IntPtr l);
  [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern int GetDlgItemTextW(IntPtr h, int i, StringBuilder s, int n);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint f);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr c);
  public static string Text(IntPtr h) { var s = new StringBuilder(900); GetDlgItemTextW(h, 65535, s, 900); return s.ToString(); }
  // Gives out the files of a folder the way the web does: the first request for each goes elsewhere. Slowly, if asked to.
  public static volatile int Asked; public static volatile bool Slow; static TcpListener all;
  public static void Serve(string folder, int port) { all = new TcpListener(IPAddress.Loopback, port); all.Start(); var t = new Thread(() => { try { while (true) { using (var c = all.AcceptTcpClient()) try { var s = c.GetStream(); var b = new byte[4096]; int n = s.Read(b, 0, 4096); var path = Encoding.ASCII.GetString(b, 0, n).Split(' ')[1]; Asked++;
      if (!path.StartsWith("/real/")) { var go = Encoding.ASCII.GetBytes("HTTP/1.1 302 Found\r\nLocation: /real" + path + "\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"); s.Write(go, 0, go.Length); continue; }
      var file = Path.Combine(folder, path.Substring(6).Replace('/', '\\')); bool there = File.Exists(file); var body = there ? File.ReadAllBytes(file) : new byte[0];
      var head = Encoding.ASCII.GetBytes("HTTP/1.1 " + (there ? "200 OK" : "404 Not Found") + "\r\nContent-Length: " + body.Length + "\r\nConnection: close\r\n\r\n"); s.Write(head, 0, head.Length);
      for (int i = 0; i < body.Length; i += 262144) { s.Write(body, i, Math.Min(262144, body.Length - i)); if (Slow) Thread.Sleep(80); } } catch (IOException) { } } } catch (SocketException) { } catch (ObjectDisposedException) { } }); t.IsBackground = true; t.Start(); }
  public static void Close() { if (all != null) all.Stop(); } }
'@
[void][U]::SetProcessDpiAwarenessContext([IntPtr](-4)); $none = [IntPtr]::Zero
function Pet { [U]::FindWindowW('PawsomePointer', 'PawsomePointer') }
function Panel { [U]::FindWindowW('PawsomePointerSettings', 'PawsomePointer') }
function Menu { [U]::IsWindowVisible([U]::FindWindowW('#32768', [NullString]::Value)) }
function Box { [U]::FindWindowW('#32770', 'PawsomePointer') }
if ((Pet) -ne $none -or (Panel) -ne $none) { throw 'PawsomePointer is already running' }
$entry = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\PawsomePointer_is1'; if (Test-Path $entry) { throw 'it is installed here: this writes to the same entry in the list of programs' }
# What the installer leaves there.
function List($folder) { [void](New-Item $entry -Force); Set-ItemProperty $entry InstallLocation "$folder\"; Set-ItemProperty $entry DisplayVersion '0.1.0' }
function Listed { (Get-ItemProperty $entry).DisplayVersion }
$bad = 0
function Check($what, $ok, $more) { if (-not $ok) { $script:bad++ }; '{0}  {1}  {2}' -f $(if ($ok) { 'ok  ' } else { 'FAIL' }), $what, $more }
function Until($f, $ms = 5000) { $w = [Diagnostics.Stopwatch]::StartNew(); while ($w.ElapsedMilliseconds -lt $ms) { if (& $f) { return $true }; Start-Sleep -Milliseconds 15 }; $false }
function Click($x, $y, $ms = 300) { $h = Panel; $r = New-Object U+R; [void][U]::GetWindowRect($h, [ref]$r); $z = ($r.r - $r.l) / 1000; $at = [IntPtr]([int]($x * $z) -bor ([int]($y * $z) -shl 16)); foreach ($m in 0x200, 0x201, 0x202) { [void][U]::PostMessageW($h, $m, [IntPtr][int]($m -eq 0x201), $at) }; Start-Sleep -Milliseconds $ms }
function Snap($name) { $h = Panel; $r = New-Object U+R; [void][U]::GetWindowRect($h, [ref]$r); $b = New-Object System.Drawing.Bitmap ($r.r - $r.l), ($r.b - $r.t); $g = [System.Drawing.Graphics]::FromImage($b); $dc = $g.GetHdc(); [void][U]::PrintWindow($h, $dc, 2); $g.ReleaseHdc($dc); $g.Dispose(); $b.Save([IO.Path]::GetFullPath("$Out/$name.png")); $b.Dispose() }
function Answer { if (-not (Until { (Box) -ne $none } 25000)) { return '' }; Start-Sleep -Milliseconds 200; $b = Box; $t = [U]::Text($b); [void][U]::PostMessageW($b, 0x111, [IntPtr]2, $none); [void](Until { (Box) -eq $none }); $t -replace '\s+', ' ' }
function Ours { @(Get-CimInstance Win32_Process -Filter "Name='pawsomepointer.exe'" | Where-Object { $_.ExecutablePath -like "$base\*" }) }
function Sum($f) { (Get-FileHash $f -Algorithm SHA256).Hash }
function Ready { (Panel) -ne $none -and [U]::IsWindowVisible((Panel)) }
# Puts a version up for the program to find. `exe`: what it has as its program.
function Offer($from) { foreach ($d in 'latest\download', 'download\v9.9.9') { [void](New-Item -ItemType Directory -Force "$web\$d") }; New-Update '9.9.9' $from "$web\download\v9.9.9" "$made\trial.key"; Move-Item "$web\download\v9.9.9\update.txt" "$web\latest\download\update.txt" -Force }
# Opens the page and presses the button: once to look, and once more to install.
function Go { Start-Sleep -Milliseconds 600; Click 876 26; Click @ask 900; Click @ask }
# Everything of the user's, as one word.
function Mine { (Get-ChildItem "$dir\characters" | Sort-Object Name | ForEach-Object { "$($_.Name) $(Sum $_.FullName)" }) -join '|' }
$base = Join-Path ([IO.Path]::GetFullPath($env:TEMP)) "paw-update-$PID"; $dir = "$base\My $([char]0x0E41)$([char]0x0E21)$([char]0x0E27)\PawsomePointer"; $web = "$base\web"; $exe = "$dir\pawsomepointer.exe"; $cfg = "$dir\config.toml"
$old = Sum "$made\old\pawsomepointer.exe"; $new = Sum "$made\new\pawsomepointer.exe"
try {
    foreach ($d in $dir, $web, "$dir\characters", $Out) { [void](New-Item -ItemType Directory -Force $d) }
    Copy-Item "$made\old\*" $dir; Copy-Item "$root\compat\0.1.0\characters\rolled-1.toml" "$dir\characters\mine-1.toml"; Copy-Item "$root\compat\0.1.0\characters\rolled-2.toml" "$dir\characters\mine-2.toml"
    [IO.File]::WriteAllText($cfg, "size = 150`npointer = `"dot`"`nlanguage = `"english`"`n"); $mine = Mine
    List $dir; [U]::Serve($web, $port)
    Start-Process $exe -WorkingDirectory $env:windir; [void](Until { (Pet) -ne $none }); Start-Process $exe; if (-not (Until { Ready })) { throw 'no window' }; Start-Sleep -Milliseconds 600
    Check 'nothing is asked of the network before somebody presses the button' ([U]::Asked -eq 0); Click 876 26
    Click @ask; $t = Answer; Check 'nothing there: it says so' ($t -match '404') $t

    Offer "$made\new"; $list = "$web\latest\download\update.txt"; $good = [IO.File]::ReadAllText($list)
    [IO.File]::WriteAllText($list, $good.Replace('9.9.9', '9.9.8')); Click @ask; $t = Answer; Check 'a list that was changed is refused' ($t -match 'not genuine') $t; [IO.File]::WriteAllText($list, $good)
    Click @ask 900; Snap 'found'
    $blob = "$web\download\v9.9.9\update.bin"; $b = [IO.File]::ReadAllBytes($blob); $b[500000] = $b[500000] -bxor 1; [IO.File]::WriteAllBytes($blob, $b)
    Click @ask; $t = Answer; Check 'a program that was changed is refused' ($t -match 'not genuine' -and (Sum $exe) -eq $old) $t

    # One that does not start here: some other program that knows nothing of --check.
    $fake = "$base\fake"; [void](New-Item -ItemType Directory $fake); Copy-Item "$env:windir\System32\where.exe" "$fake\pawsomepointer.exe"; Offer $fake
    Click @ask 900; Click @ask; $t = Answer; Check 'one that does not start here is not installed' ($t -match 'does not start' -and (Sum $exe) -eq $old -and (Pet) -ne $none) $t

    # Somebody holds one of the files: nothing is changed, and the old one comes back.
    Offer "$made\new"; $held = [IO.File]::Open("$dir\paw-studio.exe", 'Open', 'Read', 'Read'); Click @ask 900; Click @ask; $t = Answer; $held.Close()
    Check 'if a file cannot be changed the old version goes on' ($t -match 'still the old version' -and (Sum $exe) -eq $old -and (Until { (Pet) -ne $none })) $t; Check 'Windows still lists the old one' ((Listed) -eq '0.1.0')
    Check 'and nothing is left lying about' (-not (Get-ChildItem $dir | Where-Object { $_.Name -match '\.(old|new)$' })) ((Get-ChildItem $dir).Name -join ' ')

    # One that starts here, and fails when it should stay.
    Offer "$made\bad"; Start-Process $exe; [void](Until { Ready }); Go; $t = Answer
    Check 'one that fails later on goes again, and the old one is back' ($t -match 'does not start' -and (Sum $exe) -eq $old -and (Until { (Pet) -ne $none }) -and (Panel) -eq $none) $t
    Check 'and so are its files' ((Sum "$dir\paw-studio.exe") -eq (Sum "$made\old\paw-studio.exe") -and -not (Get-ChildItem $dir | Where-Object { $_.Name -match '\.(old|new)$' }))

    # The menu of the pet is open, so it cannot end. It must not do so later either.
    Offer "$made\new"; Start-Process $exe; [void](Until { Ready }); Start-Sleep -Milliseconds 800 # coming to the front the window closes a menu
    [void][U]::PostMessageW((Pet), $menu, $none, [IntPtr]0x205); $open = Until { Menu }; Go; $pressed = Menu; $w = [Diagnostics.Stopwatch]::StartNew(); while ($w.ElapsedMilliseconds -lt 9000 -and (Menu)) { Start-Sleep -Milliseconds 50 }; $closed = $w.Elapsed.TotalSeconds; $t = Answer
    # Any click of the mouse closes a menu, and then there is nothing to test.
    Check 'a pet that is busy is not replaced' ($t -match 'still waiting' -and (Sum $exe) -eq $old) "$t (the menu was open: $open, when the button was pressed: $pressed, and for $('{0:N1}' -f $closed) s of 9)"
    [void][U]::PostMessageW((Pet), 0x1F, $none, $none); Start-Sleep -Milliseconds 1500; Check 'and stays when it is free again' ((Pet) -ne $none -and (Ready)); [void][U]::PostMessageW((Panel), 0x10, $none, $none); [void](Until { (Panel) -eq $none })

    Start-Process $exe; [void](Until { Ready }); Start-Sleep -Milliseconds 600; $before = Ours; Click 876 26; [U]::Slow = $true
    Click @ask 900; $w = [Diagnostics.Stopwatch]::StartNew(); Click @ask 700; Snap 'loading'
    Check 'the pet stays while the files are fetched' ((Pet) -ne $none)
    $done = Until { (Ready) -and (Ours).Count -and (Sum $exe) -eq $new -and -not ($before.ProcessId -contains $(if ((Pet) -ne $none) { $i = 0; [void][U]::GetWindowThreadProcessId((Pet), [ref]$i); $i } else { $before[0].ProcessId })) } 40000
    Check 'the new version is there, with its window and the pet' $done ('{0:N1} s' -f $w.Elapsed.TotalSeconds); Start-Sleep -Milliseconds 800; Snap 'updated'
    Check 'the other files are new as well' ((Sum "$dir\paw-studio.exe") -eq (Sum "$made\new\paw-studio.exe") -and [IO.File]::ReadAllText("$dir\LICENSE") -eq 'new licence')
    Check 'the animals are untouched' ((Mine) -eq $mine); $c = [IO.File]::ReadAllText($cfg); Check 'so are the settings' ($c -match '(?m)^size = 150' -and $c -match '(?m)^pointer = "dot"')
    Check 'it cleans up after itself' (Until { -not (Test-Path "$dir\.update") -and -not (Get-ChildItem $dir | Where-Object { $_.Name -match '\.(old|new)$' }) } 25000) ((Get-ChildItem $dir -Force).Name -join ' ')
    # It writes that when it has watched long enough, just before it cleans up.
    Check 'Windows lists the new version' ((Listed) -eq '9.9.9') (Listed)
    $all = Ours; Check 'all that runs is the new one' (@($all | Where-Object { $before.ProcessId -contains $_.ProcessId }).Count -eq 0) "$($all.Count) processes"

    # As if the power had failed while it was watching.
    [void][U]::PostMessageW((Panel), 0x10, $none, $none); [void](Until { (Panel) -eq $none }); [void](New-Item -ItemType Directory -Force "$dir\.update"); Copy-Item $list "$dir\.update"; [IO.File]::WriteAllText("$dir\pawsomepointer.exe.old", 'x')
    Start-Process $exe; Check 'what was left from an update that was cut off goes' (Until { -not (Test-Path "$dir\.update") -and -not (Test-Path "$dir\pawsomepointer.exe.old") } 8000)

    # Once more without a pet.
    [void][U]::PostMessageW((Panel), 0x10, $none, $none); [void][U]::PostMessageW((Pet), 0x10, $none, $none); [void](Until { (Ours).Count -eq 0 } 8000)
    [void](Until { -not (Test-Path "$dir\.update") } 8000); Copy-Item "$made\old\pawsomepointer.exe" $exe -Force; [U]::Slow = $false; List "$base\elsewhere"; Start-Process $exe '--settings'; [void](Until { Ready }); Go
    Check 'without a pet it comes back without one' ((Until { (Sum $exe) -eq $new -and (Ready) } 30000) -and (Pet) -eq $none); $over = Until { -not (Test-Path "$dir\.update") } 25000; Check 'a copy that was installed elsewhere keeps its version in the list' ($over -and (Listed) -eq '0.1.0')

    # As on a stick: the folder is a whole drive.
    [void][U]::PostMessageW((Panel), 0x10, $none, $none); [void](Until { (Ours).Count -eq 0 } 12000); Copy-Item "$made\old\pawsomepointer.exe" $exe -Force
    $drive = 'T', 'U', 'V', 'W' | Where-Object { -not (Test-Path "${_}:\") } | Select-Object -First 1; subst "${drive}:" $dir
    Start-Process "${drive}:\pawsomepointer.exe"; [void](Until { (Pet) -ne $none }); Start-Process "${drive}:\pawsomepointer.exe"; [void](Until { Ready }); $i = 0; [void][U]::GetWindowThreadProcessId((Pet), [ref]$i); Go
    Check 'it works on a drive of its own' (Until { $j = 0; [void][U]::GetWindowThreadProcessId((Pet), [ref]$j); (Sum $exe) -eq $new -and (Ready) -and $j -and $j -ne $i } 30000)
} finally {
    [U]::Close(); Remove-Item $entry -ErrorAction SilentlyContinue; foreach ($w in (Box), (Panel), (Pet)) { if ($w -ne $none) { [void][U]::PostMessageW($w, 0x10, $none, $none) } }
    [void](Until { (Ours).Count -eq 0 } 12000); Ours | ForEach-Object { Stop-Process -Id $_.ProcessId -Force }
    if ($drive) { subst "${drive}:" /d }
    for ($i = 0; $i -lt 20 -and (Test-Path $base); $i++) { Remove-Item $base -Recurse -Force -ErrorAction SilentlyContinue; Start-Sleep -Milliseconds 200 }
}
"$bad failed"
