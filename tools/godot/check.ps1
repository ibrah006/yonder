$v = "$env:YONDER_TOOL_VERSION".Trim()
$exe = Join-Path $env:LOCALAPPDATA "yonder\godot\$v\godot.exe"
$templates = Join-Path $env:APPDATA "Godot\export_templates\$v.stable"
if ($v -and (Test-Path $exe) -and (Test-Path $templates)) { Found "Godot $v with export templates" }
Missing "Godot $v isn't set up for $env:USERNAME"
