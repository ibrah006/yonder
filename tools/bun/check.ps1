$bun = Join-Path $HOME '.bun\bin\bun.exe'
if (Test-Path $bun) { Found "Bun $(& $bun --version)" }
Missing "Bun isn't installed for $env:USERNAME"
