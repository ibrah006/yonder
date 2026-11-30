$iscc = Join-Path ${env:ProgramFiles(x86)} 'Inno Setup 6\ISCC.exe'
if (Test-Path $iscc) { Found "Inno Setup 6 at $iscc" }
Missing 'Inno Setup 6 is not installed'
