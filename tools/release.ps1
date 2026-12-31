# Builds the programs to give to others and packs them with their licences.
# A plain cargo build leaves the folders of your computer, and with them your user name, in the exe. This one does not, and checks it.
# powershell -File tools/release.ps1   ->   out\PawsomePointer-VERSION.zip
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot; $target = "$root\target\dist"
$version = [regex]::Match([IO.File]::ReadAllText("$root\Cargo.toml"), '(?m)^version = "(.+?)"').Groups[1].Value
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { "$env:USERPROFILE\.cargo" }
# These replace the flags in .cargo/config.toml, so crt-static is repeated. Of two that fit, the last one counts.
$env:CARGO_ENCODED_RUSTFLAGS = @('-C', 'target-feature=+crt-static', "--remap-path-prefix=$env:USERPROFILE=home", "--remap-path-prefix=$cargoHome=cargo", "--remap-path-prefix=$root=.") -join [char]0x1f
Push-Location $root
try { cargo build --release --workspace --locked --target-dir $target; if ($LASTEXITCODE) { throw 'the build failed' } }
finally { Pop-Location; Remove-Item Env:CARGO_ENCODED_RUSTFLAGS }
$name = "PawsomePointer-$version"; $dir = "$root\out\$name"; $zip = "$dir.zip"
if (Test-Path $dir) { Remove-Item $dir -Recurse -Force }
[void](New-Item -ItemType Directory $dir)
$latin = [Text.Encoding]::GetEncoding(28591)
foreach ($exe in 'pawsomepointer.exe', 'paw-studio.exe') {
    $all = $latin.GetString([IO.File]::ReadAllBytes("$target\release\$exe"))
    foreach ($s in $env:USERPROFILE, $env:USERPROFILE.Replace('\', '/'), $root, "\$env:USERNAME\") { if ($all.IndexOf($s, [StringComparison]::OrdinalIgnoreCase) -ge 0) { throw "$exe still holds '$s'" } }
    Copy-Item "$target\release\$exe" $dir
}
Copy-Item "$root\LICENSE", "$root\THIRD-PARTY-LICENSES.txt" $dir
# The pictures and guides stay outside the package, so the READMEs in it point to those of this version on the web.
$web = "https://github.com/PaulVio/PawsomePointer/blob/v$version/"
foreach ($f in 'README.md', 'README.th.md') {
    $text = [IO.File]::ReadAllText("$root\$f") -replace '(!\[[^\]]*\]\()(docs/[^)]+)\)', "`$1$web`$2?raw=true)" -replace '\]\((docs/[^)]+)\)', "]($web`$1)"
    foreach ($m in [regex]::Matches($text, '\]\((?!https?:|#)([^)#]+)')) { if (-not (Test-Path "$root\$($m.Groups[1].Value)")) { throw "$f points to $($m.Groups[1].Value), which is not there" }; if ($m.Groups[1].Value -match '/') { throw "$f points out of the package: $($m.Groups[1].Value)" } }
    [IO.File]::WriteAllText("$dir\$f", $text)
}
Copy-Item "$(rustc --print sysroot)\share\doc\rust\COPYRIGHT-library.html" "$dir\RUST-LIBRARY-LICENSES.html"
if (Test-Path $zip) { Remove-Item $zip }
Compress-Archive $dir $zip
Get-ChildItem $dir | ForEach-Object { '{0,8:N0} KB  {1}' -f ($_.Length / 1KB), $_.Name }; "$zip"
