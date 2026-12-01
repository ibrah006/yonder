$major = "$env:YONDER_TOOL_VERSION".Trim()
if (-not $major) { $major = '21' }
$jdk = Get-ChildItem (Join-Path $env:ProgramFiles 'Eclipse Adoptium') -Directory -Filter "jdk-$major*" -ErrorAction SilentlyContinue | Select-Object -First 1
if ($jdk) { Found "Temurin JDK at $($jdk.FullName)" }
Missing "no JDK $major"
