$exe = Join-Path $env:LOCALAPPDATA 'vcpkg\vcpkg.exe'
if (Test-Path $exe) { Found ((& $exe version) | Select-Object -First 1) }
Missing "vcpkg isn't installed for $env:USERNAME"
