$args2 = @('cypress', 'run', '--browser', $env:YONDER_OPT_BROWSER)
if ($env:YONDER_OPT_SPEC) { $args2 += '--spec', $env:YONDER_OPT_SPEC }
& npx @args2
exit $LASTEXITCODE
