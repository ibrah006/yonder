$dotnet = Join-Path $env:ProgramFiles 'dotnet\dotnet.exe'
$env:DOTNET_CLI_TELEMETRY_OPTOUT = '1'
# Only the Windows framework: MAUI projects also list Android, iOS and Mac Catalyst,
# whose workloads a Windows build doesn't need.
$args2 = @('publish', $env:YONDER_OPT_PROJECT, '-c', 'Release', '-f', $env:YONDER_OPT_FRAMEWORK, "-p:TargetFrameworks=$env:YONDER_OPT_FRAMEWORK", '-o', 'publish')
if ($env:YONDER_OPT_PACKAGING -eq 'unpackaged') { $args2 += '-p:WindowsPackageType=None', '-p:WindowsAppSDKSelfContained=true' }
Remove-Item -Recurse -Force publish -ErrorAction SilentlyContinue
& $dotnet @args2
exit $LASTEXITCODE
