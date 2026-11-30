$version = $env:YONDER_TOOL_VERSION
if (-not $version) { Fail 'no Flutter version was asked for' }
Step "installing Flutter $version with fvm (the first time downloads the SDK)"
& fvm install $version --setup
if ($LASTEXITCODE -ne 0) { Fail "fvm couldn't install Flutter $version (output above)" }
$root = $null
try { $root = ((& fvm api context 2>$null | Out-String) | ConvertFrom-Json).context.versionsCachePath } catch { }
if (-not $root) { $root = Join-Path $HOME 'fvm\versions' }
$flutter = Join-Path $root "$version\bin\flutter.bat"
if (Test-Path $flutter) { & $flutter config --no-analytics | Out-Null }
Step "Flutter $version ready"
