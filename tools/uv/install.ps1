Step "installing uv for $env:USERNAME"
$installer = Join-Path $env:TEMP 'uv-install.ps1'
Invoke-WebRequest -UseBasicParsing 'https://astral.sh/uv/install.ps1' -OutFile $installer
& powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File $installer
Remove-Item -LiteralPath $installer -ErrorAction SilentlyContinue
if (-not (Test-Path (Join-Path $HOME '.local\bin\uv.exe'))) { Fail "uv didn't install (output above)" }
