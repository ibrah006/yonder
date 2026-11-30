$channel = "$env:YONDER_TOOL_VERSION".Trim()
if (-not $channel) { $channel = '8.0' }
Step "installing the .NET SDK $channel for $env:USERNAME"
$script = Join-Path $env:TEMP 'dotnet-install.ps1'
Invoke-WebRequest -UseBasicParsing 'https://dot.net/v1/dotnet-install.ps1' -OutFile $script
& powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File $script -Channel $channel -InstallDir (Join-Path $env:LOCALAPPDATA 'Microsoft\dotnet') -NoPath
$code = $LASTEXITCODE
Remove-Item -LiteralPath $script -ErrorAction SilentlyContinue
if ($code -ne 0) { Fail "dotnet-install failed (exit $code)" }
