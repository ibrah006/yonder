Step "installing Ubuntu in WSL for $env:USERNAME"
& wsl.exe --install --distribution Ubuntu --no-launch --web-download
if ($LASTEXITCODE -ne 0) { Fail "wsl --install Ubuntu failed (exit $LASTEXITCODE)" }
# First start as root: no account prompt.
& wsl.exe -d Ubuntu -u root -- true
