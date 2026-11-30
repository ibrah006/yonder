$bin = Join-Path $HOME '.shorebird\bin\shorebird.bat'
if (-not (Test-Path $bin)) { Missing "Shorebird isn't installed for $env:USERNAME" }
Found ((& $bin --version 2>$null) | Select-Object -First 1)
