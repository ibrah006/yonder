if ($env:YONDER_OPT_BUILD_FIRST -eq 'true') { & $env:YONDER_OPT_PM run build; if ($LASTEXITCODE) { exit $LASTEXITCODE } }
$env:PORT = $env:YONDER_OPT_PORT
Write-Host "Serving on port $env:YONDER_OPT_PORT. On your computer: yonder forward $env:COMPUTERNAME $env:YONDER_OPT_PORT"
Write-Host 'Stop it by cancelling this job.'
& $env:YONDER_OPT_PM run $env:YONDER_OPT_SCRIPT
exit $LASTEXITCODE
