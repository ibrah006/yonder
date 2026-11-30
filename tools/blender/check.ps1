$exe = Get-ChildItem (Join-Path $env:ProgramFiles 'Blender Foundation') -Recurse -Filter blender.exe -ErrorAction SilentlyContinue | Sort-Object FullName -Descending | Select-Object -First 1
if ($exe) { Found ((& $exe.FullName --version) | Select-Object -First 1) }
Missing 'Blender is not installed'
