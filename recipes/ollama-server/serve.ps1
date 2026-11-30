# Serves until the job is cancelled. Only on the machine itself (127.0.0.1): reach it
# from your computer with `yonder forward <machine> <port>`.
$env:OLLAMA_HOST = "127.0.0.1:$env:YONDER_OPT_PORT"
$env:OLLAMA_KEEP_ALIVE = $env:YONDER_OPT_KEEP_ALIVE
Write-Host "Serving on $env:OLLAMA_HOST. On your computer: yonder forward $env:COMPUTERNAME $env:YONDER_OPT_PORT"
Write-Host 'Stop it by cancelling this job.'
& ollama serve
exit $LASTEXITCODE
