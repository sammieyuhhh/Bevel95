# dialogs-kit.ps1: brings the 7 and Vista dialog masters (4x, drawn new for Bevel95 from Windows 7's
# and Vista's 100% pictures; the delivery of 2026-12-16) into the raw files the program is built
# with: the Windows 7 ones (stems "7-") into art\assets\seven4\dialogs, Vista's (stems "V-") into
# art\assets\vista4\dialogs.
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools\dev\dialogs-kit.ps1 [-Kit <folder>] [-DryRun]
#
# The kit folder is the delivery's root (the one holding Artwork.csv, Import.csv and
# Integration.csv); it defaults to ..\Bevel95-art-handoff\2026-12-16-dialogs beside this checkout.
# Taken: every preferred buffer of Integration.csv (the premultiplied raw files) but the stems that
# Import.csv marks as an alias of another (the same pixels: the other one is taken). Each file is
# checked for its byte count and SHA-256 against Artwork.csv BEFORE anything is written: one
# mismatch and nothing is written at all. A new file also needs its line in art\src\seven4.rs or
# art\src\vista4.rs and in the private art inventory.
param([string]$Kit = '', [switch]$DryRun)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
if (-not $Kit) { $Kit = Join-Path (Join-Path (Split-Path -Parent $root) 'Bevel95-art-handoff') '2026-12-16-dialogs' }
foreach ($f in 'Artwork.csv', 'Import.csv', 'Integration.csv') {
    if (-not (Test-Path -LiteralPath (Join-Path $Kit $f))) { throw "not a delivery folder (missing $f): $Kit" }
}
$aliases = @(Import-Csv -LiteralPath (Join-Path $Kit 'Import.csv') | Where-Object { $_.usage -match '^alias ' } | ForEach-Object { $_.stem })
# Left out as well (2026-12-16, the art file's size): V-combo-dropbutton-left is V-combo-dropbutton
# mirrored left to right, byte for byte (checked), and no control of Bevel95's lays it.
$aliases += 'V-combo-dropbutton-left'
$sums = @{}
foreach ($row in Import-Csv -LiteralPath (Join-Path $Kit 'Artwork.csv')) { $sums[$row.filename] = $row }
$wanted = @(Import-Csv -LiteralPath (Join-Path $Kit 'Integration.csv') | ForEach-Object { $_.preferred_buffer } | Where-Object {
    $stem = (Split-Path -Leaf $_) -replace '-400-pm\.rgba$', ''
    $aliases -notcontains $stem
})
$clash = $wanted | Group-Object { Split-Path -Leaf $_ } | Where-Object { $_.Count -gt 1 }
if ($clash) { throw "Refused: wanted files share a leaf name: $(($clash | ForEach-Object { $_.Group -join ' and ' }) -join '; '). Nothing was written." }
$checked = @()
foreach ($name in $wanted) {
    $row = $sums[$name]
    if (-not $row) { throw "Refused: $name is not in Artwork.csv. Nothing was written." }
    $file = Join-Path $Kit ($name -replace '/', '\')
    if (-not (Test-Path -LiteralPath $file)) { throw "Refused: missing in the delivery: $name. Nothing was written." }
    $bytes = [IO.File]::ReadAllBytes($file)
    if ($bytes.Length -ne [long]$row.bytes) { throw "Refused: $name has $($bytes.Length) bytes, Artwork.csv says $($row.bytes). Nothing was written." }
    $sha = [Security.Cryptography.SHA256]::Create()
    try { $hex = -join ($sha.ComputeHash($bytes) | ForEach-Object { $_.ToString('x2') }) } finally { $sha.Dispose() }
    if ($hex -ne $row.sha256.ToLowerInvariant()) { throw "Refused: $name's SHA-256 is $hex, Artwork.csv says $($row.sha256). Nothing was written." }
    $leaf = Split-Path -Leaf $file
    $dest = if ($leaf.StartsWith('V-')) { 'art\assets\vista4\dialogs' } else { 'art\assets\seven4\dialogs' }
    $checked += , @($dest, $leaf, $bytes)
}
$total = 0
foreach ($c in $checked) { $total += $c[2].Length }
if ($DryRun) { "Dry run: $($checked.Count) files checked against Artwork.csv ($($aliases.Count) aliases left out), $total bytes; nothing written."; return }
foreach ($c in $checked) {
    $dir = Join-Path $root $c[0]
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    [IO.File]::WriteAllBytes((Join-Path $dir $c[1]), $c[2])
}
"Done: $($checked.Count) files ($(@($checked | Where-Object { $_[1].StartsWith('V-') }).Count) Vista), $total bytes, each as Artwork.csv says."
