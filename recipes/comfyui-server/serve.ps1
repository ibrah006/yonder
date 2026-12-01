# Serves until the job is cancelled, on the machine only: `yonder forward` reaches it.
$dir = Join-Path $env:LOCALAPPDATA 'yonder\comfyui'
Write-Host "ComfyUI on port $env:YONDER_OPT_PORT. On your computer: yonder forward $env:COMPUTERNAME $env:YONDER_OPT_PORT, then open http://localhost:$env:YONDER_OPT_PORT"
Write-Host "Models go in $dir\models (checkpoints\, loras\…). Stop it by cancelling this job."
$args2 = @('main.py', '--listen', '127.0.0.1', '--port', $env:YONDER_OPT_PORT)
if ($env:YONDER_OPT_CUDA -eq 'cpu') { $args2 += '--cpu' }
Push-Location $dir
& uv run --no-project --python .venv python @args2
$code = $LASTEXITCODE
Pop-Location
exit $code
