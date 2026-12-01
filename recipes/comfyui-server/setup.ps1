# ComfyUI lives in the build account's AppData; models go in its models\ folder.
$dir = Join-Path $env:LOCALAPPDATA 'yonder\comfyui'
if (-not (Test-Path (Join-Path $dir '.git'))) { & git clone --depth 1 https://github.com/comfyanonymous/ComfyUI $dir } else { & git -C $dir pull --ff-only }
if ($LASTEXITCODE) { exit $LASTEXITCODE }
& uv venv --allow-existing --python 3.12 (Join-Path $dir '.venv'); if ($LASTEXITCODE) { exit $LASTEXITCODE }
& uv pip install --python (Join-Path $dir '.venv') torch torchvision torchaudio --index-url "https://download.pytorch.org/whl/$env:YONDER_OPT_CUDA"
if ($LASTEXITCODE) { exit $LASTEXITCODE }
& uv pip install --python (Join-Path $dir '.venv') -r (Join-Path $dir 'requirements.txt')
exit $LASTEXITCODE
