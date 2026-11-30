$go = Join-Path $env:ProgramFiles 'Go\bin\go.exe'
if (Test-Path $go) { Found (& $go version) }
if (Has go) { Found (& go version) }
Missing 'Go is not installed'
