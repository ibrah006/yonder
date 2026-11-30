$version = $env:YONDER_TOOL_UNITY_EDITOR_VERSION
$unity = Join-Path $env:ProgramFiles "Unity\Hub\Editor\$version\Editor\Unity.exe"
if (-not (Test-Path $unity)) { Write-Host "X Unity $version isn't installed"; exit 1 }
$project = (Get-Location).Path
$common = @('-batchmode', '-nographics', '-quit', '-projectPath', $project, '-logFile', (Join-Path $project 'unity-build.log'))
if ($env:YONDER_OPT_LICENSE -eq 'true') { $common += '-username', $env:UNITY_EMAIL, '-password', $env:UNITY_PASSWORD, '-serial', $env:UNITY_SERIAL }
if ($env:YONDER_OPT_TARGET -eq 'method') {
  $args2 = $common + @('-executeMethod', $env:YONDER_OPT_METHOD)
} else {
  $out = Join-Path $project "$env:YONDER_OPT_OUTPUT\$((Split-Path $project -Leaf)).exe"
  $args2 = $common + @('-buildTarget', 'Win64', '-buildWindows64Player', $out)
}
Write-Host "Unity $version, building (the log comes back as unity-build.log)"
$p = Start-Process -FilePath $unity -ArgumentList $args2 -Wait -PassThru -NoNewWindow
Get-Content unity-build.log -Tail 40 -ErrorAction SilentlyContinue
exit $p.ExitCode
