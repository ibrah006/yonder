$scripts = (Get-Content package.json -Raw | ConvertFrom-Json).scripts
if ($env:YONDER_OPT_BUILD_SCRIPT) {
  if ($scripts.PSObject.Properties.Name -contains $env:YONDER_OPT_BUILD_SCRIPT) {
    & $env:YONDER_OPT_PM run $env:YONDER_OPT_BUILD_SCRIPT; if ($LASTEXITCODE) { exit $LASTEXITCODE }
  } else { Write-Host "- no \"$env:YONDER_OPT_BUILD_SCRIPT\" script; skipped" }
}
if ($env:YONDER_OPT_SIGN -eq 'true') {
  $env:CSC_LINK = (Resolve-Path .yonder-cert.pfx).Path
  $env:CSC_KEY_PASSWORD = $env:WINDOWS_CERT_PASSWORD
} else {
  $env:CSC_IDENTITY_AUTO_DISCOVERY = 'false'
}
$targets = @("$env:YONDER_OPT_TARGETS" -split "`n" | ForEach-Object { $_.Trim() } | Where-Object { $_ })
& npx electron-builder --win @targets --publish never
exit $LASTEXITCODE
