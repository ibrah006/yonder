# WiX through dotnet (signed): some antivirus tools block the tool's own wix.exe.
$dll = (Get-ChildItem (Join-Path $HOME '.dotnet\tools\.store\wix') -Recurse -Filter wix.dll | Select-Object -First 1).FullName
$dotnet = Join-Path $env:ProgramFiles 'dotnet\dotnet.exe'
function wix { & $dotnet $dll @args }
foreach ($e in ("$env:YONDER_OPT_EXTENSIONS" -split "`n")) { if ($e.Trim()) { wix extension add --global $e.Trim() } }
$args2 = @('build', $env:YONDER_OPT_SOURCE, '-o', $env:YONDER_OPT_OUTPUT)
foreach ($d in ("$env:YONDER_OPT_DEFINES" -split "`n")) { if ($d.Trim()) { $args2 += '-d', $d.Trim() } }
foreach ($e in ("$env:YONDER_OPT_EXTENSIONS" -split "`n")) { if ($e.Trim()) { $args2 += '-ext', $e.Trim() } }
New-Item -ItemType Directory -Force (Split-Path $env:YONDER_OPT_OUTPUT) -ErrorAction SilentlyContinue | Out-Null
wix @args2
exit $LASTEXITCODE
