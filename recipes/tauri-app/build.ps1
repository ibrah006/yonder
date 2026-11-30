$bundles = ("$env:YONDER_OPT_BUNDLES" -split "`n" | ForEach-Object { $_.Trim() } | Where-Object { $_ }) -join ','
$args2 = @('tauri', 'build', '--bundles', $bundles)
if ($env:YONDER_OPT_DEBUG -eq 'true') { $args2 += '--debug' }
& npx @args2
exit $LASTEXITCODE
