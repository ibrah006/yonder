$exe = Join-Path $HOME '.deno\bin\deno.exe'
if (Test-Path $exe) { Found ((& $exe --version) | Select-Object -First 1) }
Missing "Deno isn't installed for $env:USERNAME"
