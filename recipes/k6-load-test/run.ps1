$args2 = @('run', '--summary-export', 'k6-summary.json')
if ($env:YONDER_OPT_VUS) { $args2 += '--vus', $env:YONDER_OPT_VUS }
if ($env:YONDER_OPT_DURATION) { $args2 += '--duration', $env:YONDER_OPT_DURATION }
& k6 @args2 $env:YONDER_OPT_SCRIPT
exit $LASTEXITCODE
