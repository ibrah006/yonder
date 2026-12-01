$encoder = switch ("$env:YONDER_OPT_CODEC-$env:YONDER_OPT_GPU") {
  'h264-true' { 'h264_nvenc' } 'hevc-true' { 'hevc_nvenc' } 'av1-true' { 'av1_nvenc' }
  'h264-false' { 'libx264' } 'hevc-false' { 'libx265' } default { 'libsvtav1' }
}
$quality = if ($env:YONDER_OPT_GPU -eq 'true') { @('-rc', 'vbr', '-cq', $env:YONDER_OPT_QUALITY) } else { @('-crf', $env:YONDER_OPT_QUALITY) }
New-Item -ItemType Directory -Force converted | Out-Null
$files = foreach ($p in ("$env:YONDER_OPT_FILES" -split "`n")) { if ($p.Trim()) { Get-ChildItem -Path $p.Trim() -File -ErrorAction SilentlyContinue } }
if (-not $files) { Write-Host 'X no videos match'; exit 1 }
foreach ($f in $files) {
  $out = Join-Path 'converted' ($f.BaseName + '.mp4')
  $args2 = @('-hide_banner', '-y', '-i', $f.FullName, '-c:v', $encoder) + $quality + @('-c:a', 'aac', '-b:a', '160k')
  if ($env:YONDER_OPT_MAX_HEIGHT) { $args2 += '-vf', "scale=-2:'min($($env:YONDER_OPT_MAX_HEIGHT),ih)'" }
  Write-Host "> $($f.Name) -> $out ($encoder)"
  & ffmpeg @args2 $out; if ($LASTEXITCODE) { exit $LASTEXITCODE }
}
