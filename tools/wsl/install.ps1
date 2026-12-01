Step 'turning WSL on and installing Ubuntu (Windows may need a restart to finish)'
& wsl.exe --install --distribution Ubuntu --no-launch
if ($LASTEXITCODE -ne 0) { Fail "wsl --install failed (exit $LASTEXITCODE); a restart may be needed first" }
