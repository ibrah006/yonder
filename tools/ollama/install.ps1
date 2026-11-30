Step "installing Ollama for $env:USERNAME"
$setup = Join-Path $env:TEMP 'OllamaSetup.exe'
Invoke-WebRequest -UseBasicParsing 'https://ollama.com/download/OllamaSetup.exe' -OutFile $setup
$p = Start-Process -FilePath $setup -ArgumentList '/VERYSILENT', '/NORESTART', '/SUPPRESSMSGBOXES' -PassThru
$p.WaitForExit()
Remove-Item -LiteralPath $setup -ErrorAction SilentlyContinue
if (-not (Test-Path (Join-Path $env:LOCALAPPDATA 'Programs\Ollama\ollama.exe'))) { Fail "Ollama didn't install (exit $($p.ExitCode))" }
# The installer starts its tray app; the recipe runs its own server.
Get-Process 'ollama app' -ErrorAction SilentlyContinue | Stop-Process -Force
