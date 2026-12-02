Step 'installing the .NET MAUI workload for Windows (large)'
& (Join-Path $env:ProgramFiles 'dotnet\dotnet.exe') workload install maui-windows
if ($LASTEXITCODE -ne 0) { Fail "dotnet workload install failed (exit $LASTEXITCODE)" }
