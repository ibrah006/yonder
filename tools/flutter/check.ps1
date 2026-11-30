$version = $env:YONDER_TOOL_VERSION
if (-not $version) { Missing 'no Flutter version was asked for' }
$sdk = Join-Path $env:LOCALAPPDATA "fvm\versions\$version\bin\flutter.bat"
if (Test-Path $sdk) { Found "Flutter $version (fvm)" }
Missing "Flutter $version isn't installed for $env:USERNAME"
