$ErrorActionPreference = "Stop"

$cargoBin = if ($env:CARGO_HOME) { Join-Path $env:CARGO_HOME "bin" } else { Join-Path $HOME ".cargo\bin" }
if ((Test-Path $cargoBin) -and ($env:PATH -notlike "*$cargoBin*")) {
  $env:PATH = "$cargoBin;$env:PATH"
}

$repoRoot = Split-Path -Parent $PSScriptRoot
Push-Location $repoRoot
try {
  $steps = @(
    @{ Name = "cargo test --workspace"; Command = { cargo test --workspace } },
    @{ Name = "pwsh -NoProfile -File tools/build-wasm.ps1"; Command = { pwsh -NoProfile -File tools/build-wasm.ps1 } },
    @{ Name = "node tests/wasm_abi.mjs"; Command = { node tests/wasm_abi.mjs } },
    @{ Name = "node tests/i18n_check.mjs"; Command = { node tests/i18n_check.mjs } }
  )

  $failed = $false
  foreach ($step in $steps) {
    Write-Output "==> $($step.Name)"
    $code = 0
    try {
      $global:LASTEXITCODE = 0
      & $step.Command
      $code = $LASTEXITCODE
    } catch {
      Write-Output $_.Exception.Message
      $code = 1
    }
    if ($code -eq 0) {
      Write-Output "PASS: $($step.Name)"
    } else {
      Write-Output "FAIL: $($step.Name) (exit code $code)"
      $failed = $true
    }
  }

  $exitCode = if ($failed) { 1 } else { 0 }
  if ($failed) {
    Write-Output "FAIL: check-all"
  } else {
    Write-Output "PASS: check-all"
  }
} finally {
  Pop-Location
}
exit $exitCode
