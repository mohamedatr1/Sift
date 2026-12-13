<#
.SYNOPSIS
  Regenerates all_project_sift.md — the entire project (docs + codebase)
  in a single Markdown file, excluding caches, build output and temp files.
.DESCRIPTION
  Walks the repository in deterministic sorted order, skipping:
    - directories: .git, target (any depth), fuzz/target, node_modules,
      __pycache__, .cache, .idea, tmp, temp
    - files: the output file itself, binaries (*.exe/.dll/.so/.o/.pdb/…),
      archives (*.zip/.gz/…), and any file > 2 MB (noted, not dumped)
  Each file becomes a fenced code block under its repo-relative path
  heading. Fence length adapts if a file contains ``` sequences.
.EXAMPLE
  powershell -ExecutionPolicy Bypass -File scripts\generate-all-project.ps1
#>
param(
  [string]$Output = "",
  [string]$Root = ""
)
$ErrorActionPreference = "Stop"

if (-not $Root) { $Root = Split-Path -Parent $PSScriptRoot }
$Root = (Resolve-Path $Root).Path
if (-not $Output) { $Output = Join-Path $Root "all_project_sift.md" }
$OutputFull = [System.IO.Path]::GetFullPath($Output)

$ExcludeDirs = @('.git', 'target', 'node_modules', '__pycache__', '.cache', '.idea', '.vscode', 'tmp', 'temp', 'demo-logs', 'demo-out')
$ExcludeExt = @('.exe','.dll','.so','.dylib','.o','.obj','.pdb','.ilk','.exp','.lib','.zip','.gz','.tgz','.7z','.png','.jpg','.jpeg','.gif','.ico','.woff','.woff2','.ttf','.pdf','.bin','.snupkg','.nupkg')
$MaxBytes = 2MB

function Test-Binary([string]$path) {
  $ext = [System.IO.Path]::GetExtension($path).ToLowerInvariant()
  if ($ExcludeExt -contains $ext) { return $true }
  $bytes = [System.IO.File]::ReadAllBytes($path)
  $check = [Math]::Min($bytes.Length, 8192)
  for ($i = 0; $i -lt $check; $i++) { if ($bytes[$i] -eq 0) { return $true } }
  return $false
}

function Get-Fence([string]$content) {
  $maxRun = 0; $run = 0
  foreach ($ch in $content.ToCharArray()) {
    if ($ch -eq '`') { $run++; if ($run -gt $maxRun) { $maxRun = $run } } else { $run = 0 }
  }
  return ('`' * [Math]::Max(3, $maxRun + 1))
}

function Get-Lang([string]$path) {
  switch ([System.IO.Path]::GetExtension($path).ToLowerInvariant()) {
    '.rs' { 'rust' } '.md' { 'markdown' } '.toml' { 'toml' } '.yml' { 'yaml' }
    '.yaml' { 'yaml' } '.ps1' { 'powershell' } '.sh' { 'bash' } '.py' { 'python' }
    '.json' { 'json' } '.lock' { 'toml' } '.log' { 'log' } '.txt' { 'text' }
    default { '' }
  }
}

$allFiles = Get-ChildItem -Path $Root -Recurse -File -Force | Where-Object {
  $rel = $_.FullName.Substring($Root.Length + 1)
  $parts = $rel -split '[\\/]'
  -not ($parts | Where-Object { $ExcludeDirs -contains $_ }) -and
  $_.FullName -ne $OutputFull
} | Sort-Object FullName

$sb = New-Object System.Text.StringBuilder
[void]$sb.AppendLine('# Sift — complete project (docs + codebase)')
[void]$sb.AppendLine('')
[void]$sb.AppendLine("Generated: $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss zzz') by scripts/generate-all-project.ps1")
[void]$sb.AppendLine("Files included: $($allFiles.Count) (caches/temp/build output excluded: .git/, target/, node_modules/, __pycache__/, .cache/, tmp/)")
[void]$sb.AppendLine('')
[void]$sb.AppendLine('## Contents')
foreach ($f in $allFiles) {
  $rel = $f.FullName.Substring($Root.Length + 1) -replace '\\', '/'
  [void]$sb.AppendLine("- ``$rel``")
}
[void]$sb.AppendLine('')

$included = 0; $skipped = 0
foreach ($f in $allFiles) {
  $rel = $f.FullName.Substring($Root.Length + 1) -replace '\\', '/'
  [void]$sb.AppendLine("## $rel")
  [void]$sb.AppendLine('')
  if ($f.Length -gt $MaxBytes) {
    [void]$sb.AppendLine("_Skipped: file is $([Math]::Round($f.Length/1MB,2)) MB (limit 2 MB)._")
    [void]$sb.AppendLine('')
    $skipped++; continue
  }
  if (Test-Binary $f.FullName) {
    [void]$sb.AppendLine("_Binary file omitted ($($f.Length) bytes)._")
    [void]$sb.AppendLine('')
    $skipped++; continue
  }
  $content = [System.IO.File]::ReadAllText($f.FullName) -replace "`r`n", "`n"
  $fence = Get-Fence $content
  $lang = Get-Lang $f.FullName
  [void]$sb.AppendLine("$fence$lang")
  [void]$sb.AppendLine($content.TrimEnd("`n"))
  [void]$sb.AppendLine($fence)
  [void]$sb.AppendLine('')
  $included++
}

[System.IO.File]::WriteAllText($OutputFull, $sb.ToString(), (New-Object System.Text.UTF8Encoding $false))
Write-Host "Wrote $OutputFull"
Write-Host "included=$included skipped=$skipped total=$($allFiles.Count) size=$((Get-Item $OutputFull).Length) bytes"
