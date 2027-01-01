# The signature under every update. The program only takes what is signed with one of the two keys in app/update-keys.txt.
#   powershell -File tools/keys.ps1 FOLDER   makes two new keys, each in a file of its own, outside of the project
# update.key signs. spare.key is for the day when update.key is lost or stolen: keep a copy of it somewhere else, and never on the web.
# Whoever has one of these files can send a program to everybody who uses this one. Without either nobody can update any more.
param([string]$Folder)
$ErrorActionPreference = 'Stop'
function Get-Key([string]$file) { [Security.Cryptography.CngKey]::Import([Convert]::FromBase64String([IO.File]::ReadAllText($file).Trim()), [Security.Cryptography.CngKeyBlobFormat]::EccPrivateBlob) }
function Get-Hex([byte[]]$bytes) { [BitConverter]::ToString($bytes).Replace('-', '').ToLower() }
function Get-Sum([byte[]]$bytes) { $sha = [Security.Cryptography.SHA256]::Create(); try { $sha.ComputeHash($bytes) } finally { $sha.Dispose() } }
# X and Y, which everybody may know.
function Get-Public($key) { $blob = $key.Export([Security.Cryptography.CngKeyBlobFormat]::EccPublicBlob); Get-Hex $blob[8..71] }
function New-Key([string]$file) {
    if (Test-Path $file) { throw "$file is there already" }
    $how = New-Object Security.Cryptography.CngKeyCreationParameters
    $how.ExportPolicy = [Security.Cryptography.CngExportPolicies]::AllowPlaintextExport
    $key = [Security.Cryptography.CngKey]::Create([Security.Cryptography.CngAlgorithm]::ECDsaP256, [NullString]::Value, $how) # without a name it is in the file only, and not kept by Windows
    [IO.File]::WriteAllText($file, [Convert]::ToBase64String($key.Export([Security.Cryptography.CngKeyBlobFormat]::EccPrivateBlob)))
    Get-Public $key
}
# Makes update.txt and update.bin of all files in a folder, as app/src/update.rs reads them.
function New-Update([string]$version, [string]$from, [string]$to, [string]$keyFile) {
    $list = "PawsomePointer $version`n"
    $all = [IO.File]::Create((Join-Path $to 'update.bin'))
    try { foreach ($f in Get-ChildItem $from -File | Sort-Object Name) { $b = [IO.File]::ReadAllBytes($f.FullName); $all.Write($b, 0, $b.Length); $list += "$(Get-Hex (Get-Sum $b)) $($b.Length) $($f.Name)`n" } } finally { $all.Close() }
    $ec = New-Object Security.Cryptography.ECDsaCng (Get-Key $keyFile)
    $signature = Get-Hex $ec.SignHash((Get-Sum ([Text.Encoding]::ASCII.GetBytes($list))))
    [IO.File]::WriteAllText((Join-Path $to 'update.txt'), "${list}signature $signature`n", [Text.Encoding]::ASCII)
}
if ($Folder) {
    $root = Split-Path $PSScriptRoot
    $there = [IO.Path]::GetFullPath($Folder)
    if ("$there\".StartsWith("$root\", [StringComparison]::OrdinalIgnoreCase)) { throw 'not inside the project: it is public' }
    [void](New-Item -ItemType Directory -Force $there)
    $public = (New-Key "$there\update.key"), (New-Key "$there\spare.key")
    [IO.File]::WriteAllText("$root\app\update-keys.txt", "# The public halves of the keys that updates are signed with: the one in use, and a spare. See tools/keys.ps1.`n$($public -join "`n")`n")
    "$there\update.key", "$there\spare.key"
}
