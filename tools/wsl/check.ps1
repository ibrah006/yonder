$out = (& wsl.exe --list --quiet 2>$null) -replace "`0", ''
$distros = @($out | Where-Object { $_.Trim() })
if ($LASTEXITCODE -eq 0 -and $distros.Count -gt 0) { Found "WSL with $($distros -join ', ')" }
Missing 'WSL has no Linux distribution (or is off)'
