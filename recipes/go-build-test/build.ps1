$env:CI = 'true'
& go version
if ($env:YONDER_OPT_TEST -eq 'true') {
  $t = @('test')
  if ($env:YONDER_OPT_RACE -eq 'true') { $t += '-race' }
  & go @t $env:YONDER_OPT_PACKAGES; if ($LASTEXITCODE) { exit $LASTEXITCODE }
}
Remove-Item -Recurse -Force bin -ErrorAction SilentlyContinue
foreach ($target in ("$env:YONDER_OPT_TARGETS" -split "`n")) {
  $target = $target.Trim(); if (-not $target) { continue }
  $os, $arch = $target.Split('/')
  $env:GOOS = $os; $env:GOARCH = $arch; $env:CGO_ENABLED = '0'
  $out = "bin\$os-$arch\"
  New-Item -ItemType Directory -Force $out | Out-Null
  $b = @('build', '-o', $out)
  if ($env:YONDER_OPT_LDFLAGS) { $b += "-ldflags=$env:YONDER_OPT_LDFLAGS" }
  Write-Host "> go build for $target"
  & go @b $env:YONDER_OPT_PACKAGES; if ($LASTEXITCODE) { exit $LASTEXITCODE }
}
Remove-Item Env:GOOS, Env:GOARCH -ErrorAction SilentlyContinue
