if (-not (Test-Path -LiteralPath $env:YONDER_OPT_SCRIPT)) { Write-Host "X there's no $env:YONDER_OPT_SCRIPT in the project"; exit 1 }
$args2 = @($env:YONDER_OPT_SCRIPT)
foreach ($a in ("$env:YONDER_OPT_ARGS" -split "`n")) { if ($a.Trim()) { $args2 += $a.Trim() } }
$env:PYTHONUNBUFFERED = '1'
& uv run --no-project python @args2
exit $LASTEXITCODE
