$channel = "$env:YONDER_TOOL_VERSION".Trim()
if (-not $channel) { $channel = '8.0' }
$dotnet = Join-Path $env:LOCALAPPDATA 'Microsoft\dotnet\dotnet.exe'
if (Test-Path $dotnet) {
  $sdks = & $dotnet --list-sdks
  $match = $sdks | Where-Object { $_.StartsWith("$channel.") -or $_.StartsWith("$channel ") } | Select-Object -First 1
  if ($match) { Found ".NET SDK $match" }
}
Missing ".NET SDK $channel isn't installed for $env:USERNAME"
