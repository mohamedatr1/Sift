<#
.SYNOPSIS
  Portfolio demo: generates a deterministic multi-service dataset and
  walks through scan -> query -> correlate -> incidents -> redact ->
  bundle -> verify with Sift. All data is synthetic (planted fake
  secrets only). See PORTFOLIO_DEMO_GUIDE.md.
.EXAMPLE
  powershell -ExecutionPolicy Bypass -File scripts\demo.ps1
#>
$ErrorActionPreference = "Continue"
$repoRoot = Split-Path -Parent $PSScriptRoot
$env:RUSTUP_HOME = "D:\rustup"; $env:CARGO_HOME = "D:\cargo"
$env:Path = "D:\cargo\bin;D:\tools\mingw64\bin;$env:Path"
$logsDir = Join-Path $repoRoot "demo-logs"
$outDir  = Join-Path $repoRoot "demo-out"

function Resolve-Sift {
  $cmd = Get-Command sift -ErrorAction SilentlyContinue
  if ($cmd) { return $cmd.Source }
  $built = Join-Path $repoRoot "target\release\sift.exe"
  if (Test-Path $built) { return $built }
  return $null
}
$sift = Resolve-Sift
if (-not $sift) {
  Write-Host "sift binary not found on PATH or target/release - build it first: cargo build --release" -ForegroundColor Red
  exit 1
}
Write-Host "== Sift portfolio demo ==" -ForegroundColor Cyan
Write-Host "binary: $sift"

function Step([string]$title, [scriptblock]$body) {
  Write-Host "`n--- $title ---" -ForegroundColor Cyan
  $sw = [System.Diagnostics.Stopwatch]::StartNew()
  & $body
  $sw.Stop()
  Write-Host ("[{0:N2}s]" -f $sw.Elapsed.TotalSeconds) -ForegroundColor DarkGray
}

Push-Location $repoRoot
try {
  Step "1. doctor" { & $sift doctor | Select-Object -First 4 }

  Step "2. generate deterministic demo dataset (examples/demo_data.rs)" {
    if (Test-Path $logsDir) { Remove-Item -Recurse -Force $logsDir }
    cargo run --quiet --release --example demo_data -- $logsDir
    Get-ChildItem $logsDir -File | ForEach-Object { "  $($_.Name) ($($_.Length) bytes)" }
  }

  Step "3. scan (human summary)" { & $sift scan $logsDir }

  Step "4. scan (JSON totals)" {
    $j = (& $sift scan --format json $logsDir | ConvertFrom-Json)
    "  total=$($j.total_records) parsed=$($j.parsed_records) malformed=$($j.malformed_records) distinct_traces=$($j.distinct_trace_ids)"
  }

  Step "5. query errors from payments" {
    & $sift query $logsDir --level error --service payments --format jsonl --limit 3
    "  (first 3 of the payments errors; plain-text service parsed from [payments])"
  }

  Step "6a. correlate structured trace demo-trace-0001 (jsonl + logfmt)" {
    & $sift correlate $logsDir --trace-id demo-trace-0001 --context 0
  }
  Step "6b. same trace mentioned in plain-text payments lines (--text)" {
    & $sift query $logsDir --text demo-trace-0001 --format jsonl
  }

  Step "7. incidents (candidate error-burst windows)" { & $sift incidents $logsDir }

  Step "8. redact with examples/privacy.yaml (sources untouched)" {
    if (Test-Path $outDir) { Remove-Item -Recurse -Force $outDir }
    & $sift redact $logsDir --policy examples/privacy.yaml --output (Join-Path $outDir "sanitized")
    $hits = @(Get-ChildItem (Join-Path $outDir "sanitized") -File |
      Select-String -Pattern 'hunter2-test|demo-secret-key|demo-token')
    if ($hits.Count -gt 0) { Write-Host "  FAIL: planted secret survived redaction" -ForegroundColor Red }
    else { Write-Host "  PASS: no planted secret in sanitized output" -ForegroundColor Green }
  }

  Step "9. bundle + verify" {
    & $sift bundle $logsDir --policy examples/privacy.yaml --output (Join-Path $outDir "incident")
    & $sift verify-bundle (Join-Path $outDir "incident")
    Get-ChildItem (Join-Path $outDir "incident") -File | ForEach-Object { "  $($_.Name)" }
  }

  Write-Host "`nDemo complete. Outputs in $outDir (sanitized/ + incident/). Re-run anytime; dataset is deterministic." -ForegroundColor Green
} finally { Pop-Location }
