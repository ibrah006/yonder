$spec = "$env:YONDER_TOOL_VERSION".Trim().TrimStart('v')
if (-not $spec) { $spec = 'lts' }
[Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor 3072
$index = Invoke-RestMethod -UseBasicParsing 'https://nodejs.org/dist/index.json'
$pick = switch -Regex ($spec) {
  '^(lts|lts/\*|node|latest-lts)$' { $index | Where-Object { $_.lts } | Select-Object -First 1 }
  '^(latest|current)$' { $index | Select-Object -First 1 }
  '^lts/(.+)$' { $name = $Matches[1]; $index | Where-Object { "$($_.lts)" -eq $name } | Select-Object -First 1 }
  '^\d+(\.\d+)?$' { $prefix = "v$spec."; $index | Where-Object { $_.version.StartsWith($prefix) } | Select-Object -First 1 }
  default { $index | Where-Object { $_.version -eq "v$spec" } | Select-Object -First 1 }
}
if (-not $pick) { Fail "Node.js has no version matching $spec" }
$version = $pick.version.TrimStart('v')
$root = Join-Path $env:LOCALAPPDATA 'yonder\node'
$dir = Join-Path $root "node-v$version-win-x64"
if (-not (Test-Path (Join-Path $dir 'node.exe'))) {
  Step "downloading Node.js $version"
  New-Item -ItemType Directory -Force $root | Out-Null
  $zip = Join-Path $env:TEMP "node-v$version-win-x64.zip"
  Invoke-WebRequest -UseBasicParsing "https://nodejs.org/dist/v$version/node-v$version-win-x64.zip" -OutFile $zip
  Expand-Archive -LiteralPath $zip -DestinationPath $root -Force
  Remove-Item -LiteralPath $zip -ErrorAction SilentlyContinue
}
if (-not (Test-Path (Join-Path $dir 'node.exe'))) { Fail "Node.js $version didn't unpack into $dir" }
# pnpm and yarn, as projects pin them (packageManager in package.json).
$env:Path = "$dir;$env:Path"
# Node 25+ no longer ships corepack: add it with npm.
$corepack = Join-Path $dir 'corepack.cmd'
if (-not (Test-Path $corepack)) { & (Join-Path $dir 'npm.cmd') install --global --prefix $dir corepack 2>$null | Out-Null }
if (Test-Path $corepack) { & $corepack enable --install-directory $dir 2>$null | Out-Null }
else { Step "corepack isn't available; pnpm and yarn projects won't find them" }
Set-Content -LiteralPath (Join-Path $root ("spec-" + ($spec -replace '[^A-Za-z0-9.]', '_') + '.txt')) -Value $dir
Step "Node.js $version for $spec, at $dir"
