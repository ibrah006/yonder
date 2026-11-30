# Runs the chosen package.json scripts in order; ones the project doesn't have are skipped.
$scripts = (Get-Content package.json -Raw | ConvertFrom-Json).scripts
foreach ($name in ("$env:YONDER_OPT_SCRIPTS" -split "`n")) {
  $name = $name.Trim()
  if (-not $name) { continue }
  if (-not ($scripts.PSObject.Properties.Name -contains $name)) { Write-Host "- no \"$name\" script; skipped"; continue }
  Write-Host "`n> $env:YONDER_OPT_PM run $name"
  & $env:YONDER_OPT_PM run $name
  if ($LASTEXITCODE -ne 0) { Write-Host "X $name failed (exit $LASTEXITCODE)"; exit $LASTEXITCODE }
}
