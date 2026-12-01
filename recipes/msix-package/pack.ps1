$bin = Get-ChildItem (Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\bin') -Directory -ErrorAction SilentlyContinue |
  Where-Object { Test-Path (Join-Path $_.FullName 'x64\makeappx.exe') } | Sort-Object Name -Descending | Select-Object -First 1
if (-not $bin) { Write-Host 'X no MakeAppx (Windows SDK)'; exit 1 }
$x64 = Join-Path $bin.FullName 'x64'
if (-not (Test-Path (Join-Path $env:YONDER_OPT_FOLDER 'AppxManifest.xml'))) { Write-Host "X no AppxManifest.xml in $env:YONDER_OPT_FOLDER"; exit 1 }
New-Item -ItemType Directory -Force (Split-Path $env:YONDER_OPT_OUTPUT) -ErrorAction SilentlyContinue | Out-Null
& (Join-Path $x64 'makeappx.exe') pack /d $env:YONDER_OPT_FOLDER /p $env:YONDER_OPT_OUTPUT /o
if ($LASTEXITCODE) { exit $LASTEXITCODE }
if ($env:YONDER_OPT_SIGN -eq 'true') {
  & (Join-Path $x64 'signtool.exe') sign /f .yonder-cert.pfx /p $env:WINDOWS_CERT_PASSWORD /fd sha256 $env:YONDER_OPT_OUTPUT
  exit $LASTEXITCODE
}
