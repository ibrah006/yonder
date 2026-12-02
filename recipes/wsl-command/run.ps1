# The command goes into a script file (never through a command line, where Windows
# PowerShell would strip its quotes), which bash in Ubuntu runs in the project's copy.
$script = '.yonder-wsl-command.sh'
[IO.File]::WriteAllText((Join-Path (Get-Location) $script), "set -e`n$env:YONDER_OPT_COMMAND`n")
$here = (& wsl.exe -d Ubuntu -u root wslpath -a ((Get-Location).Path -replace '\\', '/')).Trim()
& wsl.exe -d Ubuntu -u root --cd $here -- bash -l $script
$code = $LASTEXITCODE
Remove-Item -LiteralPath $script -ErrorAction SilentlyContinue
exit $code
