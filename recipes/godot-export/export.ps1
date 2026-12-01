$godot = Join-Path $env:LOCALAPPDATA "yonder\godot\$env:YONDER_OPT_GODOT\godot.exe"
New-Item -ItemType Directory -Force (Split-Path $env:YONDER_OPT_OUTPUT) -ErrorAction SilentlyContinue | Out-Null
# Import the project once (first run on this machine), then export.
& $godot --headless --import 2>&1 | Out-Host
$mode = if ($env:YONDER_OPT_DEBUG -eq 'true') { '--export-debug' } else { '--export-release' }
& $godot --headless $mode $env:YONDER_OPT_PRESET $env:YONDER_OPT_OUTPUT
exit $LASTEXITCODE
