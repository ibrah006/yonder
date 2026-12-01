$exe = Join-Path $HOME '.dotnet\tools\wix.exe'
if (Test-Path $exe) { Found "WiX $(& $exe --version)" }
Missing "WiX isn't installed for $env:USERNAME"
