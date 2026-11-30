# Flutter, pub and CMake paths often pass Windows' old 260-character limit.
Set-Reg 'HKLM:\SYSTEM\CurrentControlSet\Control\FileSystem' 'LongPathsEnabled' 1
Step 'long paths on'
# Local scripts run; downloaded ones still need a signature.
try {
  Set-ExecutionPolicy RemoteSigned -Scope LocalMachine -Force
  Step 'PowerShell runs local scripts'
} catch {
  # A Group Policy setting wins; that's fine if it allows local scripts.
  Step "execution policy unchanged: $($_.Exception.Message)"
}
# The machine stays reachable on mains power (the screen may still turn off).
& powercfg /change standby-timeout-ac 0
& powercfg /change hibernate-timeout-ac 0
Step 'no sleep on mains power'
$buildHome = Join-Path $env:SystemDrive 'Users\yonder-build'
$paths = @(
  (Join-Path $env:ProgramData 'Yonder\agent\workspaces'),
  (Join-Path $buildHome 'AppData\Local\fvm'),
  (Join-Path $buildHome 'AppData\Local\Pub\Cache'),
  (Join-Path $buildHome '.shorebird'),
  (Join-Path $buildHome '.gradle'),
  (Join-Path $buildHome 'AppData\Local\npm-cache')
)
try {
  foreach ($path in $paths) { Add-MpPreference -ExclusionPath $path }
  Step "Defender skips Yonder's project copies and the build account's caches"
} catch {
  Step "couldn't add Defender exclusions ($($_.Exception.Message)); another antivirus may be in charge"
}
