# The command travels as an environment variable (WSLENV passes it on), never pasted.
$env:YONDER_WSL_COMMAND = $env:YONDER_OPT_COMMAND
$env:WSLENV = 'YONDER_WSL_COMMAND'
$here = (& wsl.exe -d Ubuntu -u root wslpath -a ((Get-Location).Path -replace '\\', '/')).Trim()
& wsl.exe -d Ubuntu -u root --cd $here -- bash -lc 'eval "$YONDER_WSL_COMMAND"'
exit $LASTEXITCODE
