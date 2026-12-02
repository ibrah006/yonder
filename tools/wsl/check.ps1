& wsl.exe --status *> $null
if ($LASTEXITCODE -eq 0) { Found 'WSL is on' }
Missing 'WSL is off (or needs a restart to finish turning on)'
