$channel = "$env:YONDER_TOOL_VERSION".Trim()
if (-not $channel) { $channel = '8.0' }
$dotnet = Join-Path $env:ProgramFiles 'dotnet\dotnet.exe'
if (Test-Path $dotnet) {
  $match = & $dotnet --list-sdks | Where-Object { $_.StartsWith("$channel.") } | Select-Object -First 1
  # Listed isn't enough: the SDK has to run.
  & $dotnet --version *> $null
  if ($match -and $LASTEXITCODE -eq 0) { Found ".NET SDK $match" }
}
Missing ".NET SDK $channel isn't installed"
