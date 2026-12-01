$file = Join-Path $env:TEMP "scoop-download-$PID"
Invoke-WebRequest -UseBasicParsing $env:YONDER_OPT_URL -OutFile $file
$hash = (Get-FileHash $file -Algorithm SHA256).Hash.ToLower()
Remove-Item -LiteralPath $file
$manifest = [ordered]@{
  version = $env:YONDER_OPT_VERSION
  description = $env:YONDER_OPT_DESCRIPTION
  homepage = $env:YONDER_OPT_HOMEPAGE
  license = $env:YONDER_OPT_LICENSE
  url = $env:YONDER_OPT_URL
  hash = $hash
}
$bins = @("$env:YONDER_OPT_BIN" -split "`n" | ForEach-Object { $_.Trim() } | Where-Object { $_ })
if ($bins.Count -eq 1) { $manifest.bin = $bins[0] } elseif ($bins.Count -gt 1) { $manifest.bin = $bins }
New-Item -ItemType Directory -Force bucket | Out-Null
$out = "bucket\$env:YONDER_OPT_NAME.json"
$manifest | ConvertTo-Json -Depth 4 | Set-Content -Path $out -Encoding UTF8
Get-Content $out
