# Starts a temporary server to download the models, then stops it.
$env:OLLAMA_HOST = "127.0.0.1:$env:YONDER_OPT_PORT"
$server = Start-Process -FilePath ollama -ArgumentList 'serve' -PassThru -WindowStyle Hidden
Start-Sleep -Seconds 3
foreach ($m in ("$env:YONDER_OPT_MODELS" -split "`n")) {
  $m = $m.Trim(); if (-not $m) { continue }
  Write-Host "> ollama pull $m"
  & ollama pull $m
  if ($LASTEXITCODE) { Stop-Process -Id $server.Id -Force; exit $LASTEXITCODE }
}
Stop-Process -Id $server.Id -Force -ErrorAction SilentlyContinue
