# A virtual environment with the project's Python and its packages, made by uv.
$env:CI = 'true'
$py = $env:YONDER_OPT_PYTHON
if (-not $py -and (Test-Path .python-version)) { $py = (Get-Content .python-version -Raw).Trim() }
if (-not $py) { $py = '3.12' }
switch ($env:YONDER_OPT_DEPS) {
  'poetry' {
    & uv venv --python $py .venv; if ($LASTEXITCODE) { exit $LASTEXITCODE }
    & uv tool run poetry config virtualenvs.in-project true
    & uv tool run poetry install --no-interaction
  }
  'pip' {
    & uv venv --python $py .venv; if ($LASTEXITCODE) { exit $LASTEXITCODE }
    $reqs = Get-ChildItem -Filter 'requirements*.txt' | ForEach-Object { '-r'; $_.Name }
    & uv pip install --python .venv @reqs pytest pytest-cov
  }
  default { & uv sync --python $py --all-extras }
}
if ($LASTEXITCODE) { exit $LASTEXITCODE }
$env:VIRTUAL_ENV = (Resolve-Path .venv).Path
$env:Path = (Join-Path $env:VIRTUAL_ENV 'Scripts') + ';' + $env:Path
& python --version
