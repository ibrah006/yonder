$os = Get-CimInstance Win32_OperatingSystem
Write-Host "$($os.Caption) $($os.Version), up $([int]((Get-Date) - $os.LastBootUpTime).TotalHours) hours"
Write-Host ("Memory: {0:N1} GB free of {1:N1} GB" -f ($os.FreePhysicalMemory / 1MB), ($os.TotalVisibleMemorySize / 1MB))
Write-Host "`nDisks:"
Get-CimInstance Win32_LogicalDisk -Filter 'DriveType=3' | ForEach-Object {
  $flag = if ($_.FreeSpace / $_.Size -lt 0.1) { '  <- under 10% free' } else { '' }
  Write-Host ("  {0} {1:N0} GB free of {2:N0} GB{3}" -f $_.DeviceID, ($_.FreeSpace / 1GB), ($_.Size / 1GB), $flag)
}
$restart = (Test-Path 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Component Based Servicing\RebootPending') -or
  (Test-Path 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\WindowsUpdate\Auto Update\RebootRequired')
Write-Host "`nRestart pending: $(if ($restart) { 'yes' } else { 'no' })"
try {
  $s = Get-MpComputerStatus -ErrorAction Stop
  Write-Host "Defender: real-time $(if ($s.RealTimeProtectionEnabled) { 'on' } else { 'off' }), signatures $($s.AntivirusSignatureAge) day(s) old"
} catch { Write-Host 'Defender: not readable without administrator rights' }
$gpus = Get-CimInstance Win32_VideoController | ForEach-Object { "$($_.Name) (driver $($_.DriverVersion))" }
Write-Host "GPU: $($gpus -join '; ')"
$smi = Join-Path $env:SystemRoot 'System32\nvidia-smi.exe'
if (Test-Path $smi) { & $smi --query-gpu=name,temperature.gpu,utilization.gpu,memory.used,memory.total --format=csv }
