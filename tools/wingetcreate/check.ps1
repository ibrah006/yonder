$exe = Join-Path $env:ProgramFiles 'WingetCreate\wingetcreate.exe'
if (-not (Test-Path $exe)) { Missing 'WingetCreate is not installed' }
# It needs the .NET 9 runtime: make sure it starts (its --help exits with 1).
$out = (& $exe --help 2>&1 | Out-String)
if ($out -notmatch 'Manifest Creator') { Missing "WingetCreate is there but doesn't start (the .NET 9 runtime?)" }
Found "WingetCreate at $exe"
