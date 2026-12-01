$wix = Join-Path $HOME '.dotnet\tools\wix.exe'
$env:Path = "$env:ProgramFiles\dotnet;$env:Path"
foreach ($e in ("$env:YONDER_OPT_EXTENSIONS" -split "`n")) { if ($e.Trim()) { & $wix extension add --global $e.Trim() } }
$args2 = @('build', $env:YONDER_OPT_SOURCE, '-o', $env:YONDER_OPT_OUTPUT)
foreach ($d in ("$env:YONDER_OPT_DEFINES" -split "`n")) { if ($d.Trim()) { $args2 += '-d', $d.Trim() } }
foreach ($e in ("$env:YONDER_OPT_EXTENSIONS" -split "`n")) { if ($e.Trim()) { $args2 += '-ext', $e.Trim() } }
New-Item -ItemType Directory -Force (Split-Path $env:YONDER_OPT_OUTPUT) -ErrorAction SilentlyContinue | Out-Null
& $wix @args2
exit $LASTEXITCODE
