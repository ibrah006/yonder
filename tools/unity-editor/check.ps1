$version = "$env:YONDER_TOOL_VERSION".Trim()
$exe = Join-Path $env:ProgramFiles "Unity\Hub\Editor\$version\Editor\Unity.exe"
if ($version -and (Test-Path $exe)) { Found "Unity $version" }
Missing "Unity $version is not installed"
