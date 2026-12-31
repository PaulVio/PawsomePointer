# Measures memory and processor time of the release build in every state, all at once, each in its own process.
# powershell -File tools/measure.ps1 [-Seconds 45] [-Size 128] [-Character som] [-States run,walk,sleep]
param([int]$Seconds = 45, [int]$Size = 128, [string]$Character = 'som', [string[]]$States = @('run', 'walk', 'tap', 'sit', 'sleep'), [string]$Exe = '')
$ErrorActionPreference = 'Stop'
if (-not $Exe) { $Exe = Join-Path $PSScriptRoot '..\target\release\pawsomepointer.exe' }
# With -File a list arrives as one word. A name the program does not know would leave its message on the screen until somebody clicks it.
$States = @($States -split '[\s,]+' | Where-Object { $_ })
$wrong = @($States | Where-Object { $_ -notin 'walk', 'run', 'tap', 'both', 'drag', 'scroll', 'stroke', 'shake', 'sit', 'sleep' })
if ($wrong -or -not $States) { throw "no such state: $wrong" }
$cores = [Environment]::ProcessorCount
$jobs = foreach ($s in $States) {
    $log = Join-Path $env:TEMP "paw-$s.txt"
    [pscustomobject]@{ State = $s; Log = $log; P = Start-Process $Exe -ArgumentList $Character, '--size', $Size, '--demo', $s, '--seconds', ($Seconds + 4) -RedirectStandardOutput $log -PassThru; T = 0; Cpu = 0; Ram = 0; Working = 0 }
}
Start-Sleep 2   # leave the start-up out of the numbers
foreach ($j in $jobs) { [void]$j.P.Handle; $j.P.Refresh(); $j.Cpu = $j.P.TotalProcessorTime.TotalSeconds; $j.T = [Diagnostics.Stopwatch]::StartNew() }
for ($i = 0; $i -lt 5; $i++) {
    Start-Sleep -Milliseconds ($Seconds * 200)
    foreach ($j in $jobs) { $j.P.Refresh(); $j.Ram = [Math]::Max($j.Ram, $j.P.PrivateMemorySize64); $j.Working = [Math]::Max($j.Working, $j.P.WorkingSet64) }
}
$rows = foreach ($j in $jobs) { $used = $j.P.TotalProcessorTime.TotalSeconds - $j.Cpu; $t = $j.T.Elapsed.TotalSeconds
    [pscustomobject]@{ State = $j.State; 'CPU % of machine' = '{0:N3}' -f ($used / $t / $cores * 100); 'CPU % of one core' = '{0:N2}' -f ($used / $t * 100); 'Private MB' = '{0:N1}' -f ($j.Ram / 1MB); 'Working set MB' = '{0:N1}' -f ($j.Working / 1MB); Job = $j } }
foreach ($j in $jobs) { if (-not $j.P.WaitForExit(15000)) { Stop-Process -InputObject $j.P -Force; "$($j.State): did not end by itself, stopped" } }
$rows | Select-Object State, 'CPU % of machine', 'CPU % of one core', 'Private MB', 'Working set MB', @{ n = 'Rhythm'; e = { (Get-Content $_.Job.Log -ErrorAction SilentlyContinue) -join ' ' } } | Format-Table -AutoSize | Out-String -Width 220
"exe: {0:N0} KB, {1} logical cores, {2} px, {3} s per state" -f ((Get-Item $Exe).Length / 1KB), $cores, $Size, $Seconds
