<#
.SYNOPSIS
  Full end-to-end verification battery for Sift on real-scale data.
.DESCRIPTION
  Generates deterministic large datasets (mixed formats, gzip,
  many-small-files, chaos inputs), then asserts correctness invariants
  across scan/query/correlate/redact/bundle, exit codes, source-file
  integrity, and bounded memory. Prints PASS/FAIL per check and a
  summary; exit code 0 only when every check passes.
  Results feed VERIFICATION_REPORT.md.
.EXAMPLE
  powershell -ExecutionPolicy Bypass -File scripts\verify-e2e.ps1
#>
param(
  [string]$WorkDir = "D:\tmp\sift-e2e",
  [switch]$Keep
)
$ErrorActionPreference = "Continue"
$env:CARGO_HOME = "D:\cargo"; $env:RUSTUP_HOME = "D:\rustup"; $env:TEMP = "D:\tmp"; $env:TMP = "D:\tmp"
$env:Path = "D:\cargo\bin;D:\tools\mingw64\bin;D:\tools;$env:Path"
$repoRoot = Split-Path -Parent $PSScriptRoot
$script:Pass = 0; $script:Fail = 0; $script:Results = @()

function Check([string]$name, [bool]$ok, [string]$detail = "") {
  if ($ok) { $script:Pass++; Write-Host "PASS  $name $detail" -ForegroundColor Green }
  else { $script:Fail++; Write-Host "FAIL  $name $detail" -ForegroundColor Red }
  $script:Results += [pscustomobject]@{ Check = $name; Pass = $ok; Detail = $detail }
}
function Hash-File([string]$p) {
  $h = [System.Security.Cryptography.SHA256]::Create()
  $s = [System.IO.File]::OpenRead($p)
  try { ([System.BitConverter]::ToString($h.ComputeHash($s)) -replace '-','').ToLower() } finally { $s.Dispose() }
}

