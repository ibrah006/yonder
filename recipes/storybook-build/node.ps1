# Puts the Node.js the recipe set up first on PATH for the next steps.
$spec = "$env:YONDER_TOOL_NODE_VERSION".Trim().TrimStart('v')
if (-not $spec) { $spec = 'lts' }
$record = Join-Path $env:LOCALAPPDATA ("yonder\node\spec-" + ($spec -replace '[^A-Za-z0-9.]', '_') + '.txt')
if (-not (Test-Path $record)) { Write-Host "X Node.js $spec isn't set up here (Recipes ▸ Set up)"; exit 1 }
$dir = (Get-Content $record -Raw).Trim()
$env:Path = "$dir;$env:Path"
$env:CI = 'true'
Write-Host "Node.js $(& node --version), npm $(& npm --version)"
