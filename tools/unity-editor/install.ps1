$version = "$env:YONDER_TOOL_VERSION".Trim()
if (-not $version) { Fail 'no Unity version was asked for' }
$hub = Join-Path $env:ProgramFiles 'Unity Hub\Unity Hub.exe'
if (-not (Test-Path $hub)) { Install-Package 'Unity Hub' 'Unity.UnityHub' 'unity-hub' }
Step "installing Unity $version through Unity Hub (large; can take a long time)"
& $hub -- --headless install --version $version
if (-not (Test-Path (Join-Path $env:ProgramFiles "Unity\Hub\Editor\$version\Editor\Unity.exe"))) {
  Fail "Unity Hub didn't install $version; some versions need their changeset: install it in Unity Hub on the machine"
}
