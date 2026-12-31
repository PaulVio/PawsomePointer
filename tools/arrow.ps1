# Checks that the normal arrow comes back however the cat ends. The arrow is a dot or a paw for a few seconds; the mouse is not moved.
# powershell -File tools/arrow.ps1 [-Exe target\release\pawsomepointer.exe]
param([string]$Exe = (Join-Path $PSScriptRoot '..\target\release\pawsomepointer.exe'))
$ErrorActionPreference = 'Stop'
Add-Type @'
using System;using System.Runtime.InteropServices;
public static class Arrow {
  [StructLayout(LayoutKind.Sequential)] struct Info { public int icon; public int x, y; public IntPtr mask, color; }
  [DllImport("user32.dll")] static extern IntPtr LoadCursorW(IntPtr m, IntPtr n);
  [DllImport("user32.dll")] static extern bool GetIconInfo(IntPtr i, out Info o);
  [DllImport("gdi32.dll")] static extern bool DeleteObject(IntPtr o);
  // The hot spot of the arrow is in a corner, that of the dot in the middle, and that of the paw between them.
  public static string Kind() { Info i; if (!GetIconInfo(LoadCursorW(IntPtr.Zero, (IntPtr)32512), out i)) return "?"; DeleteObject(i.mask); DeleteObject(i.color); return i.x >= 16 && i.y >= 16 ? "dot" : i.x >= 8 && i.y >= 8 ? "paw" : "arrow"; }
}
'@
$Exe = (Resolve-Path $Exe).Path
$bad = 0
function Test-End([string]$Name, [scriptblock]$End, [double]$Seconds, [string]$Kind = 'dot') {
    $p = Start-Process $Exe -ArgumentList "--$Kind", '--demo', 'sit', '--seconds', $Seconds -PassThru; [void]$p.Handle
    Start-Sleep -Milliseconds 1500
    $guards = @(Get-CimInstance Win32_Process -Filter "Name='pawsomepointer.exe'" | Where-Object { $_.CommandLine -match "--guarding $($p.Id)$" })
    $during = [Arrow]::Kind()
    $memory = if ($guards.Count) { '{0:N1}' -f ((Get-Process -Id $guards[0].ProcessId).PrivateMemorySize64 / 1MB) } else { '-' }
    & $End $p
    [void]$p.WaitForExit(6000); Start-Sleep -Milliseconds 700
    $after = [Arrow]::Kind()
    $left = @($guards | Where-Object { Get-Process -Id $_.ProcessId -ErrorAction SilentlyContinue }).Count
    $ok = $during -eq $Kind -and $after -eq 'arrow' -and $guards.Count -eq 1 -and $left -eq 0
    if (-not $ok) { $script:bad++ }
    "{0,-22} during: {1}, after: {2}, guards: {3} ({4} MB), left over: {5}  {6}" -f $Name, $during, $after, $guards.Count, $memory, $left, $(if ($ok) { 'ok' } else { 'WRONG' })
}
"before: $([Arrow]::Kind())"
Test-End 'ends by itself' { } 2.5
Test-End 'paw, ends by itself' { } 2.5 'paw'
Test-End 'paw, killed' { param($p) Stop-Process -Id $p.Id -Force } 20 'paw'
Test-End 'killed' { param($p) Stop-Process -Id $p.Id -Force } 20
Test-End 'killed with children' { param($p) taskkill /T /F /PID $p.Id | Out-Null } 20
exit $bad
