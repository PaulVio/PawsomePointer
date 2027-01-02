# Builds the programs to give to others and packs them with their licences.
# A plain cargo build leaves the folders of your computer, and with them your user name, in the exe. This one does not, and checks it.
# powershell -File tools/release.ps1   ->   out\PawsomePointer-Setup-VERSION.exe, the same as a zip, and update.txt and update.bin for those who have an earlier version
# It needs Inno Setup 7 (jrsoftware.org) for the installer. All four belong to the release on the web. Until it is published it has to stay a draft, so that they appear together.
# The key that signs them lies next to the project, never in it. See tools/keys.ps1.
param([string]$Out, [string]$Key)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot; $target = "$root\target\dist"
$version = [regex]::Match([IO.File]::ReadAllText("$root\Cargo.toml"), '(?m)^version = "(.+?)"').Groups[1].Value
if (-not $Out) { $Out = "$root\out" }; $Out = [IO.Path]::GetFullPath($Out); if (-not $Key) { $Key = "$root-keys\update.key" }
if (Get-ChildItem Env:PAW_TEST_*) { throw 'a program for tools/update.ps1 would come out: remove the variables PAW_TEST_*' }
if (-not (Test-Path "$root\compat\$version\config.toml")) { throw "compat\$version is missing. Later versions are tested with it, see compat\README.md" }
$tag = git -C $root tag --list "v$version"
if ($tag -and (git -C $root rev-parse "$tag^{commit}") -ne (git -C $root rev-parse HEAD)) { throw "$version has been given out already: raise the version in Cargo.toml" }
. (Join-Path $PSScriptRoot 'keys.ps1')
$iscc = @("$env:LOCALAPPDATA\Programs\Inno Setup 7\ISCC.exe", "$env:ProgramFiles\Inno Setup 7\ISCC.exe") | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $iscc) { throw 'Inno Setup 7 is missing: jrsoftware.org' }
if (-not (Test-Path $Key)) { throw "there is no key at $Key" }
if ([IO.File]::ReadAllLines("$root\app\update-keys.txt") -notcontains (Get-Public (Get-Key $Key))) { throw 'the programs out there do not know this key' }
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { "$env:USERPROFILE\.cargo" }
# These replace the flags in .cargo/config.toml, so crt-static is repeated. Of two that fit, the last one counts.
$env:CARGO_ENCODED_RUSTFLAGS = @('-C', 'target-feature=+crt-static', "--remap-path-prefix=$env:USERPROFILE=home", "--remap-path-prefix=$cargoHome=cargo", "--remap-path-prefix=$root=.") -join [char]0x1f
Push-Location $root
try { cargo build --release --workspace --locked --target-dir $target; if ($LASTEXITCODE) { throw 'the build failed' } }
finally { Pop-Location; Remove-Item Env:CARGO_ENCODED_RUSTFLAGS }
# Without the version in its name, so that the next one unpacked in the same place finds the animals and settings there.
$dir = "$Out\package\PawsomePointer"; $zip = "$Out\PawsomePointer-$version.zip"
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
New-Update $version $dir $Out $Key
& $iscc /Qp "/DVersion=$version" "/DFrom=$dir" "/O$Out" "$root\tools\setup\setup.iss"; if ($LASTEXITCODE) { throw 'the installer was not made' }
# The last word has the code that will read it.
$env:PAW_RELEASE = $Out; Push-Location $root
try { cargo test -q -p pawsomepointer --locked --target-dir $target a_release_is -- --ignored; if ($LASTEXITCODE) { throw 'the update cannot be read' } } finally { Pop-Location; Remove-Item Env:PAW_RELEASE }
Get-ChildItem $dir | ForEach-Object { '{0,8:N0} KB  {1}' -f ($_.Length / 1KB), $_.Name }; "$Out\PawsomePointer-Setup-$version.exe", $zip, "$Out\update.txt", "$Out\update.bin"
