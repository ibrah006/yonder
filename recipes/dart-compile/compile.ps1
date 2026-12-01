$dart = Join-Path (Split-Path $env:YONDER_FLUTTER) 'dart.bat'
$name = [IO.Path]::GetFileNameWithoutExtension($env:YONDER_OPT_ENTRY)
New-Item -ItemType Directory -Force build\bin | Out-Null
$ext = if ($env:YONDER_OPT_KIND -eq 'exe') { '.exe' } else { '.aot' }
& $dart compile $env:YONDER_OPT_KIND $env:YONDER_OPT_ENTRY -o "build\bin\$name$ext"
exit $LASTEXITCODE
