$args2 = @('-m', 'pytest', '--junitxml=test-results.xml')
if ($env:YONDER_OPT_COVERAGE -eq 'true') { $args2 += '--cov', '--cov-report=html' }
foreach ($a in ("$env:YONDER_OPT_ARGS" -split "`n")) { if ($a.Trim()) { $args2 += $a.Trim() } }
& python @args2
exit $LASTEXITCODE
