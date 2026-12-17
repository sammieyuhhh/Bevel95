# proofs.ps1: every pixel proof and check that needs what is not public, in one command (the
# audit of 2026-12-02, finding 5). These tests are #[ignore]d so that GitHub's check and a
# contributor's PC pass without them: the Reference PCs' captures and files in private\ (or
# BEVEL95_PRIVATE), and the fonts installed on the owner's PC. Run it before a release:
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools\proofs.ps1 [-Out <file>]
#
# Which tests: every #[ignore = "..."] whose reason says it needs or reads the private captures or
# files, or compares with this PC's fonts; never one that writes or rewrites anything, a probe, a
# measurement, the long comparison (`cargo compare-refs`), `cargo selftest` (it hides the
# taskbar) or one that goes on the internet. Built with --release (the pixel comparisons take
# hours in a debug build: one of Windows 7's took over 40 minutes). Each runs alone; one line per test: PASS or FAIL, its
# name, and the counts it printed (lines that say what differs). Exit code 1 when any failed.
param([string]$Out)

# Continue: cargo writes its progress to stderr, which Windows PowerShell would otherwise turn into
# a stop.
$ErrorActionPreference = 'Continue'
$root = (Resolve-Path (Split-Path -Parent $PSScriptRoot)).Path
$cargo = Join-Path $env:USERPROFILE ".cargo\bin\cargo.exe"
Set-Location -LiteralPath $root

# (the review of 2026-12-03, C4: "needs ... private/" was missed, and "probe" inside a path such as
# private/probes/... left real proofs out; a probe is a test whose reason STARTS with "a probe":
# it asserts nothing, so it is run and reported apart, never counted as a proof.)
# (an outside review of 2026-12-16: "reads the Vista Reference PC's private captures" matched none
# of these, so Vista's four comparisons were never run: "reads the ... private" added)
$include = '(?i)needs the|needs .*private|reads the owner''s private|reads the private|reads the .*private|reads private/|in the owner''s private|installed on this PC'
$exclude = '(?i)writes|rewrites|^a probe|timed|a measurement|measures|compare-refs|regen|taskbar|contacts github|internet'
$probe = '(?i)^a probe'
$pattern = '#\[ignore\s*=\s*"((?:[^"\\]|\\.)*)"\]\s*(?:#\[[^\]]*\]\s*)*(?:pub\s+)?fn\s+(\w+)'

# The cargo target a source file's tests are in.
function Get-Target([string]$rel) {
    $rel = $rel -replace '\\', '/'
    if ($rel -match '^core/tests/([^/]+)\.rs$') { return "-p bevel-core --test $($Matches[1])" }
    if ($rel -match '^core/src/') { return '-p bevel-core --lib' }
    if ($rel -match '^platform/winkit/src/') { return '-p bevel-winkit --lib' }
    if ($rel -match '^platform/win/src/') { return '-p bevel95 --bin bevel95' }
    if ($rel -match '^programs/([^/]+)/tests/([^/]+)\.rs$') { return $null }
    return $null
}

$chosen = @()
foreach ($file in Get-ChildItem -Path core, platform, programs -Recurse -Filter *.rs) {
    $rel = $file.FullName.Substring($root.Length + 1)
    if ($rel -match '\\target\\') { continue }
    $text = [IO.File]::ReadAllText($file.FullName)
    foreach ($m in [regex]::Matches($text, $pattern)) {
        $reason = $m.Groups[1].Value
        $isProbe = $reason -match $probe -and $reason -match $include -and $reason -notmatch '(?i)writes|rewrites'
        if (-not $isProbe -and ($reason -notmatch $include -or $reason -match $exclude)) { continue }
        $target = Get-Target $rel
        if (-not $target) { continue }
        $chosen += [pscustomobject]@{ Target = $target; Name = $m.Groups[2].Value; File = $rel; Probe = $isProbe }
    }
}

$lines = @()
$probeLines = @()
$failed = 0
$started = Get-Date
foreach ($group in $chosen | Group-Object Target) {
    $targetArgs = $group.Name -split ' '
    # The ignored tests' whole names in this target (a test in a module is named by its path).
    $listed = @(& $cargo test --release @targetArgs --quiet -- --ignored --list 2>$null | Where-Object { $_ -match ': test$' } | ForEach-Object { $_ -replace ': test$', '' })
    foreach ($t in $group.Group) {
        $full = @($listed | Where-Object { $_ -eq $t.Name -or $_.EndsWith("::$($t.Name)") }) | Select-Object -First 1
        if (-not $full) { $lines += "MISSING  $($t.File) $($t.Name): not found in its target"; $failed++; continue }
        $output = @(& $cargo test --release @targetArgs --quiet -- --ignored --exact $full --nocapture --test-threads=1 2>&1 | ForEach-Object { "$_" })
        $ok = $LASTEXITCODE -eq 0
        $counts = @($output | Where-Object { $_ -match '(?i)differ|pixels|mismatch|of \d[\d,]* ' -and $_ -notmatch '^test |panicked at' } | ForEach-Object { $_.Trim() } | Select-Object -Last 3)
        $said = if ($counts.Count) { $counts -join ' | ' } else { '(no counts printed)' }
        if ($t.Probe) {
            # Reported apart: it prints, it proves nothing.
            $line = "PROBE {0}  {1}::{2}  {3}" -f $(if ($ok) { 'ran' } else { 'broke' }), ($t.File -replace '\\', '/'), $full, $said
            $probeLines += $line
            Write-Host $line
            continue
        }
        if (-not $ok) { $failed++; $why = @($output | Where-Object { $_ -match 'panicked at|assert' } | Select-Object -First 2) -join ' | '; $said = "$said | $why" }
        $line = "{0}  {1}::{2}  {3}" -f $(if ($ok) { 'PASS' } else { 'FAIL' }), ($t.File -replace '\\', '/'), $full, $said
        $lines += $line
        Write-Host $line
    }
}
$summary = "{0} proofs: {1} passed, {2} failed, in {3:N0} s; {4} probes run apart (not proofs)" -f $lines.Count, ($lines.Count - $failed), $failed, ((Get-Date) - $started).TotalSeconds, $probeLines.Count
$lines += $probeLines
$lines += $summary
Write-Host $summary
if ($Out) { [IO.File]::WriteAllText($Out, ($lines -join "`r`n") + "`r`n") }
if ($failed) { exit 1 }
