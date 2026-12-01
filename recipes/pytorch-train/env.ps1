# The project's packages, with PyTorch from the CUDA build chosen.
$env:CI = 'true'
$py = $env:YONDER_OPT_PYTHON
if (-not $py -and (Test-Path .python-version)) { $py = (Get-Content .python-version -Raw).Trim() }
if (-not $py) { $py = '3.12' }
& uv venv --allow-existing --python $py .venv; if ($LASTEXITCODE) { exit $LASTEXITCODE }
$index = "https://download.pytorch.org/whl/$env:YONDER_OPT_CUDA"
& uv pip install --python .venv torch torchvision torchaudio --index-url $index; if ($LASTEXITCODE) { exit $LASTEXITCODE }
# The project's dependencies (not the project as a package: training code often isn't one).
if (Test-Path pyproject.toml) { & uv pip install --python .venv -r pyproject.toml --extra-index-url $index }
elseif (Test-Path requirements.txt) { & uv pip install --python .venv -r requirements.txt --extra-index-url $index }
if ($LASTEXITCODE) { exit $LASTEXITCODE }
# Python runs through uv (see python-tests/env.ps1: antivirus tools).
$env:VIRTUAL_ENV = (Resolve-Path .venv).Path
& uv run --no-project python -c "import torch; print('PyTorch', torch.__version__, '| CUDA:', torch.cuda.is_available(), '|', torch.cuda.get_device_name(0) if torch.cuda.is_available() else 'CPU only')"
