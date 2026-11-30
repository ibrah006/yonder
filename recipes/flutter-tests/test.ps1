# Runs the chosen tests; the machine-readable results go to test-results.json.
$ErrorActionPreference = 'Continue'
$env:CI = 'true'
$args2 = @('test', '--reporter', 'expanded', '--file-reporter', 'json:test-results.json')
if ($env:YONDER_OPT_KIND -eq 'integration') {
  $args2 += '-d', $env:YONDER_OPT_DEVICE
  $paths = @('integration_test')
} else {
  $paths = @()
  if ($env:YONDER_OPT_COVERAGE -eq 'true') { $args2 += '--coverage' }
  if ($env:YONDER_OPT_UPDATE_GOLDENS -eq 'true') { $args2 += '--update-goldens' }
}
foreach ($p in ("$env:YONDER_OPT_PATHS" -split "`n")) { if ($p.Trim()) { $paths = @(); break } }
foreach ($p in ("$env:YONDER_OPT_PATHS" -split "`n")) { if ($p.Trim()) { $paths += $p.Trim() } }
if ($env:YONDER_OPT_NAME) { $args2 += '--name', $env:YONDER_OPT_NAME }
Remove-Item -Force test-results.json -ErrorAction SilentlyContinue
& $env:YONDER_FLUTTER @args2 @paths
exit $LASTEXITCODE
