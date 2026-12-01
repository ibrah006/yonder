& uv pip install --python .venv papermill ipykernel; if ($LASTEXITCODE) { exit $LASTEXITCODE }
New-Item -ItemType Directory -Force notebook-runs | Out-Null
$out = "notebook-runs\$([IO.Path]::GetFileNameWithoutExtension($env:YONDER_OPT_NOTEBOOK))-$(Get-Date -Format 'yyyyMMdd-HHmmss').ipynb"
$args2 = @('-m', 'papermill', $env:YONDER_OPT_NOTEBOOK, $out, '--log-output')
foreach ($p in ("$env:YONDER_OPT_PARAMETERS" -split "`n")) {
  if ($p.Trim()) { $name, $value = $p.Trim().Split('=', 2); $args2 += '-r', $name, $value }
}
& uv run --no-project python @args2
exit $LASTEXITCODE
