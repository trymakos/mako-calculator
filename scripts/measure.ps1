#Requires -Version 5.1
<#
.SYNOPSIS
  Measures Mako Calculator idle WorkingSet and CPU after the 2 s idle policy.

.DESCRIPTION
  Starts the release executable, waits for SettleMs, records current and peak
  memory, samples TotalProcessorTime over SampleSeconds, closes the window
  gracefully, and prints one line per run plus a summary. Exits non-zero if a
  run fails, exits with a non-zero code, or the app has to be killed.
  The pointer is parked at the top-left for the measurement and restored
  afterwards, so hover animation over the centered window is not counted as
  idle load.

  Example:
    cargo build --release -p calc-app
    powershell -NoProfile -ExecutionPolicy Bypass -File scripts\measure.ps1 -Runs 2
#>
[CmdletBinding()]
param(
    [string]$Exe = 'target/release/mako-calculator.exe',
    [ValidateRange(100, 60000)][int]$SettleMs = 3500,
    [ValidateRange(1, 300)][int]$SampleSeconds = 10,
    [ValidateRange(1, 20)][int]$Runs = 2,
    [switch]$Build
)

$ErrorActionPreference = 'Stop'
$inv = [System.Globalization.CultureInfo]::InvariantCulture
$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path

if ($Build) {
    Push-Location $repoRoot
    try {
        & cargo build --release -p calc-app
        if ($LASTEXITCODE -ne 0) { throw "cargo build --release -p calc-app failed ($LASTEXITCODE)" }
    }
    finally {
        Pop-Location
    }
}

$exePath = if ([System.IO.Path]::IsPathRooted($Exe)) { $Exe } else { Join-Path $repoRoot $Exe }
if (-not (Test-Path -LiteralPath $exePath -PathType Leaf)) {
    throw "Executable not found: $exePath (build with -Build or run cargo build --release -p calc-app first)"
}
$binary = Get-Item -LiteralPath $exePath
$sha256 = (Get-FileHash -Path $exePath -Algorithm SHA256).Hash.ToLowerInvariant()
$cores = [Environment]::ProcessorCount
$os = [Environment]::OSVersion.VersionString

Write-Host 'Mako Calculator idle measurement'
Write-Host "exe=$exePath"
Write-Host "binary_bytes=$($binary.Length) binary_sha256=$sha256"
Write-Host "os=$os logical_processors=$cores settle_ms=$SettleMs sample_seconds=$SampleSeconds runs=$Runs"

$cursorParked = $false
$savedCursor = $null
try {
    Add-Type -AssemblyName System.Windows.Forms
    $savedCursor = [System.Windows.Forms.Cursor]::Position
    [System.Windows.Forms.Cursor]::Position = New-Object System.Drawing.Point(2, 2)
    $cursorParked = $true
    Write-Host 'cursor=parked-at-2,2'
}
catch {
    Write-Warning "could not park the pointer: $($_.Exception.Message)"
}

