$uv = Join-Path $HOME '.local\bin\uv.exe'
if (Test-Path $uv) { Found (& $uv --version) }
Missing "uv isn't installed for $env:USERNAME"
