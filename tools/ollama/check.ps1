$exe = Join-Path $env:LOCALAPPDATA 'Programs\Ollama\ollama.exe'
if (Test-Path $exe) { Found ((& $exe --version) | Select-Object -Last 1) }
Missing "Ollama isn't installed for $env:USERNAME"
