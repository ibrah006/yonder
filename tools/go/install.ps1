Install-Package 'Go' 'GoLang.Go' 'golang'
if (-not (Test-Path (Join-Path $env:ProgramFiles 'Go\bin\go.exe')) -and -not (Has go)) { Fail "Go didn't install (output above)" }
