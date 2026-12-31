# Shows the cat on the real screen over a backdrop of our own and saves a strip of screenshots.
# powershell -File tools/screen.ps1 -Demo run -Out out/screen-run.png [-Character mek] [-Shots 8] [-Every 90]
param([string]$Demo = 'run', [string]$Out = 'out/screen.png', [string]$Character = 'som', [int]$Shots = 8, [int]$Every = 90, [int]$Half = 460, [int]$Delay = 900, [string]$Exe = '')
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type -Namespace Native -Name Dpi -MemberDefinition '[DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr c);'
[void][Native.Dpi]::SetProcessDpiAwarenessContext([IntPtr](-4))
$b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
$x = $b.Width / 2 - $Half; $y = [Math]::Max(0, $b.Height / 2 - $Half); $size = [Math]::Min($Half * 2, $b.Height)
$form = New-Object System.Windows.Forms.Form
$form.FormBorderStyle = 'None'; $form.StartPosition = 'Manual'; $form.ShowInTaskbar = $false; $form.TopMost = $true
$form.BackColor = [System.Drawing.Color]::FromArgb(244, 241, 236)
$form.SetBounds($x, $y, $size, $size)
$dark = New-Object System.Windows.Forms.Panel
$dark.BackColor = [System.Drawing.Color]::FromArgb(31, 35, 41); $dark.SetBounds($size / 2, 0, $size / 2, $size)
$form.Controls.Add($dark); $form.Show(); [System.Windows.Forms.Application]::DoEvents()
if (-not $Exe) { $Exe = Join-Path $PSScriptRoot '..\target\release\pawsomepointer.exe' }
$p = Start-Process $Exe -ArgumentList $Character, '--demo', $Demo, '--seconds', (($Delay + $Shots * ($Every + 60)) / 1000 + 3) -PassThru
Start-Sleep -Milliseconds $Delay
$pics = foreach ($i in 1..$Shots) {
    $bmp = New-Object System.Drawing.Bitmap $size, $size
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.CopyFromScreen($x, $y, 0, 0, $bmp.Size); $g.Dispose()
    $bmp; [System.Windows.Forms.Application]::DoEvents(); Start-Sleep -Milliseconds $Every
}
$form.Close()
$cols = [Math]::Min(4, $Shots); $rows = [Math]::Ceiling($Shots / $cols); $cell = 480
$sheet = New-Object System.Drawing.Bitmap ($cols * $cell), ($rows * $cell)
$g = [System.Drawing.Graphics]::FromImage($sheet); $g.InterpolationMode = 'HighQualityBicubic'
for ($i = 0; $i -lt $Shots; $i++) { $g.DrawImage($pics[$i], ($i % $cols) * $cell, [Math]::Floor($i / $cols) * $cell, $cell - 4, $cell - 4) }
$g.Dispose(); $sheet.Save((Join-Path (Get-Location) $Out)); if (-not $p.HasExited) { $p.WaitForExit(9000) | Out-Null }
"$Demo exit: $($p.HasExited)"
