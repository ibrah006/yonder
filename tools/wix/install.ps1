& (Join-Path $env:ProgramFiles 'dotnet\dotnet.exe') tool install --global wix --version 5.*
if ($LASTEXITCODE -ne 0) { Fail "dotnet tool install wix failed (exit $LASTEXITCODE)" }
