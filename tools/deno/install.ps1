Step "installing Deno for $env:USERNAME"
$installer = Join-Path $env:TEMP 'deno-install.ps1'
Invoke-WebRequest -UseBasicParsing 'https://deno.land/install.ps1' -OutFile $installer
& powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File $installer -y
Remove-Item -LiteralPath $installer -ErrorAction SilentlyContinue
if (-not (Test-Path (Join-Path $HOME '.deno\bin\deno.exe'))) { Fail "Deno didn't install (output above)" }
