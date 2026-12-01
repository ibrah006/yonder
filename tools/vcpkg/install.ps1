$root = Join-Path $env:LOCALAPPDATA 'vcpkg'
if (-not (Test-Path (Join-Path $root '.git'))) {
  Step 'cloning vcpkg'
  & git clone --depth 1 https://github.com/microsoft/vcpkg $root
  if ($LASTEXITCODE -ne 0) { Fail "couldn't clone vcpkg" }
}
& (Join-Path $root 'bootstrap-vcpkg.bat') -disableMetrics
if (-not (Test-Path (Join-Path $root 'vcpkg.exe'))) { Fail "vcpkg didn't bootstrap (output above)" }
[Environment]::SetEnvironmentVariable('VCPKG_ROOT', $root, 'User')
