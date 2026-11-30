$version = $env:YONDER_TOOL_VERSION
if (-not $version) { Fail 'no Flutter version was asked for' }
Step "installing Flutter $version with fvm (the first time downloads the SDK)"
& fvm install $version --setup
if ($LASTEXITCODE -ne 0) { Fail "fvm couldn't install Flutter $version (output above)" }
$flutter = Join-Path $env:LOCALAPPDATA "fvm\versions\$version\bin\flutter.bat"
& $flutter config --no-analytics | Out-Null
Step "Flutter $version ready"
