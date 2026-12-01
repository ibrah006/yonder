# Signs every file matching the patterns with the saved certificate, then verifies.
$signtool = Get-ChildItem (Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\bin') -Recurse -Filter signtool.exe -ErrorAction SilentlyContinue |
  Where-Object { $_.FullName -match '\\x64\\' } | Sort-Object FullName -Descending | Select-Object -First 1
if (-not $signtool) { Write-Host 'X no SignTool'; exit 1 }
$files = @()
foreach ($pattern in ("$env:YONDER_OPT_FILES" -split "`n")) {
  $pattern = $pattern.Trim(); if (-not $pattern) { continue }
  # ** (any folders) becomes a recursive search from the part before it.
  $base = ($pattern -split '\*\*')[0].TrimEnd('/', '\')
  if (-not $base) { $base = '.' }
  $leaf = Split-Path $pattern -Leaf
  $files += Get-ChildItem -Path $base -Recurse:($pattern -match '\*\*') -File -Filter $leaf -ErrorAction SilentlyContinue
}
if (-not $files) { Write-Host 'X no files match the patterns'; exit 1 }
foreach ($f in $files) {
  $args2 = @('sign', '/f', '.yonder-cert.pfx', '/p', $env:WINDOWS_CERT_PASSWORD, '/fd', 'sha256', '/tr', $env:YONDER_OPT_TIMESTAMP, '/td', 'sha256')
  if ($env:YONDER_OPT_DESCRIPTION) { $args2 += '/d', $env:YONDER_OPT_DESCRIPTION }
  Write-Host "> signing $($f.FullName)"
  & $signtool.FullName @args2 $f.FullName | Out-Host
  if ($LASTEXITCODE) { exit $LASTEXITCODE }
  if ($env:YONDER_OPT_VERIFY -eq 'true') {
    & $signtool.FullName verify /pa $f.FullName | Out-Host
    if ($LASTEXITCODE) { exit $LASTEXITCODE }
  }
}
Write-Host "Signed $($files.Count) file(s)."
