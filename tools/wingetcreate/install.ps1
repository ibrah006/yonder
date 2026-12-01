# Microsoft's standalone executable: the winget and Chocolatey packages don't reach
# every account (or fail on a missing dependency).
$dir = Join-Path $env:ProgramData 'Yonder\tools\wingetcreate'
New-Item -ItemType Directory -Force $dir | Out-Null
Invoke-WebRequest -UseBasicParsing 'https://aka.ms/wingetcreate/latest' -OutFile (Join-Path $dir 'wingetcreate.exe')
if (-not (Test-Path (Join-Path $dir 'wingetcreate.exe'))) { Fail "WingetCreate didn't download" }
Step "WingetCreate at $dir"
