$exe = Join-Path $env:ProgramData 'Yonder\tools\wingetcreate\wingetcreate.exe'
if (Test-Path $exe) { Found "WingetCreate at $exe" }
Missing 'WingetCreate is not installed'
