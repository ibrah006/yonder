$out = (& wsl.exe --list --quiet 2>$null) -replace "`0", ''
if (@($out | Where-Object { $_.Trim() -eq 'Ubuntu' }).Count) {
  & wsl.exe -d Ubuntu -u root -- true *> $null
  if ($LASTEXITCODE -eq 0) { Found "Ubuntu (WSL) for $env:USERNAME" }
  Missing "Ubuntu is there for $env:USERNAME but doesn't start"
}
Missing "no Ubuntu in WSL for $env:USERNAME"