try {
$results = @()
$failed = $false
$forcedTotal = $false

for ($run = 1; $run -le $Runs; $run++) {
    $proc = $null
    try {
        $proc = Start-Process -FilePath $exePath -PassThru
        Start-Sleep -Milliseconds $SettleMs
        if ($proc.HasExited) { throw "process exited before measurement (exit code $($proc.ExitCode))" }
        $proc.Refresh()
        $wsSettle = [double]$proc.WorkingSet64 / 1MB
        $privateSettle = [double]$proc.PrivateMemorySize64 / 1MB
        $peak = [double]$proc.PeakWorkingSet64 / 1MB
        $cpu0 = $proc.TotalProcessorTime.TotalSeconds

        $timer = [System.Diagnostics.Stopwatch]::StartNew()
        Start-Sleep -Seconds $SampleSeconds
        $timer.Stop()
        if ($proc.HasExited) { throw 'process exited during measurement' }
        $proc.Refresh()
        $wsEnd = [double]$proc.WorkingSet64 / 1MB
        $privateEnd = [double]$proc.PrivateMemorySize64 / 1MB
        $cpu1 = $proc.TotalProcessorTime.TotalSeconds
        $cpuSeconds = [Math]::Max(0.0, $cpu1 - $cpu0)
        $elapsed = $timer.Elapsed.TotalSeconds
        $pctOne = if ($elapsed -gt 0) { $cpuSeconds / $elapsed * 100.0 } else { 0.0 }
        $pctTotal = if ($elapsed -gt 0 -and $cores -gt 0) { $cpuSeconds / ($elapsed * $cores) * 100.0 } else { 0.0 }

        $forced = $false
        if (-not $proc.HasExited) {
            [void]$proc.CloseMainWindow()
            if (-not $proc.WaitForExit(5000)) {
                try { $proc.Kill($true) } catch { try { $proc.Kill() } catch { } }
                [void]$proc.WaitForExit(2000)
                $forced = $true
            }
        }
        $exited = $proc.HasExited
        $exitCode = if ($exited) { $proc.ExitCode } else { $null }
        if (-not $exited) { throw 'process did not exit after close/kill' }
        if ($forced) { $forcedTotal = $true }
        if (-not $forced -and $exitCode -ne 0) {
            $failed = $true
            Write-Warning "run $run exited with code $exitCode (not a clean exit)"
        }

        $r = [pscustomobject]@{
            Run = $run
            WsSettleMB = [Math]::Round($wsSettle, 2)
            WsEndMB = [Math]::Round($wsEnd, 2)
            PrivateSettleMB = [Math]::Round($privateSettle, 2)
            PrivateEndMB = [Math]::Round($privateEnd, 2)
            PeakMB = [Math]::Round($peak, 2)
            CpuSeconds = [Math]::Round($cpuSeconds, 4)
            CpuPctOneCore = [Math]::Round($pctOne, 3)
            CpuPctTotal = [Math]::Round($pctTotal, 3)
            ForcedClose = $forced
            ExitCode = $exitCode
        }
        $results += $r
        Write-Host ("run={0} working_set_after_settle_mb={1} working_set_after_sample_mb={2} private_after_settle_mb={3} private_after_sample_mb={4} peak_working_set_mb={5} cpu_seconds={6} cpu_pct_one_core={7} cpu_pct_total={8} forced_close={9} exit_code={10}" -f `
            $r.Run, $r.WsSettleMB.ToString('F2', $inv), $r.WsEndMB.ToString('F2', $inv), $r.PrivateSettleMB.ToString('F2', $inv), $r.PrivateEndMB.ToString('F2', $inv), $r.PeakMB.ToString('F2', $inv), $r.CpuSeconds.ToString('F4', $inv), $r.CpuPctOneCore.ToString('F3', $inv), $r.CpuPctTotal.ToString('F3', $inv), $r.ForcedClose, $r.ExitCode)
    }
    catch {
        $failed = $true
        Write-Warning "run $run failed: $($_.Exception.Message)"
    }
    finally {
        if ($proc) {
            if (-not $proc.HasExited) {
                $failed = $true
                $forcedTotal = $true
                try { $proc.Kill() } catch { }
                try { [void]$proc.WaitForExit(2000) } catch { }
                Write-Warning "run $run left a running process; killed it during cleanup"
            }
            $proc.Dispose()
        }
    }
}

if ($failed -or $forcedTotal -or $results.Count -ne $Runs) {
    Write-Host 'RESULT: FAIL'
    exit 1
}

$wsStats = $results | ForEach-Object { $_.WsEndMB } | Measure-Object -Minimum -Maximum -Average
$cpuStats = $results | ForEach-Object { $_.CpuPctOneCore } | Measure-Object -Maximum
$cpuTotalStats = $results | ForEach-Object { $_.CpuPctTotal } | Measure-Object -Maximum
$cpuSecStats = $results | ForEach-Object { $_.CpuSeconds } | Measure-Object -Maximum
$peakMax = ($results | ForEach-Object { $_.PeakMB } | Measure-Object -Maximum).Maximum
$within20 = $wsStats.Maximum -lt 20.0
Write-Host ("summary idle_working_set_mb min={0} max={1} avg={2} peak_max={3} cpu_seconds_max={4} cpu_pct_one_core_max={5} cpu_pct_total_max={6} within_20mb_target={7}" -f `
    ([Math]::Round($wsStats.Minimum, 2)).ToString('F2', $inv), ([Math]::Round($wsStats.Maximum, 2)).ToString('F2', $inv), ([Math]::Round($wsStats.Average, 2)).ToString('F2', $inv), ([Math]::Round($peakMax, 2)).ToString('F2', $inv), ([Math]::Round($cpuSecStats.Maximum, 4)).ToString('F4', $inv), ([Math]::Round($cpuStats.Maximum, 3)).ToString('F3', $inv), ([Math]::Round($cpuTotalStats.Maximum, 3)).ToString('F3', $inv), $within20)
Write-Host 'RESULT: OK'
}
finally {
    if ($cursorParked -and $savedCursor) {
        [System.Windows.Forms.Cursor]::Position = $savedCursor
    }
}
