<#
.SYNOPSIS
  Reproducible benchmark driver for Sift (Windows/PowerShell).
.DESCRIPTION
  Generates a deterministic dataset, times sift scan (sequential vs
  parallel), sift query, and — when available — fair ripgrep/jq
  equivalents. Missing tools are reported as SKIPPED, never faked.
  Peak working set of the sift scan process is sampled.
.EXAMPLE
  powershell -ExecutionPolicy Bypass -File scripts\benchmark.ps1 -Records 1000000
#>
param(
  [string]$WorkDir = "D:\tmp\sift-bench-data",
  [int]$Records = 1000000,
  [int]$Files = 4
)
$ErrorActionPreference = "Continue"
$repoRoot = Split-Path -Parent $PSScriptRoot
$env:CARGO_HOME = "D:\cargo"; $env:RUSTUP_HOME = "D:\rustup"
$env:Path = "D:\cargo\bin;D:\tools\mingw64\bin;D:\tools;$env:Path"

Push-Location $repoRoot
try {
  cargo build --release --quiet
  if ($LASTEXITCODE -ne 0) { throw "release build failed" }
  cargo run --release --quiet --example generate -- $WorkDir --records $Records --files $Files | Out-Host

  $sift = Join-Path $repoRoot "target\release\sift.exe"
  $bytes = (Get-ChildItem $WorkDir -File | Measure-Object Length -Sum).Sum
  Write-Host "`nDataset: $WorkDir  bytes=$bytes records=$Records files=$Files"

  function Time-Sift([string]$label, [string[]]$argsList, [int]$runs = 3) {
    $best = [double]::MaxValue
    for ($i = 0; $i -lt $runs; $i++) {
      $sw = [System.Diagnostics.Stopwatch]::StartNew()
      & $sift @argsList > $null
      $sw.Stop()
      if ($sw.Elapsed.TotalSeconds -lt $best) { $best = $sw.Elapsed.TotalSeconds }
    }
    $mbps = if ($best -gt 0) { ($bytes / 1MB) / $best } else { 0 }
    Write-Host ("{0,-28} best={1,7:N3}s  throughput={2,8:N1} MB/s" -f $label, $best, $mbps)
    return $best
  }

  Write-Host "`n--- sift (release) ---"
  Time-Sift "scan seq (jobs=1)" @("scan", "--jobs", "1", "--format", "json", $WorkDir)
  Time-Sift "scan par (jobs=0)" @("scan", "--jobs", "0", "--format", "json", $WorkDir)
  Time-Sift "query level=error" @("query", "--level", "error", "--format", "jsonl", $WorkDir)

  # Peak working-set sampling for one parallel scan.
  $proc = Start-Process -FilePath $sift -ArgumentList @("scan", "--format", "json", $WorkDir) -PassThru -NoNewWindow -RedirectStandardOutput "$env:TEMP\sift-bench-out.json"
  $peak = 0L
  while (-not $proc.HasExited) {
    try { $proc.Refresh(); if ($proc.WorkingSet64 -gt $peak) { $peak = $proc.WorkingSet64 } } catch { }
    Start-Sleep -Milliseconds 50
  }
  Write-Host ("scan par peak working set (sampled): {0:N1} MB" -f ($peak / 1MB))

  Write-Host "`n--- external comparisons (when available) ---"
  $jsonlFiles = Get-ChildItem $WorkDir -Filter *.jsonl -File
  $rg = Get-Command rg -ErrorAction SilentlyContinue
  if ($rg -and $jsonlFiles) {
    $best = [double]::MaxValue
    for ($i = 0; $i -lt 3; $i++) {
      $sw = [System.Diagnostics.Stopwatch]::StartNew()
      & rg -c '\"level\":\"error\"' $WorkDir > $null
      $sw.Stop(); if ($sw.Elapsed.TotalSeconds -lt $best) { $best = $sw.Elapsed.TotalSeconds }
    }
    Write-Host ("{0,-28} best={1,7:N3}s  (substring count; see PERFORMANCE.md caveats)" -f "ripgrep -c level-error", $best)
  } else { Write-Host "ripgrep: SKIPPED (not installed)" }

  $jq = Get-Command jq -ErrorAction SilentlyContinue
  if ($jq) {
    # Dedicated clean single-file JSONL dataset (no malformed lines),
    # equal work for jq and sift: emit every record whose level==error.
    # The filter goes through a file to avoid PowerShell quote mangling.
    $jqDir = "$WorkDir-jq"
    cargo run --release --quiet --example generate -- $jqDir --records 200000 --files 1 --format jsonl --clean | Out-Host
    $f0 = (Get-ChildItem $jqDir -Filter *.jsonl -File | Select-Object -First 1).FullName
    $filterFile = Join-Path $env:TEMP "sift-bench-filter.jq"
    Set-Content -Path $filterFile -Value 'select(.level=="error")' -Encoding Ascii
    $best = [double]::MaxValue
    for ($i = 0; $i -lt 3; $i++) {
      $sw = [System.Diagnostics.Stopwatch]::StartNew()
      & jq -c -f $filterFile $f0 > $null
      $sw.Stop(); if ($sw.Elapsed.TotalSeconds -lt $best) { $best = $sw.Elapsed.TotalSeconds }
    }
    Write-Host ("{0,-28} best={1,7:N3}s  (200k-record jsonl, 1 file)" -f "jq select level=error", $best)
    $best = [double]::MaxValue
    for ($i = 0; $i -lt 3; $i++) {
      $sw = [System.Diagnostics.Stopwatch]::StartNew()
      & $sift query --level error --format jsonl $f0 > $null
      $sw.Stop(); if ($sw.Elapsed.TotalSeconds -lt $best) { $best = $sw.Elapsed.TotalSeconds }
    }
    Write-Host ("{0,-28} best={1,7:N3}s  (same file, level>=error)" -f "sift query (1 file)", $best)
  } else { Write-Host "jq: SKIPPED (not installed)" }

  Write-Host "`nVersions: rg=$(if ($rg) { (& rg --version | Select-Object -First 1) } else { 'n/a' }) jq=$(if ($jq) { (& jq --version) } else { 'n/a' })"
} finally { Pop-Location }
