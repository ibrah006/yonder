# The Cypress app itself (the npm package only holds the CLI). Its own unpacker can
# stop partway when run as a job, so if it doesn't verify, unpack it with Windows'.
& npx cypress install
& npx cypress verify *> $null
if ($LASTEXITCODE -eq 0) { Write-Host 'Cypress is ready'; exit 0 }
$version = (Get-Content node_modules\cypress\package.json -Raw | ConvertFrom-Json).version
$dest = Join-Path $env:LOCALAPPDATA "Cypress\Cache\$version"
$zip = Join-Path $env:TEMP "cypress-$version.zip"
Write-Host "unpacking Cypress $version"
Invoke-WebRequest -UseBasicParsing "https://download.cypress.io/desktop/$($version)?platform=win32&arch=x64" -OutFile $zip
Remove-Item -Recurse -Force $dest -ErrorAction SilentlyContinue
Expand-Archive -LiteralPath $zip -DestinationPath $dest -Force
Remove-Item -LiteralPath $zip -ErrorAction SilentlyContinue
& npx cypress verify
exit $LASTEXITCODE
