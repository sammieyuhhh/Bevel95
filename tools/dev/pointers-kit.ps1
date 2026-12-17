# pointers-kit.ps1: brings Windows 7's (and Vista's) default mouse pointers drawn larger (64, 96 and 128
# pixels, drawn new for Bevel95 from Windows 7's own 32 and 48 pixel pictures; the delivery of 2026-12-17)
# into the files the program is built with: the colour pictures (straight R G B A, frames one after the
# other) into art\assets\seven\pointer\hd, and art\src\seven_pointers.rs written anew with every entry:
# "seven/pointer/hd/<stem>-<side>" (the bytes, kept in the shared art file), "pointer/hd/<stem>-<side>"
# (the one-bit I-beam and cross as rows: "." see-through, "~" the screen inverted) and ".../hot" (the
# frame's width, height and hot spot packed 0xWWHH_XXYY, as Import.csv gives them).
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools\dev\pointers-kit.ps1 [-Kit <folder>] [-DryRun]
#
# The kit folder is the delivery's root (the one holding Artwork.csv and Import.csv); it defaults to
# ..\Bevel95-art-handoff\2026-12-17-pointers beside this checkout. Every file is checked for its byte
# count and SHA-256 against both lists, and its size against its frames, BEFORE anything is written: one
# mismatch and nothing is written at all. The animations' steps stay Windows 7's own
# ("seven/pointer/<stem>/steps"). Each new file also needs its line in the private art inventory.
param([string]$Kit = '', [switch]$DryRun)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
if (-not $Kit) { $Kit = Join-Path (Join-Path (Split-Path -Parent $root) 'Bevel95-art-handoff') '2026-12-17-pointers' }
foreach ($f in 'Artwork.csv', 'Import.csv') {
    if (-not (Test-Path -LiteralPath (Join-Path $Kit $f))) { throw "not a delivery folder (missing $f): $Kit" }
}
$listed = @{}
foreach ($r in Import-Csv -LiteralPath (Join-Path $Kit 'Artwork.csv')) { $listed[$r.file] = $r }
$rows = @(Import-Csv -LiteralPath (Join-Path $Kit 'Import.csv'))
if ($rows.Count -ne 42) { throw "Import.csv lists $($rows.Count) pictures, not 42" }
foreach ($r in $rows) {
    $file = Join-Path $Kit $r.file
    $bytes = (Get-Item -LiteralPath $file).Length
    $hash = (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLowerInvariant()
    $a = $listed[$r.file]
    if (-not $a) { throw "$($r.file): not in Artwork.csv" }
    if ($bytes -ne [long]$r.bytes -or $bytes -ne [long]$a.bytes -or $hash -ne $r.sha256 -or $hash -ne $a.sha256) { throw "$($r.file): its size or SHA-256 is not the listed one" }
    $w = [int]$r.width; $h = [int]$r.height
    $packed = [Convert]::ToUInt32(($r.packed -replace '^0x', '' -replace '_', ''), 16)
    if ($packed -ne ([uint32]$w -shl 24 -bor [uint32]$h -shl 16 -bor [uint32]$r.hot_x -shl 8 -bor [uint32]$r.hot_y)) { throw "$($r.file): its packed value is not its size and hot spot" }
    if ($r.format -eq 'Rows') {
        $lines = [IO.File]::ReadAllText($file) -split "`n" | Where-Object { $_ -ne '' }
        if ($lines.Count -ne $h -or @($lines | Where-Object { $_.Length -ne $w -or $_ -notmatch '^[.~]+$' }).Count -ne 0) { throw "$($r.file): not $h rows of $w '.' and '~'" }
    } elseif ($bytes -ne $w * $h * 4 * [int]$r.frames) { throw "$($r.file): not $($r.frames) frames of $w x $h" }
}
$dest = Join-Path $root 'art\assets\seven\pointer\hd'
$out = Join-Path $root 'art\src\seven_pointers.rs'
$sb = New-Object Text.StringBuilder
[void]$sb.Append(@'
//! Windows 7's (and Vista's) default mouse pointers drawn larger, for the 7 and Vista looks above size 1
//! drawn sharp (2026-12-17): 64, 96 and 128 pixels of the default scheme ("Windows Aero"), drawn new for
//! Bevel95 from Windows 7's own 32 and 48 pixel pictures (`system_pointers.rs`), which Windows 7 had no
//! larger. Written by `tools/dev/pointers-kit.ps1` from the delivery's Import.csv; do not edit by hand.
//!
//! `seven/pointer/hd/<stem>-<side>`: straight R G B A, each frame the width and height of its `/hot`,
//! frames one after the other (the animations' steps are Windows 7's own, `seven/pointer/<stem>/steps`).
//! `pointer/hd/<stem>-<side>`: the one-bit I-beam and cross, "." see-through and "~" the screen
//! inverted. `.../hot`: 0xWWHH_XXYY, the frame's width, height and hot spot.

use crate::Depth::TrueColor;
use crate::{Art, Entry, Look, Rows};
'@)
[void]$sb.Append("`n`n")
$entries = New-Object Text.StringBuilder
foreach ($r in $rows) {
    $name = "$($r.stem)-$($r.side)"
    $hot = '0x{0}_{1}' -f $r.packed.Substring(2, 4), $r.packed.Substring(7, 4)
    if ($r.format -eq 'Rows') {
        $const = ($name.ToUpperInvariant() -replace '-', '_')
        $lines = [IO.File]::ReadAllText((Join-Path $Kit $r.file)) -split "`n" | Where-Object { $_ -ne '' }
        [void]$sb.Append("#[rustfmt::skip]`nconst ${const}: Rows = Rows { w: $($r.width), h: $($r.height), palette: &[], rows: &[`n")
        foreach ($l in $lines) { [void]$sb.Append("    `"$l`",`n") }
        [void]$sb.Append("] };`n`n")
        [void]$entries.Append("    Entry { what: `"pointer/hd/$name`", looks: &[Look::Win7], depth: TrueColor, art: Art::Rows(&$const) },`n")
        [void]$entries.Append("    Entry { what: `"pointer/hd/$name/hot`", looks: &[Look::Win7], depth: TrueColor, art: Art::Colors(&[$hot]) },`n")
    } else {
        [void]$entries.Append("    Entry { what: `"seven/pointer/hd/$name`", looks: &[Look::Win7], depth: TrueColor, art: Art::Bytes(include_bytes!(`"../assets/seven/pointer/hd/$name.rgba`")) },`n")
        [void]$entries.Append("    Entry { what: `"seven/pointer/hd/$name/hot`", looks: &[Look::Win7], depth: TrueColor, art: Art::Colors(&[$hot]) },`n")
    }
}
[void]$sb.Append("#[rustfmt::skip]`npub const ENTRIES: &[Entry] = &[`n")
[void]$sb.Append($entries.ToString())
[void]$sb.Append("];`n")
$colour = @($rows | Where-Object { $_.format -ne 'Rows' })
Write-Host ("checked 42 pictures: {0} colour files ({1:N0} bytes), {2} one-bit rows" -f $colour.Count, ($colour | Measure-Object -Property bytes -Sum).Sum, (42 - $colour.Count))
if ($DryRun) { Write-Host "dry run: nothing written ($dest, $out)"; return }
New-Item -ItemType Directory -Force $dest | Out-Null
foreach ($r in $colour) { Copy-Item -LiteralPath (Join-Path $Kit $r.file) -Destination (Join-Path $dest "$($r.stem)-$($r.side).rgba") -Force }
[IO.File]::WriteAllText($out, $sb.ToString())
Write-Host "written: $($colour.Count) files into $dest and $out"
