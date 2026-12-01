$channel = "$env:YONDER_TOOL_VERSION".Trim()
if (-not $channel) { $channel = '8.0' }
$dotnet = Join-Path $env:LOCALAPPDATA 'Microsoft\dotnet\dotnet.exe'
if (Test-Path $dotnet) {
  $sdks = & $dotnet --list-sdks
  $match = $sdks | Where-Object { $_.StartsWith("$channel.") -or $_.StartsWith("$channel ") } | Select-Object -First 1
  # Listed isn't enough: an interrupted install leaves an SDK without its runtime.
  & $dotnet --version *> $null
  if ($match -and $LASTEXITCODE -eq 0) { Found ".NET SDK $match" }
  if ($match) { Missing ".NET SDK $channel is there but doesn't run (an interrupted install)" }
}
Missing ".NET SDK $channel isn't installed for $env:USERNAME"
