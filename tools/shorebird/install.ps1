Step "installing Shorebird for $env:USERNAME"
# Its own process, so an `exit` in Shorebird's installer can't end this one.
$installer = Join-Path $env:TEMP 'shorebird-install.ps1'
Invoke-WebRequest -UseBasicParsing 'https://raw.githubusercontent.com/shorebirdtech/install/main/install.ps1' -OutFile $installer
& powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File $installer
Remove-Item -LiteralPath $installer -ErrorAction SilentlyContinue
$bin = Join-Path $HOME '.shorebird\bin\shorebird.bat'
if (-not (Test-Path $bin)) { Fail "Shorebird didn't install (output above)" }
# The first run downloads Shorebird's own Flutter.
& $bin --version
