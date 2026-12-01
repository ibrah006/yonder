$channel = "$env:YONDER_TOOL_VERSION".Trim()
if (-not $channel) { $channel = '8.0' }
Step "installing the .NET SDK $channel for $env:USERNAME"
$script = Join-Path $env:TEMP 'dotnet-install.ps1'
Invoke-WebRequest -UseBasicParsing 'https://dot.net/v1/dotnet-install.ps1' -OutFile $script
# Antivirus tools can hold a just-unpacked DLL for a moment: try twice.
foreach ($try in 1, 2) {
  & powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File $script -Channel $channel -InstallDir (Join-Path $env:LOCALAPPDATA 'Microsoft\dotnet') -NoPath
  $code = $LASTEXITCODE
  if ($code -eq 0) { break }
  Step 'retrying in 15 s'
  Start-Sleep -Seconds 15
}
Remove-Item -LiteralPath $script -ErrorAction SilentlyContinue
if ($code -ne 0) { Fail "dotnet-install failed (exit $code)" }
