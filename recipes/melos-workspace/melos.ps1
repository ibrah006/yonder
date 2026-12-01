$dart = Join-Path (Split-Path $env:YONDER_FLUTTER) 'dart.bat'
& $dart pub global activate melos; if ($LASTEXITCODE) { exit $LASTEXITCODE }
$env:Path = (Join-Path $env:LOCALAPPDATA 'Pub\Cache\bin') + ';' + $env:Path
& melos bootstrap; if ($LASTEXITCODE) { exit $LASTEXITCODE }
foreach ($s in ("$env:YONDER_OPT_SCRIPTS" -split "`n")) {
  $s = $s.Trim(); if (-not $s) { continue }
  Write-Host "`n> melos run $s"
  & melos run $s --no-select; if ($LASTEXITCODE) { exit $LASTEXITCODE }
}
