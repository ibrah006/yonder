$dotnet = Join-Path $env:ProgramFiles 'dotnet\dotnet.exe'
if (-not (Test-Path $dotnet)) { Missing 'no .NET SDK' }
$list = (& $dotnet workload list 2>$null | Out-String)
if ($list -match 'maui') { Found ".NET MAUI workload ($((($list -split "`n") | Select-String 'maui' | Select-Object -First 1).ToString().Trim()))" }
Missing 'the .NET MAUI workload is not installed'
