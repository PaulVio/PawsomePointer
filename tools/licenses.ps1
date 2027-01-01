# Writes THIRD-PARTY-LICENSES.txt: the licence of every library and typeface that ends up in the programs. Run it again after changing a dependency.
# powershell -File tools/licenses.ps1
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot; $utf8 = New-Object Text.UTF8Encoding $false
Push-Location $root
try {
    [Console]::OutputEncoding = $utf8
    $meta = cargo metadata --format-version 1 --locked --filter-platform x86_64-pc-windows-msvc | ConvertFrom-Json
    if ($LASTEXITCODE) { throw 'cargo metadata failed' }
    # Only what is linked: not what merely runs while compiling, such as serde_derive.
    $names = cargo tree --workspace --locked -e normal,no-proc-macro --target x86_64-pc-windows-msvc --prefix none --format '{p}' | ForEach-Object { ($_ -split ' ')[0..1] -join ' ' } | Sort-Object -Unique
    if ($LASTEXITCODE) { throw 'cargo tree failed' }
    $used = @($meta.packages | Where-Object { $_.source -and ("{0} v{1}" -f $_.name, $_.version) -in $names } | Sort-Object name, version)
    $line = '=' * 78
    $text = @("PawsomePointer uses the libraries and the typeface below. Each keeps its own licence.", "The Rust standard library is linked in too: MIT or Apache-2.0, see https://www.rust-lang.org/policies/licenses", '')
    $text += $line, 'IBM Plex Sans Thai (typeface)   OFL-1.1   https://github.com/IBM/plex', $line, [IO.File]::ReadAllText("$root\ui\fonts\OFL.txt").Replace("`r", '').Trim(), ''
    foreach ($p in $used) {
        $files = @(Get-ChildItem (Split-Path $p.manifest_path) -File | Where-Object { $_.Name -match '^(licen[cs]e|copying|notice|copyright)' } | Sort-Object Name)
        if (-not $files) { throw "$($p.name) has no licence file" }
        $text += $line, "$($p.name) $($p.version)   $($p.license)   $($p.repository)", $line
        foreach ($f in $files) { $text += "--- $($f.Name)", '', [IO.File]::ReadAllText($f.FullName).Replace("`r", '').Trim(), '' }
    }
    [IO.File]::WriteAllText("$root\THIRD-PARTY-LICENSES.txt", ($text -join "`n") + "`n", $utf8)
    "$($used.Count) libraries: " + (($used | ForEach-Object { "$($_.name) $($_.version)" }) -join ', ')
} finally { Pop-Location }