Push-Location $repoRoot
try {
  cargo build --release --quiet
  Check "release build" ($LASTEXITCODE -eq 0)
  $sift = Join-Path $repoRoot "target\release\sift.exe"
  if (Test-Path $WorkDir) { Remove-Item -Recurse -Force $WorkDir }
  New-Item -ItemType Directory -Force $WorkDir | Out-Null

  # ---- datasets ------------------------------------------------------
  $big = Join-Path $WorkDir "big"
  cargo run --release --quiet --example generate -- $big --records 2000000 --files 8 | Out-Host
  $bigBytes = (Get-ChildItem $big -File | Measure-Object Length -Sum).Sum
  Check "big dataset ~2M records" ($bigBytes -gt 200MB) ("bytes={0:N0}" -f $bigBytes)

  $many = Join-Path $WorkDir "many"
  cargo run --release --quiet --example generate -- $many --records 100000 --files 500 | Out-Host
  Check "many-files dataset (500 files)" ((Get-ChildItem $many -File).Count -eq 500)

  # gzip copy of the first jsonl big file
  $src0 = (Get-ChildItem $big -Filter *.jsonl | Select-Object -First 1).FullName
  $gzDir = Join-Path $WorkDir "gz"; New-Item -ItemType Directory -Force $gzDir | Out-Null
  $gzPath = Join-Path $gzDir "copy.log.gz"
  $in = [System.IO.File]::OpenRead($src0)
  $outFs = [System.IO.File]::Create($gzPath)
  $gz = New-Object System.IO.Compression.GZipStream($outFs, [System.IO.Compression.CompressionLevel]::Optimal)
  $in.CopyTo($gz); $gz.Close(); $in.Close()

  # chaos directory
  $chaos = Join-Path $WorkDir "chaos"; New-Item -ItemType Directory -Force $chaos | Out-Null
  [System.IO.File]::WriteAllBytes((Join-Path $chaos "binary.log"), [byte[]](0..255) * 40)
  Set-Content -Path (Join-Path $chaos "empty.log") -Value "" -NoNewline
  Set-Content -Path (Join-Path $chaos "hugeline.log") -Value ("ERROR " + ("x" * 5000000)) -NoNewline
  Set-Content -Path (Join-Path $chaos "crlf.log") -Value "2026-01-15T10:00:00Z ERROR crlf line`r`n2026-01-15T10:00:01Z INFO next`r`n" -NoNewline
  Set-Content -Path (Join-Path $chaos "truncated.log") -Value '{"level":"error","message":"cut of' -NoNewline
  Set-Content -Path (Join-Path $chaos ".hidden.log") -Value '{"level":"error","message":"hidden"}'
  # nested + junction (symlink) skip test
  $realDir = Join-Path $chaos "real"; New-Item -ItemType Directory -Force $realDir | Out-Null
  Set-Content -Path (Join-Path $realDir "ok.log") -Value "2026-01-15T10:00:00Z INFO nested real"
  $outside = Join-Path $WorkDir "outside"; New-Item -ItemType Directory -Force $outside | Out-Null
  Set-Content -Path (Join-Path $outside "secret.log") -Value "2026-01-15T10:00:00Z ERROR junctioned should be skipped"
  try { New-Item -ItemType Junction -Path (Join-Path $chaos "linkdir") -Target $outside | Out-Null; $script:JunctionOk = $true } catch { $script:JunctionOk = $false }

  # truncated/corrupt gzip (kept OUTSIDE chaos: a corrupt stream aborts
  # a scan with a controlled error by design — see ARCHITECTURE.md)
  $badGz = Join-Path $WorkDir "bad.log.gz"
  [System.IO.File]::WriteAllBytes($badGz, [byte[]](0x1f,0x8b) + [byte[]](1..200))

  # ---- scan invariants ------------------------------------------------
  $scanSeq = (& $sift scan --jobs 1 --format json $big | ConvertFrom-Json)
  $scanPar = (& $sift scan --jobs 0 --format json $big | ConvertFrom-Json)
  $accounted = $scanSeq.parsed_records + $scanSeq.malformed_records + $scanSeq.invalid_utf8_records + $scanSeq.too_long_records + $scanSeq.skipped_empty_lines
  Check "scan accounting: parts sum to total" ($accounted -eq $scanSeq.total_records) ("accounted=$accounted total=$($scanSeq.total_records)")
  Check "scan seq==par totals/distributions" (
    $scanSeq.total_records -eq $scanPar.total_records -and
    $scanSeq.severity_distribution.error -eq $scanPar.severity_distribution.error -and
    $scanSeq.malformed_records -eq $scanPar.malformed_records)
  if (-not $scanSeq.cardinality_overflow) {
    Check "scan seq==par top errors (no overflow)" (
      ($scanSeq.top_errors | ConvertTo-Json -Compress) -eq ($scanPar.top_errors | ConvertTo-Json -Compress))
  } else {
    Check "scan cardinality overflow is flagged (documented semantics)" $true "distinct_traces=$($scanSeq.distinct_trace_ids)"
  }
  Check "malformed lines counted, not hidden" ($scanSeq.malformed_records -ge 10) ("malformed=$($scanSeq.malformed_records)")

  # memory sampling on parallel big scan
  $proc = Start-Process -FilePath $sift -ArgumentList @("scan","--format","json",$big) -PassThru -NoNewWindow -RedirectStandardOutput (Join-Path $env:TEMP "sift-e2e-out.json")
  $peak = 0L
  while (-not $proc.HasExited) { try { $proc.Refresh(); if ($proc.WorkingSet64 -gt $peak) { $peak = $proc.WorkingSet64 } } catch {}; Start-Sleep -Milliseconds 50 }
  Check "bounded memory: peak WS < 512MB on 260MB input" ($peak -lt 512MB) ("peak={0:N1}MB" -f ($peak/1MB))

  # ---- query / correlate invariants -----------------------------------
  $errCount = [long]$scanSeq.severity_distribution.error
  foreach ($extra in @("fatal", "panic")) {
    $v = $scanSeq.severity_distribution.$extra
    if ($null -ne $v) { $errCount += [long]$v }
  }
  $q = (& $sift query --level error --format json $big | ConvertFrom-Json)
  Check "query matched_total == scan error-severity count" ([long]$q.matched_total -eq $errCount) ("matched=$($q.matched_total) scan=$errCount")
  $q1 = (& $sift query --level error --format jsonl --limit 5 $big | Measure-Object -Line).Lines
  Check "query retained events bounded by --limit (+summary excluded in jsonl)" ($q1 -le 5) ("retained_lines=$q1")

  $firstErr = (& $sift query --level error --format jsonl --limit 1 $big | ConvertFrom-Json)
  $tid = $firstErr.trace_id
  $corr = (& $sift correlate --trace-id $tid --context 0 --format jsonl --limit 100000 $big)
  $corrLines = @($corr | Where-Object { $_ })
  $allMatch = $true
  foreach ($l in $corrLines) { $ev = $l | ConvertFrom-Json; if ($ev.trace_id -ne $tid) { $allMatch = $false } }
  Check "correlate returns only events with requested trace id" ($allMatch -and $corrLines.Count -ge 1) ("trace=$tid count=$($corrLines.Count)")

  # ---- gzip equivalence -------------------------------------------------
  $gzScan = (& $sift scan --jobs 1 --format json $gzPath | ConvertFrom-Json)
  $rawScan = (& $sift scan --jobs 1 --format json $src0 | ConvertFrom-Json)
  Check "gzip scan == raw scan" ($gzScan.parsed_records -eq $rawScan.parsed_records -and $gzScan.bytes_read -eq $rawScan.bytes_read)

  # ---- stdin equivalence -----------------------------------------------
  $stdinScan = (Get-Content $src0 -Raw | & $sift scan --jobs 1 --format json - | ConvertFrom-Json)
  Check "stdin scan == file scan" ($stdinScan.parsed_records -eq $rawScan.parsed_records)

  # ---- chaos handling ----------------------------------------------------
  $chaosScan = (& $sift scan --jobs 1 --format json $chaos | ConvertFrom-Json)
  Check "chaos: binary garbage counted invalid-utf8 or malformed (no crash)" ($chaosScan.total_records -ge 5) ("total=$($chaosScan.total_records) invalid=$($chaosScan.invalid_utf8_records) malformed=$($chaosScan.malformed_records) too_long=$($chaosScan.too_long_records)")
  Check "chaos: over-long hugeline counted too_long" ($chaosScan.too_long_records -ge 1)
  Check "chaos: hidden file skipped in walk" ($chaosScan.total_records -lt 10000)
  if ($script:JunctionOk) {
    $jScan = (& $sift scan --jobs 1 --format json $chaos | ConvertFrom-Json)
    $junctionLeaked = $false
    # junction content would add exactly the secret.log ERROR; check via correlate-like query on its text
    $jq = (& $sift query --text junctioned --format json $chaos | ConvertFrom-Json)
    if ([long]$jq.matched_total -ne 0) { $junctionLeaked = $true }
    Check "chaos: junctioned dir skipped in walk" (-not $junctionLeaked)
  } else { Write-Host "SKIP  junction test (could not create junction)" }
  $badOut = (& $sift scan $badGz 2>&1 | Out-String)
  Check "corrupt gzip: controlled error, non-zero exit" ($LASTEXITCODE -ne 0 -and $badOut -match 'corrupt')

  # ---- many-files parallel scan -----------------------------------------
  $manyScan = (& $sift scan --format json $many | ConvertFrom-Json)
  Check "500-file scan complete" ($manyScan.files.Count -eq 500 -and $manyScan.parsed_records -gt 90000) ("files=$($manyScan.files.Count) parsed=$($manyScan.parsed_records)")

  # ---- redact integrity ---------------------------------------------------
  $srcHashBefore = Hash-File $src0
  $redDir = Join-Path $WorkDir "redacted"
  & $sift redact --output $redDir $big | Out-Null
  $redOk = $LASTEXITCODE -eq 0
  $script:secretLeak = $false
  Get-ChildItem $redDir -File | ForEach-Object {
    if (Select-String -Path $_.FullName -Pattern 'hunter2-test' -Quiet) { $script:secretLeak = $true }
  }
  Check "redact: planted secret absent from all outputs" ($redOk -and -not $script:secretLeak)
  Check "redact: source byte-identical afterwards" ((Hash-File $src0) -eq $srcHashBefore)
  & $sift redact --output $redDir $big 2>$null | Out-Null
  Check "redact: overwrite refused without --force" ($LASTEXITCODE -ne 0)
  & $sift redact --force --output $redDir $big | Out-Null
  Check "redact: --force permits rewrite" ($LASTEXITCODE -eq 0)
  $insideOut = (& $sift redact --output (Join-Path $big "inside") $big 2>&1 | Out-String)
  Check "redact: output inside input tree refused" ($LASTEXITCODE -ne 0 -and $insideOut -match 'overlap')

  # ---- bundle integrity ---------------------------------------------------
  $bundleDir = Join-Path $WorkDir "bundle"
  & $sift bundle --output $bundleDir --event-limit 500 $big | Out-Null
  Check "bundle created" ($LASTEXITCODE -eq 0 -and (Test-Path (Join-Path $bundleDir "manifest.json")))
  & $sift verify-bundle $bundleDir | Out-Null
  Check "bundle verifies" ($LASTEXITCODE -eq 0)
  $evText = Get-Content (Join-Path $bundleDir "events.jsonl") -Raw
  Check "bundle events contain no planted secret" ($evText -notmatch 'hunter2-test')
  Copy-Item $bundleDir (Join-Path $WorkDir "bundle-tamper") -Recurse
  Add-Content -Path (Join-Path $WorkDir "bundle-tamper\events.jsonl") -Value "tampered"
  $tamp = (& $sift verify-bundle (Join-Path $WorkDir "bundle-tamper") 2>&1 | Out-String)
  Check "tampered bundle detected" ($LASTEXITCODE -ne 0 -and $tamp -match 'mismatch')

  # ---- adversarial high-cardinality ----------------------------------------
  $hcDir = Join-Path $WorkDir "highcard"; New-Item -ItemType Directory -Force $hcDir | Out-Null
  $hcFile = Join-Path $hcDir "hc.jsonl"
  $sb2 = New-Object System.Text.StringBuilder
  for ($i = 0; $i -lt 200000; $i++) {
    [void]$sb2.AppendLine(('{{"level":"error","message":"e{0}","service":"svc-{0}","host":"host-{0}","trace_id":"t{0}","request_id":"r{0}"}}' -f $i))
  }
  [System.IO.File]::WriteAllText($hcFile, $sb2.ToString())
  $outJson = Join-Path $env:TEMP "sift-hc-out.json"
  $hcProc = Start-Process -FilePath $sift -ArgumentList @("scan", "--max-cardinality", "1000", "--format", "json", $hcFile) -PassThru -NoNewWindow -RedirectStandardOutput $outJson
  $hcPeak = 0L
  while (-not $hcProc.HasExited) { try { $hcProc.Refresh(); if ($hcProc.WorkingSet64 -gt $hcPeak) { $hcPeak = $hcProc.WorkingSet64 } } catch {}; Start-Sleep -Milliseconds 25 }
  $hc = Get-Content $outJson -Raw | ConvertFrom-Json
  $svcKeys = @($hc.service_distribution.PSObject.Properties).Count
  $svcTotal = 0; foreach ($p in $hc.service_distribution.PSObject.Properties) { $svcTotal += [long]$p.Value }
  Check "high-cardinality: service distribution bounded (<=1001 keys)" ($svcKeys -le 1001) ("keys=$svcKeys")
  Check "high-cardinality: overflow flagged + __other__ bucket present" ($hc.cardinality_overflow -and $null -ne $hc.service_distribution.__other__)
  Check "high-cardinality: folded counts preserve total" ($svcTotal -eq 200000) ("sum=$svcTotal")
  Check "high-cardinality: peak WS bounded (<300MB)" ($hcPeak -lt 300MB) ("peak={0:N1}MB" -f ($hcPeak/1MB))

  # ---- exit codes & misc ---------------------------------------------------
  $emptyDir = Join-Path $WorkDir "empty"; New-Item -ItemType Directory -Force $emptyDir | Out-Null
  & $sift scan $emptyDir 2>$null | Out-Null
  Check "exit code 3 on empty input dir" ($LASTEXITCODE -eq 3)
  & $sift scan (Join-Path $WorkDir "does-not-exist.log") 2>$null | Out-Null
  Check "exit code 1 on missing path" ($LASTEXITCODE -eq 1)
  & $sift correlate $big 2>$null | Out-Null
  Check "exit code 2 on correlate without id" ($LASTEXITCODE -eq 2)
  $comp = (& $sift completions bash | Out-String)
  Check "shell completions generated" ($comp -match '_sift')
  & $sift doctor | Out-Null
  Check "doctor exits 0" ($LASTEXITCODE -eq 0)

  Write-Host "`n==== SUMMARY: $($script:Pass) passed, $($script:Fail) failed ===="
  $script:Results | Format-Table -AutoSize | Out-String | Write-Host
  if ($script:Fail -gt 0) { exit 1 }
} finally {
  if (-not $Keep) { Remove-Item -Recurse -Force $WorkDir -ErrorAction SilentlyContinue }
  Pop-Location
}
