$exe = Join-Path $env:ProgramFiles 'WingetCreate\wingetcreate.exe'
if (Test-Path $exe) { Found "WingetCreate at $exe" }
Missing 'WingetCreate is not installed'
