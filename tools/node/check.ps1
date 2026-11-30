# The Node a version spec (lts, 20, 20.11.1, lts/*) was set up as: recorded by install.
$spec = "$env:YONDER_TOOL_VERSION".Trim().TrimStart('v')
if (-not $spec) { $spec = 'lts' }
$record = Join-Path $env:LOCALAPPDATA ("yonder\node\spec-" + ($spec -replace '[^A-Za-z0-9.]', '_') + '.txt')
if (Test-Path $record) {
  $dir = (Get-Content $record -Raw).Trim()
  if (Test-Path (Join-Path $dir 'node.exe')) { Found "Node.js $(& (Join-Path $dir 'node.exe') --version) for $spec" }
}
Missing "no Node.js $spec for $env:USERNAME"
