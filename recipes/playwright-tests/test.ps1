$args2 = @('playwright', 'test')
foreach ($p in ("$env:YONDER_OPT_PROJECTS" -split "`n")) { if ($p.Trim()) { $args2 += "--project=$($p.Trim())" } }
if ($env:YONDER_OPT_GREP) { $args2 += '--grep', $env:YONDER_OPT_GREP }
if ($env:YONDER_OPT_WORKERS) { $args2 += "--workers=$env:YONDER_OPT_WORKERS" }
$env:PLAYWRIGHT_HTML_OPEN = 'never'
& npx @args2
exit $LASTEXITCODE
