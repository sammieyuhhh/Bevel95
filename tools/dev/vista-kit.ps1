# vista-kit.ps1: brings the Windows Vista Basic masters (4x, the orb 8x; drawn new for Bevel95
# from Windows Vista's 100% pictures, not cut from Windows) into art\assets\vista4 as the raw files
# the program is built with.
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools\dev\vista-kit.ps1 [-Kit <folder>] [-DryRun]
#
# The kit folder is the delivery's root (the one holding Artwork.csv); it defaults to
# ..\Bevel95-art-handoff\2026-12-15-vista beside this checkout. The files taken are the list below
# (every premultiplied buffer the Vista look draws above size 1), each checked for its byte count and
# SHA-256 against the delivery's Artwork.csv BEFORE anything is written: one mismatch and nothing is
# written at all. Left out on purpose (2026-12-15): the orb's two 4x compatibility exports (the 8x
# strip is the one drawn from), the optional search-band patch (drawn by rule as at 100%), the
# optional user frame (the stock tile is drawn whole), the popup separator and the three Start menu
# controls whose 100% pictures are byte for byte Windows 7's (the 7 style's masters are used for
# them, as the delivery suggests), and every straight-alpha PNG (the premultiplied buffers are the
# same pictures). Every file is written afresh (a new modification time, so cargo sees a swap). A
# new file also needs its line in art\src\vista4.rs and in the private art inventory.
param([string]$Kit = '', [switch]$DryRun)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
if (-not $Kit) { $Kit = Join-Path (Join-Path (Split-Path -Parent $root) 'Bevel95-art-handoff') '2026-12-15-vista' }

$wanted = @(
    'taskbar/art/bar-400-pm.rgba',
    'taskbar/art/task-button-400-pm.rgba',
    'taskbar/art/task-flash-400-pm.rgba',
    'taskbar/art/quick-button-400-pm.rgba',
    'bar-details/art/page-arrows-400-pm.rgba',
    'bar-details/art/quick-chevron-400-pm.rgba',
    'bar-details/art/quick-show-desktop-400-pm.rgba',
    'bar-details/art/tray-arrow-400-pm.rgba',
    'bar-details/art/tray-arrow-open-400-pm.rgba',
    'bar-details/art/group-arrow-400-pm.rgba',
    'orb/art/orb-full-800-pm.rgba',
    'menu/art/sm-left-708-400-pm.rgba',
    'menu/art/sm-all-programs-696-400-pm.rgba',
    'menu/art/sm-right-706-400-pm.rgba',
    'menu/art/sm-line-711-400-pm.rgba',
    'menu/art/sm-separator-707-400-pm.rgba',
    'controls/art/sm-hot-567-400-pm.rgba',
    'controls/art/sm-all-programs-hot-697-400-pm.rgba',
    'controls/art/sm-search-glass-400-pm.rgba',
    'labels/art/sm-search-hint-400-pm.rgba',
    'labels/art/sm-word-all-programs-400-pm.rgba',
    'labels/art/sm-word-back-400-pm.rgba',
    'labels/art/sm-recent-arrow-400-pm.rgba',
    'tile/art/sm-user-tile-400-pm.rgba',
    'power/art/sm-power-400-pm.rgba',
    'power/art/sm-lock-400-pm.rgba',
    'power/art/sm-split-712-400-pm.rgba',
    'power/art/sm-split-glyph-713-400-pm.rgba',
    'popup/art/menu-hot-400-pm.rgba',
    'popup/art/menu-check-back-400-pm.rgba',
    'popup/art/group-list-400-pm.rgba',
    'popup/art/group-list-hot-400-pm.rgba',
    'popup/art/tooltip-400-pm.rgba',
    'audio/art/tray-speaker-0-16-400-pm.rgba',
    'audio/art/tray-speaker-1-16-400-pm.rgba',
    'audio/art/tray-speaker-2-16-400-pm.rgba',
    'audio/art/tray-speaker-3-16-400-pm.rgba',
    'audio/art/tray-speaker-muted-16-400-pm.rgba',
    'audio/art/tray-speaker-unavailable-16-400-pm.rgba',
    'network/art/tray-net-off-400-pm.rgba',
    'network/art/tray-net-local-400-pm.rgba',
    'network/art/tray-net-internet-400-pm.rgba',
    'network/art/tray-net-limited-400-pm.rgba',
    'battery/art/tray-battery-vista-16-400-pm.rgba'
)

# Every file lands in one folder by its leaf name: two wanted files with the same leaf name would
# overwrite each other, so the list is refused before anything is read or written.
$leaves = $wanted | Group-Object { ($_ -split '/')[-1] } | Where-Object { $_.Count -gt 1 }
if ($leaves) { throw "Refused: these wanted files share a leaf name: $(($leaves | ForEach-Object { $_.Group -join ' and ' }) -join '; '). Nothing was written." }

$artwork = Join-Path $Kit 'Artwork.csv'
if (-not (Test-Path -LiteralPath $artwork)) { throw "not a delivery folder (missing Artwork.csv): $Kit" }
$sums = @{}
foreach ($row in Import-Csv -LiteralPath $artwork) { $sums[$row.filename] = $row }
$checked = @()
foreach ($name in $wanted) {
    $row = $sums[$name]
    if (-not $row) { throw "Refused: $name is not in $artwork. Nothing was written." }
    $file = Join-Path $Kit ($name -replace '/', '\')
    if (-not (Test-Path -LiteralPath $file)) { throw "Refused: missing in the delivery: $name. Nothing was written." }
    $bytes = [IO.File]::ReadAllBytes($file)
    if ($bytes.Length -ne [long]$row.bytes) { throw "Refused: $name has $($bytes.Length) bytes, Artwork.csv says $($row.bytes). Nothing was written." }
    $sha = [Security.Cryptography.SHA256]::Create()
    try { $hex = -join ($sha.ComputeHash($bytes) | ForEach-Object { $_.ToString('x2') }) } finally { $sha.Dispose() }
    if ($hex -ne $row.sha256.ToLowerInvariant()) { throw "Refused: $name's SHA-256 is $hex, Artwork.csv says $($row.sha256). Nothing was written." }
    $checked += , @((Split-Path -Leaf $file), $bytes)
}

$total = 0
foreach ($c in $checked) { $total += $c[1].Length }
if ($DryRun) {
    "Dry run: $($checked.Count) files checked against Artwork.csv, $total bytes; nothing written."
    return
}
$dest = Join-Path $root 'art\assets\vista4'
New-Item -ItemType Directory -Force $dest | Out-Null
foreach ($c in $checked) { [IO.File]::WriteAllBytes((Join-Path $dest $c[0]), $c[1]) }
"Done: $($checked.Count) files in art\assets\vista4, $total bytes, each as its Artwork.csv says. Now build and install (tools\install.ps1)."
