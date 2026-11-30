Install-Package 'Inno Setup 6' 'JRSoftware.InnoSetup' 'innosetup'
$iscc = Join-Path ${env:ProgramFiles(x86)} 'Inno Setup 6\ISCC.exe'
if (-not (Test-Path $iscc)) { Fail "Inno Setup didn't install where expected ($iscc)" }
