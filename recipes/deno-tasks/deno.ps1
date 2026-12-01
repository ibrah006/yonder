& deno --version
if ($env:YONDER_OPT_TEST -eq 'true') { & deno test --allow-all; if ($LASTEXITCODE) { exit $LASTEXITCODE } }
foreach ($t in ("$env:YONDER_OPT_TASKS" -split "`n")) {
  $t = $t.Trim(); if (-not $t) { continue }
  Write-Host "> deno task $t"
  & deno task $t; if ($LASTEXITCODE) { exit $LASTEXITCODE }
}
