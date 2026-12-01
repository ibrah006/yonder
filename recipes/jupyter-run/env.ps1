# A virtual environment with the project's Python and its packages, made by uv.
$env:CI = 'true'
$py = $env:YONDER_OPT_PYTHON
if (-not $py -and (Test-Path .python-version)) { $py = (Get-Content .python-version -Raw).Trim() }
if (-not $py) { $py = '3.12' }
switch ($env:YONDER_OPT_DEPS) {
  'poetry' {
    & uv venv --allow-existing --python $py .venv; if ($LASTEXITCODE) { exit $LASTEXITCODE }
    & uv tool run poetry config virtualenvs.in-project true
    & uv tool run poetry install --no-interaction
  }
  'pip' {
    & uv venv --allow-existing --python $py .venv; if ($LASTEXITCODE) { exit $LASTEXITCODE }
    $reqs = Get-ChildItem -Filter 'requirements*.txt' | ForEach-Object { '-r'; $_.Name }
    & uv pip install --python .venv @reqs pytest pytest-cov
  }
  default { & uv sync --python $py --all-extras }
}
if ($LASTEXITCODE) { exit $LASTEXITCODE }
# Python runs through uv (`uv run`): some antivirus tools (Trend Micro) block an
# environment's own python.exe when PowerShell starts it, but not when uv does.
$env:VIRTUAL_ENV = (Resolve-Path .venv).Path
& uv run --no-project python --version
