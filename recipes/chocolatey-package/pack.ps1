New-Item -ItemType Directory -Force dist | Out-Null
& choco pack $env:YONDER_OPT_NUSPEC --out dist
if ($LASTEXITCODE) { exit $LASTEXITCODE }
if ($env:YONDER_OPT_TEST_INSTALL -eq 'true') {
  [xml]$spec = Get-Content $env:YONDER_OPT_NUSPEC
  $id = $spec.package.metadata.id
  & choco install $id --source "'$((Resolve-Path dist).Path);https://community.chocolatey.org/api/v2/'" -y --no-progress
  if ($LASTEXITCODE) { Write-Host 'X test install failed (installing machine-wide needs administrator rights)'; exit $LASTEXITCODE }
  & choco uninstall $id -y
  exit $LASTEXITCODE
}
