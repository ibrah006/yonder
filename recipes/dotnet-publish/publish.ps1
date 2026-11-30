$env:CI = 'true'
$env:DOTNET_CLI_TELEMETRY_OPTOUT = '1'
$env:DOTNET_NOLOGO = '1'
$target = @()
if ($env:YONDER_OPT_PROJECT) { $target = @($env:YONDER_OPT_PROJECT) }
& dotnet --version
if ($env:YONDER_OPT_TEST -eq 'true') {
  & dotnet test @target -c $env:YONDER_OPT_CONFIGURATION; if ($LASTEXITCODE) { exit $LASTEXITCODE }
}
$p = @('publish') + $target + @('-c', $env:YONDER_OPT_CONFIGURATION, '-r', $env:YONDER_OPT_RUNTIME, '-o', 'publish')
$p += "--self-contained=$($env:YONDER_OPT_SELF_CONTAINED -eq 'true')".ToLower()
if ($env:YONDER_OPT_SINGLE_FILE -eq 'true') { $p += '-p:PublishSingleFile=true' }
if ($env:YONDER_OPT_TRIM -eq 'true') { $p += '-p:PublishTrimmed=true' }
if ($env:YONDER_OPT_READY_TO_RUN -eq 'true') { $p += '-p:PublishReadyToRun=true' }
Remove-Item -Recurse -Force publish -ErrorAction SilentlyContinue
& dotnet @p
exit $LASTEXITCODE
