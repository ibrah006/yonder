$smi = Get-Command nvidia-smi -ErrorAction SilentlyContinue
if (-not $smi) { $smi = Get-Item (Join-Path $env:SystemRoot 'System32\nvidia-smi.exe') -ErrorAction SilentlyContinue }
if ($smi) {
  $gpu = (& $smi.Source --query-gpu=name,driver_version --format=csv,noheader 2>$null) | Select-Object -First 1
  if ($gpu) { Found "NVIDIA $gpu" }
}
Missing 'no NVIDIA GPU with a working driver'
