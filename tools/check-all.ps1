param(
  [switch]$SkipRelease,
  [switch]$Ui
)

$ErrorActionPreference = "Stop"
$env:PATH = "C:\Users\AvadaGroup\.cargo\bin;$env:PATH"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$results = [System.Collections.Generic.List[object]]::new()

function Invoke-Step {
  param([string]$Name, [scriptblock]$Action)
  Write-Host "==> $Name" -ForegroundColor Cyan
  $global:LASTEXITCODE = 0
  $sw = [System.Diagnostics.Stopwatch]::StartNew()
  & $Action
  if ($LASTEXITCODE -ne 0) { throw "Step failed (exit $LASTEXITCODE): $Name" }
  $sw.Stop()
  $secs = [math]::Round($sw.Elapsed.TotalSeconds, 1)
  $results.Add([pscustomobject]@{ Step = $Name; Status = "PASS"; Seconds = $secs })
  Write-Host "PASS $Name ($secs s)" -ForegroundColor Green
}

try {
  Invoke-Step "cargo test --workspace" { cargo test --workspace }
  Invoke-Step "tools/build-wasm.ps1" { & "$root\tools\build-wasm.ps1" }
  Invoke-Step "node tests/wasm_abi.mjs" { node tests/wasm_abi.mjs }
  if (-not $SkipRelease) {
    Invoke-Step "cargo build --release -p aether-cli -p aether-server" { cargo build --release -p aether-cli -p aether-server }
  }
  if ($Ui) {
    Invoke-Step "node tests/ui_e2e.mjs" { node tests/ui_e2e.mjs }
  }
} catch {
  Write-Host "FAIL: $($_.Exception.Message)" -ForegroundColor Red
  if ($results.Count -gt 0) { $results | Format-Table -AutoSize }
  exit 1
}

Write-Host ""
$results | Format-Table -AutoSize
Write-Host "ALL CHECKS PASSED ($($results.Count) steps)" -ForegroundColor Green
