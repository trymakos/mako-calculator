param(
    [int]$MaxLines = 500
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$forbiddenDeps = @("windows", "windows-sys", "winapi", "wayland-client", "x11rb", "wgpu", "tiny-skia", "softbuffer", "winit")
$failed = $false

$rsFiles = Get-ChildItem -Path $root -Recurse -Filter "*.rs" -ErrorAction SilentlyContinue |
    Where-Object { $_.FullName -notmatch "[\\/]target[\\/]" }

foreach ($file in $rsFiles) {
    $lineCount = (Get-Content -Path $file.FullName | Measure-Object -Line).Lines
    if ($lineCount -gt $MaxLines) {
        Write-Host "[FAIL] Max line limit ($MaxLines): $($file.FullName) has $lineCount lines" -ForegroundColor Red
        $failed = $true
    }
}

$crateRoots = Get-ChildItem -Path (Join-Path $root "crates") -Recurse -Include "lib.rs", "main.rs" -ErrorAction SilentlyContinue |
    Where-Object { $_.FullName -notmatch "[\\/]target[\\/]" }

foreach ($entry in $crateRoots) {
    $content = Get-Content -Path $entry.FullName -Raw
    if ($content -notmatch '#!\[forbid\(unsafe_code\)\]') {
        Write-Host "[FAIL] Missing #![forbid(unsafe_code)] in $($entry.FullName)" -ForegroundColor Red
        $failed = $true
    }
}

$manifests = Get-ChildItem -Path $root -Recurse -Filter "Cargo.toml" -ErrorAction SilentlyContinue |
    Where-Object { $_.FullName -notmatch "[\\/]target[\\/]" }

foreach ($manifest in $manifests) {
    $lines = Get-Content -Path $manifest.FullName
    foreach ($dep in $forbiddenDeps) {
        $pattern = "^\s*" + [regex]::Escape($dep) + "\s*="
        if ($lines | Where-Object { $_ -match $pattern }) {
            Write-Host "[FAIL] Forbidden direct dependency '$dep' in $($manifest.FullName)" -ForegroundColor Red
            $failed = $true
        }
    }
}

if ($failed) {
    exit 1
}

Write-Host "[OK] Structural rules passed ($($rsFiles.Count) Rust files, $($manifests.Count) Cargo manifests checked)." -ForegroundColor Green
