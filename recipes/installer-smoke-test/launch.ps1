$wait = [int]$env:YONDER_OPT_LAUNCH_SECONDS
if ($wait -le 0) { Write-Host 'skipped'; exit 0 }
$exe = [Environment]::ExpandEnvironmentVariables($env:YONDER_OPT_EXE)
$p = Start-Process $exe -PassThru
Start-Sleep -Seconds $wait
if ($p.HasExited) { Write-Host "X it quit after starting (exit $($p.ExitCode))"; exit 1 }
Write-Host "OK still running after $wait s"
Stop-Process -Id $p.Id -Force
