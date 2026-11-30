Step "installing Bun for $env:USERNAME"
$installer = Join-Path $env:TEMP 'bun-install.ps1'
Invoke-WebRequest -UseBasicParsing 'https://bun.sh/install.ps1' -OutFile $installer
& powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File $installer
Remove-Item -LiteralPath $installer -ErrorAction SilentlyContinue
if (-not (Test-Path (Join-Path $HOME '.bun\bin\bun.exe'))) { Fail "Bun didn't install (output above)" }
