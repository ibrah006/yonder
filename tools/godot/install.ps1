$v = "$env:YONDER_TOOL_VERSION".Trim()
if (-not $v) { Fail 'no Godot version was asked for' }
$dir = Join-Path $env:LOCALAPPDATA "yonder\godot\$v"
New-Item -ItemType Directory -Force $dir | Out-Null
$base = "https://github.com/godotengine/godot/releases/download/$v-stable"
Step "downloading Godot $v"
$zip = Join-Path $env:TEMP "godot-$v.zip"
Invoke-WebRequest -UseBasicParsing "$base/Godot_v$v-stable_win64.exe.zip" -OutFile $zip
Expand-Archive -LiteralPath $zip -DestinationPath $dir -Force
# The main program (the _console one is a wrapper that finds it by its own name).
Get-ChildItem $dir -Filter 'Godot_v*_win64.exe' | Copy-Item -Destination (Join-Path $dir 'godot.exe') -Force
Step "downloading the export templates (large)"
$tpz = Join-Path $env:TEMP "godot-$v-templates.zip"  # a .tpz is a zip; Expand-Archive wants the name
Invoke-WebRequest -UseBasicParsing "$base/Godot_v$v-stable_export_templates.tpz" -OutFile $tpz
$tmp = Join-Path $env:TEMP "godot-templates-$v"
Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
Expand-Archive -LiteralPath $tpz -DestinationPath $tmp -Force
$dest = Join-Path $env:APPDATA "Godot\export_templates\$v.stable"
New-Item -ItemType Directory -Force (Split-Path $dest) | Out-Null
Remove-Item -Recurse -Force $dest -ErrorAction SilentlyContinue
Move-Item (Join-Path $tmp 'templates') $dest
Remove-Item -LiteralPath $zip, $tpz -ErrorAction SilentlyContinue
