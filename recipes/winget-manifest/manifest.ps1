$urls = @("$env:YONDER_OPT_URLS" -split "`n" | ForEach-Object { $_.Trim() } | Where-Object { $_ })
Remove-Item -Recurse -Force winget-manifests -ErrorAction SilentlyContinue
& wingetcreate update $env:YONDER_OPT_PACKAGE --version $env:YONDER_OPT_VERSION --urls @urls --out winget-manifests
if ($LASTEXITCODE) { exit $LASTEXITCODE }
Write-Host "Manifests in winget-manifests\. Submit them with: wingetcreate submit <folder> (or a pull request to microsoft/winget-pkgs)."
