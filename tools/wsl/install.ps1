Step 'turning WSL on (Windows may need a restart to finish)'
& wsl.exe --install --no-distribution
if ($LASTEXITCODE -ne 0) { Fail "wsl --install failed (exit $LASTEXITCODE); a restart may be needed first" }
