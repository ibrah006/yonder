$exe = Join-Path $env:ProgramFiles 'WingetCreate\wingetcreate.exe'
if (-not (Test-Path $exe)) { Missing 'WingetCreate is not installed' }
# It needs the .NET 9 runtime: make sure it starts.
& $exe --help *> $null
if ($LASTEXITCODE -ne 0) { Missing "WingetCreate is there but doesn't start (the .NET 9 runtime?)" }
Found "WingetCreate at $exe"
