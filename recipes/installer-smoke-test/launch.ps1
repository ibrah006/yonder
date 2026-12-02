$wait = [int]$env:YONDER_OPT_LAUNCH_SECONDS
if ($wait -le 0) { Write-Host 'skipped'; exit 0 }
$exe = [Environment]::ExpandEnvironmentVariables($env:YONDER_OPT_EXE)
$name = [IO.Path]::GetFileNameWithoutExtension($exe)
$p = Start-Process $exe -PassThru
Start-Sleep -Seconds $wait
# Many apps' first process hands over to others (Electron, Chromium) and exits: count
# any process of the app as running.
$running = @(Get-Process -Name $name -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $exe })
if ($running.Count) {
  Write-Host "OK running after $wait s ($($running.Count) process(es))"
  $running | Stop-Process -Force -ErrorAction SilentlyContinue
} elseif ($p.HasExited -and $p.ExitCode -eq 0) {
  Write-Host "OK it started and exited by itself (exit 0)"
} else {
  Write-Host "X it quit after starting (exit $($p.ExitCode))"; exit 1
}
