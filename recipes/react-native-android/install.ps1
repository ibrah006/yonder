# Installs the project's packages with its package manager.
$frozen = $env:YONDER_OPT_FROZEN -eq 'true'
switch ($env:YONDER_OPT_PM) {
  'pnpm' { if ($frozen) { & pnpm install --frozen-lockfile } else { & pnpm install } }
  'yarn' { if ($frozen) { & yarn install --immutable } else { & yarn install } }
  'bun' { if ($frozen) { & bun install --frozen-lockfile } else { & bun install } }
  default { if ($frozen -and (Test-Path package-lock.json)) { & npm ci } else { & npm install } }
}
exit $LASTEXITCODE
