# Installs for real, into the folder where it goes at everybody's: new, over a copy that runs, an older one over a newer one, and away again.
# It needs the programs of tools/update.ps1 -Build, and Inno Setup 7. Close your own PawsomePointer first. Stops if it is installed here already.
# tools/installer.ps1 [-Out out\window\installer]
param([string]$Out = 'out/window/installer')
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot; $made = "$root\target\update\trial"; Push-Location $root
Add-Type @'
using System;using System.Runtime.InteropServices;
public static class S {
  [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern IntPtr FindWindowW(string c,string t);
  [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr h,uint m,IntPtr w,IntPtr l);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h); }
'@
$none = [IntPtr]::Zero; $any = [NullString]::Value; $bad = 0
function Pet { [S]::FindWindowW('PawsomePointer', 'PawsomePointer') }
function Panel { [S]::FindWindowW('PawsomePointerSettings', 'PawsomePointer') }
function Menu { [S]::IsWindowVisible([S]::FindWindowW('#32768', $any)) }
function Check($what, $ok, $more) { if (-not $ok) { $script:bad++ }; '{0}  {1}  {2}' -f $(if ($ok) { 'ok  ' } else { 'FAIL' }), $what, $more }
function Until($f, $ms = 8000) { $w = [Diagnostics.Stopwatch]::StartNew(); while ($w.ElapsedMilliseconds -lt $ms) { if (& $f) { return $true }; Start-Sleep -Milliseconds 30 }; $false }
function Sum($f) { (Get-FileHash $f -Algorithm SHA256).Hash }
$entry = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\PawsomePointer_is1'; $run = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$dir = "$env:LOCALAPPDATA\Programs\PawsomePointer"; $exe = "$dir\pawsomepointer.exe"; $link = "$([Environment]::GetFolderPath('Programs'))\PawsomePointer.lnk"
function Entry($name) { (Get-ItemProperty $entry -ErrorAction SilentlyContinue).$name }
function Starts { (Get-ItemProperty $run -ErrorAction SilentlyContinue).PawsomePointer }
function Count { @(Get-Process pawsomepointer -ErrorAction SilentlyContinue).Count }
function Version { (Get-Item $exe).VersionInfo.FileVersion }
function Install($v) { (Start-Process "$box\PawsomePointer-Setup-$v.exe" '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /LANG=en' -Wait -PassThru).ExitCode }
# The one who removes goes on from a copy of itself, and is done when the entry has gone.
function Remove($how) { Start-Process "$dir\unins000.exe" $how }
function Gone { Until { -not (Test-Path $entry) -and -not (Test-Path "$dir\unins000.exe") } 30000 }
function Mine { (Get-ChildItem "$dir\characters\*.toml", "$dir\config.toml" | Sort-Object Name | ForEach-Object { "$($_.Name) $(Sum $_.FullName)" }) -join '|' }
if ((Test-Path $entry) -or (Test-Path $dir) -or (Test-Path $link)) { throw 'it is installed here already' }
if (Count) { throw 'PawsomePointer is already running' }
if (Starts) { throw 'a copy of yours starts with Windows' }
$iscc = @("$env:LOCALAPPDATA\Programs\Inno Setup 7\ISCC.exe", "$env:ProgramFiles\Inno Setup 7\ISCC.exe") | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $iscc) { throw 'Inno Setup 7 is missing: jrsoftware.org' }
$box = Join-Path ([IO.Path]::GetFullPath($env:TEMP)) "paw-installer-$PID"
try {
    [void](New-Item -ItemType Directory $box)
    foreach ($v in @('0.1.0', 'old'), @('9.9.9', 'new')) { & $iscc /Qp "/DVersion=$($v[0])" "/DFrom=$made\$($v[1])" "/O$box" "$root\tools\setup\setup.iss"; if ($LASTEXITCODE) { throw 'the installer was not made' } }

    $code = Install '0.1.0'
    Check 'it installs without an administrator' ($code -eq 0 -and (Test-Path $exe) -and (Test-Path "$dir\paw-studio.exe")) "exit $code"
    Check 'Windows lists it' ((Entry DisplayVersion) -eq '0.1.0' -and (Entry InstallLocation).TrimEnd('\') -eq $dir) "$(Entry DisplayName) $(Entry DisplayVersion)"
    Check 'it is in the Start menu' ((New-Object -ComObject WScript.Shell).CreateShortcut($link).TargetPath -eq $exe)

    Start-Process $exe; Check 'it starts and opens its window' (Until { (Pet) -ne $none -and (Panel) -ne $none }); Start-Sleep -Milliseconds 700
    Copy-Item "$root\compat\0.1.0\characters\rolled-1.toml" (New-Item -ItemType Directory -Force "$dir\characters").FullName; Set-ItemProperty $run PawsomePointer "`"$exe`""; $mine = Mine

    $code = Install '9.9.9'
    Check 'a newer one goes over a copy that runs' ($code -eq 0 -and (Version) -eq '9.9.9' -and (Entry DisplayVersion) -eq '9.9.9' -and (Sum $exe) -eq (Sum "$made\new\pawsomepointer.exe")) "exit $code"
    Check 'which has ended' ((Pet) -eq $none -and (Panel) -eq $none); Check 'the animals and settings are untouched' ((Mine) -eq $mine)
    $code = Install '0.1.0'; Check 'an older one does not' ($code -ne 0 -and (Version) -eq '9.9.9' -and (Entry DisplayVersion) -eq '9.9.9') "exit $code"

    Start-Process $exe; [void](Until { (Pet) -ne $none }); Start-Sleep -Milliseconds 800; [void][S]::PostMessageW((Pet), 0x8001, $none, [IntPtr]0x205); $open = Until { Menu }
    $code = Install '9.9.9'; Check 'a pet with its menu open is not cut off' ($code -ne 0 -and (Pet) -ne $none) "exit $code, the menu was open: $open"
    [void][S]::PostMessageW((Pet), 0x1F, $none, $none); Start-Sleep -Milliseconds 1200; Check 'and stays when the menu is closed' ((Pet) -ne $none)

    # Left by an update that was cut off.
    [void](New-Item -ItemType Directory "$dir\.update"); [IO.File]::WriteAllText("$dir\.update\update.txt", 'x'); [IO.File]::WriteAllText("$dir\pawsomepointer.exe.old", 'x')
    Remove '/VERYSILENT /SUPPRESSMSGBOXES'
    Check 'it can be removed while it runs' ((Gone) -and (Count) -eq 0 -and -not (Test-Path $link) -and -not (Starts))
    Check 'only what is yours stays' ((Mine) -eq $mine -and -not (Get-ChildItem $dir -Force | Where-Object { $_.Name -notin 'characters', 'config.toml' })) ((Get-ChildItem $dir -Force).Name -join ' ')

    $code = Install '9.9.9'; Check 'installed again it is all there' ($code -eq 0 -and (Mine) -eq $mine)
    [void](New-Item -ItemType Directory "$box\own"); Copy-Item "$made\new\pawsomepointer.exe" "$box\own"; Start-Process "$box\own\pawsomepointer.exe"; [void](Until { (Pet) -ne $none }); Start-Sleep -Milliseconds 500
    $code = Install '9.9.9'; Check 'another copy that runs is left alone' ($code -ne 0 -and (Pet) -ne $none) "exit $code"
    Start-Process "$box\own\pawsomepointer.exe" '--quit' -Wait; [void](Until { (Count) -eq 0 })

    # By hand: yes, and then the animals are to go as well.
    Remove '/NORESTART'; [void](Until { [S]::IsWindowVisible([S]::FindWindowW('#32770', 'PawsomePointer Uninstall')) }); [void][S]::PostMessageW([S]::FindWindowW('#32770', 'PawsomePointer Uninstall'), 0x111, [IntPtr]6, $none); Start-Sleep -Milliseconds 1500
    $asked = Until { [S]::IsWindowVisible([S]::FindWindowW('#32770', 'PawsomePointer Uninstall')) }; $there = Mine; [void][S]::PostMessageW([S]::FindWindowW('#32770', 'PawsomePointer Uninstall'), 0x466, [IntPtr]7, $none)
    Check 'by hand it asks about what is yours' ($asked -and $there -eq $mine)
    Check 'and deletes it if you say so' ((Gone) -and (Until { -not (Test-Path $dir) })) "$(if (Test-Path $dir) { (Get-ChildItem $dir -Force -Recurse).FullName })"
    Start-Sleep -Milliseconds 500; [void][S]::PostMessageW([S]::FindWindowW('#32770', 'PawsomePointer Uninstall'), 0x111, [IntPtr]2, $none)
} finally {
    Pop-Location
    Get-Process pawsomepointer -ErrorAction SilentlyContinue | Where-Object { $_.Path -like "$dir\*" -or $_.Path -like "$box\*" } | Stop-Process -Force
    if (Test-Path "$dir\unins000.exe") { Start-Process "$dir\unins000.exe" '/VERYSILENT /SUPPRESSMSGBOXES'; [void](Gone) }
    if ((Starts) -eq "`"$exe`"") { Remove-ItemProperty $run PawsomePointer }
    # Nothing of this was there before.
    for ($i = 0; $i -lt 20 -and ((Test-Path $dir) -or (Test-Path $box)); $i++) { Remove-Item $dir, $box -Recurse -Force -ErrorAction SilentlyContinue; Start-Sleep -Milliseconds 300 }
}
"$bad failed"
