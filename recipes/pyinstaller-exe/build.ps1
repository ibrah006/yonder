# PyInstaller in a throwaway environment with the project installed.
$env:CI = 'true'
$py = $env:YONDER_OPT_PYTHON
if (-not $py -and (Test-Path .python-version)) { $py = (Get-Content .python-version -Raw).Trim() }
if (-not $py) { $py = '3.12' }
if (-not (Test-Path -LiteralPath $env:YONDER_OPT_ENTRY)) { Write-Host "X there's no $env:YONDER_OPT_ENTRY in the project"; exit 1 }
& uv venv --allow-existing --python $py .yonder-build-venv; if ($LASTEXITCODE) { exit $LASTEXITCODE }
$deps = @('pyinstaller')
# The project's dependencies (not the project as a package: apps often aren't one).
if (Test-Path pyproject.toml) { $deps += '-r', 'pyproject.toml' }
if (Test-Path requirements.txt) { $deps += '-r', 'requirements.txt' }
& uv pip install --python .yonder-build-venv @deps; if ($LASTEXITCODE) { exit $LASTEXITCODE }
$args2 = @('--noconfirm', '--clean')
if ($env:YONDER_OPT_ONEFILE -eq 'true') { $args2 += '--onefile' }
if ($env:YONDER_OPT_WINDOWED -eq 'true') { $args2 += '--windowed' }
if ($env:YONDER_OPT_NAME) { $args2 += '--name', $env:YONDER_OPT_NAME }
if ($env:YONDER_OPT_ICON) { $args2 += '--icon', $env:YONDER_OPT_ICON }
Remove-Item -Recurse -Force dist -ErrorAction SilentlyContinue
# Through uv: some antivirus tools block an environment's own programs.
& uv run --no-project --python .yonder-build-venv python -m PyInstaller @args2 $env:YONDER_OPT_ENTRY
if ($LASTEXITCODE) { exit $LASTEXITCODE }
Get-ChildItem dist | ForEach-Object { Write-Host "  dist\$($_.Name)" }
