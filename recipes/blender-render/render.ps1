$blender = Get-ChildItem (Join-Path $env:ProgramFiles 'Blender Foundation') -Recurse -Filter blender.exe -ErrorAction SilentlyContinue | Sort-Object FullName -Descending | Select-Object -First 1
if (-not $blender) { Write-Host 'X Blender is not installed'; exit 1 }
if (-not (Test-Path -LiteralPath $env:YONDER_OPT_FILE)) { Write-Host "X there's no $env:YONDER_OPT_FILE in the project"; exit 1 }
New-Item -ItemType Directory -Force renders | Out-Null
$out = Join-Path (Resolve-Path renders).Path 'frame_####'
$args2 = @('-b', $env:YONDER_OPT_FILE, '-o', $out)
if ($env:YONDER_OPT_ENGINE -and $env:YONDER_OPT_ENGINE -ne 'scene') { $args2 += '-E', $env:YONDER_OPT_ENGINE }
if ($env:YONDER_OPT_FORMAT -and $env:YONDER_OPT_FORMAT -ne 'scene') { $args2 += '-F', $env:YONDER_OPT_FORMAT }
switch ($env:YONDER_OPT_FRAMES) {
  'one' { $args2 += '-f', $env:YONDER_OPT_FRAME }
  'range' { $args2 += '-s', $env:YONDER_OPT_FRAME, '-e', $env:YONDER_OPT_FRAME_END, '-a' }
  default { $args2 += '-a' }
}
# Options after "--" go to Cycles: pick the GPU.
if ($env:YONDER_OPT_GPU -eq 'true') { $args2 += '--', '--cycles-device', 'OPTIX+CUDA' }
& $blender.FullName @args2
exit $LASTEXITCODE
