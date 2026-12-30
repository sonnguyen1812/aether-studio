param(
  [switch]$Json,
  [switch]$NoLog,
  [string]$ExpiryIso = "2026-12-31T11:17:00+07:00"
)

$ErrorActionPreference = "Stop"

$credPath = Join-Path $HOME ".delify_monitor.json"
$email = $env:DELIFY_EMAIL
$password = $env:DELIFY_PASSWORD
if ((-not $email -or -not $password) -and (Test-Path $credPath)) {
  $creds = Get-Content -Raw -Path $credPath | ConvertFrom-Json
  $email = $creds.email
  $password = $creds.password
}
if (-not $email -or -not $password) {
  throw "Delify credentials not found. Set DELIFY_EMAIL/DELIFY_PASSWORD or create $credPath"
}

$session = New-Object Microsoft.PowerShell.Commands.WebRequestSession
$loginBody = @{ email = $email; password = $password } | ConvertTo-Json -Compress
$loginResp = Invoke-WebRequest -Uri "https://ai.delify.vn/api/public/login" -Method Post -ContentType "application/json" -Body $loginBody -WebSession $session -UseBasicParsing -TimeoutSec 20
if ($loginResp.StatusCode -ne 200) { throw "Login failed with status $($loginResp.StatusCode)" }

$ledgerResp = Invoke-WebRequest -Uri "https://ai.delify.vn/api/account/ledger?page=1" -WebSession $session -UseBasicParsing -TimeoutSec 20
$ledger = $ledgerResp.Content | ConvertFrom-Json -DateKind String
$entries = @($ledger.entries)
if ($entries.Count -eq 0) { throw "Ledger returned no entries" }

$now = [DateTimeOffset]::Now
$expiry = [DateTimeOffset]::Parse($ExpiryIso)
$remainingHours = [Math]::Max(0, ($expiry - $now).TotalHours)

$latest = $entries[0]
$balanceUsd = [double]$latest.balanceAfterNanoUsd / 1e9

$cut15 = $now.AddMinutes(-15)
$cut60 = $now.AddMinutes(-60)
$spent15 = 0.0
$spent60 = 0.0
$tokens15 = 0L
$tokens60 = 0L
$requests15 = 0
$requests60 = 0

foreach ($e in $entries) {
  $ts = [DateTimeOffset]::Parse($e.createdAt)
  if ($ts -lt $cut60) { continue }
  $usd = if ($e.deltaNanoUsd -lt 0) { ([double](-$e.deltaNanoUsd)) / 1e9 } else { 0.0 }
  $toks = [long]$e.promptTokens + [long]$e.completionTokens
  $spent60 += $usd
  $tokens60 += $toks
  $requests60 += 1
  if ($ts -ge $cut15) {
    $spent15 += $usd
    $tokens15 += $toks
    $requests15 += 1
  }
}

$burnPerHour60 = if ($remainingHours -gt 0) { $spent60 / [Math]::Min(1.0, ($now - $cut60).TotalHours) } else { 0.0 }
$burnPerHour15 = if ($spent15 -gt 0) { $spent15 * 4.0 } else { 0.0 }
$effectiveBurnPerHour = if ($spent15 -gt 0) { $burnPerHour15 } elseif ($spent60 -gt 0) { $burnPerHour60 } else { 0.0 }
$targetBurnPerHour = if ($remainingHours -gt 0) { [Math]::Max(0, ($balanceUsd - 0.50)) / $remainingHours } else { 0.0 }
$projectedExhaustHours = if ($effectiveBurnPerHour -gt 0.0001) { $balanceUsd / $effectiveBurnPerHour } else { $null }

$summary = [ordered]@{
  checkedAt = $now.ToString("o")
  latestEntryAt = $latest.createdAt
  balanceUsd = [Math]::Round($balanceUsd, 4)
  planName = $latest.planName
  planCode = $latest.planCode
  expiry = $expiry.ToString("o")
  remainingHours = [Math]::Round($remainingHours, 3)
  spent15mUsd = [Math]::Round($spent15, 4)
  spent60mUsd = [Math]::Round($spent60, 4)
  burnPerHour15m = [Math]::Round($burnPerHour15, 4)
  burnPerHour60m = [Math]::Round($burnPerHour60, 4)
  targetBurnPerHour = [Math]::Round($targetBurnPerHour, 4)
  projectedExhaustHours = if ($null -ne $projectedExhaustHours) { [Math]::Round($projectedExhaustHours, 2) } else { $null }
  tokens15m = $tokens15
  tokens60m = $tokens60
  requests15m = $requests15
  requests60m = $requests60
  latestPromptTokens = [long]$latest.promptTokens
  latestCompletionTokens = [long]$latest.completionTokens
  latestDeltaUsd = $latest.deltaUsd
}

if (-not $NoLog) {
  $auditDir = Join-Path (Get-Location) ".audit"
  if (-not (Test-Path $auditDir)) { New-Item -ItemType Directory -Path $auditDir | Out-Null }
  $summary | ConvertTo-Json -Depth 4 | Set-Content -Path (Join-Path $auditDir "credit_latest.json") -Encoding UTF8
  $histPath = Join-Path $auditDir "credit_history.tsv"
  if (-not (Test-Path $histPath)) {
    "ts`tbalanceUsd`tremainingHours`tspent15mUsd`tspent60mUsd`tburnPerHour15m`ttargetBurnPerHour`ttokens15m`trequests15m`tlatestDeltaUsd`tlatestPromptTokens`tlatestCompletionTokens" | Set-Content -Path $histPath -Encoding UTF8
  }
  $row = @(
    $summary.checkedAt,
    $summary.balanceUsd,
    $summary.remainingHours,
    $summary.spent15mUsd,
    $summary.spent60mUsd,
    $summary.burnPerHour15m,
    $summary.targetBurnPerHour,
    $summary.tokens15m,
    $summary.requests15m,
    $summary.latestDeltaUsd,
    $summary.latestPromptTokens,
    $summary.latestCompletionTokens
  ) -join "`t"
  Add-Content -Path $histPath -Value $row -Encoding UTF8
}

if ($Json) {
  $summary | ConvertTo-Json -Depth 4
} else {
  "Balance: `$$($summary.balanceUsd) | Remaining: $($summary.remainingHours)h | Burn15m: `$$($summary.burnPerHour15m)/h | Target: `$$($summary.targetBurnPerHour)/h | ProjExhaust: $($summary.projectedExhaustHours)h"
}
