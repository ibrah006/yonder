$dart = Join-Path (Split-Path $env:YONDER_FLUTTER) 'dart.bat'
$args2 = @('analyze')
switch ($env:YONDER_OPT_FATAL) { 'infos' { $args2 += '--fatal-infos' } 'errors' { $args2 += '--no-fatal-warnings' } }
& $dart @args2
$code = $LASTEXITCODE
if ($env:YONDER_OPT_FORMAT -eq 'true') {
  Write-Host "`n> dart format (checking)"
  & $dart format --output=none --set-exit-if-changed .
  if ($LASTEXITCODE -ne 0) { Write-Host 'X some files need dart format'; if (-not $code) { $code = $LASTEXITCODE } }
}
exit $code
