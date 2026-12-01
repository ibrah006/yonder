# Picks the Flutter this build uses, links it into the project (fvm), and puts it on
# PATH for the next steps ($env:YONDER_FLUTTER).
$ErrorActionPreference = 'Continue'
$env:CI = 'true'
function Fail([string]$m) { Write-Host "X $m" -ForegroundColor Red; exit 1 }

if ($env:YONDER_OPT_FLUTTER -eq 'machine') {
  $cmd = Get-Command flutter -ErrorAction SilentlyContinue | Select-Object -First 1
  $default = Join-Path $HOME 'fvm\default\bin\flutter.bat'
  if ($cmd) { $flutter = $cmd.Source }
  elseif (Test-Path $default) { $flutter = $default }
  else { Fail "there's no Flutter for $env:USERNAME on this machine: set it up (Recipes ▸ Set up), or choose the project's version" }
} else {
  $version = $env:YONDER_OPT_FLUTTER_VERSION
  if (-not $version -and (Test-Path .fvmrc)) { $version = (Get-Content .fvmrc -Raw | ConvertFrom-Json).flutter }
  if (-not $version -and (Test-Path .fvm\fvm_config.json)) {
    $version = (Get-Content .fvm\fvm_config.json -Raw | ConvertFrom-Json).flutterSdkVersion
  }
  if (-not $version -and (Test-Path pubspec.yaml)) {
    $pin = Select-String -Path pubspec.yaml -Pattern '^\s+flutter:\s*["'']?(\d+\.\d+\.\d+)["'']?\s*$' | Select-Object -First 1
    if ($pin) { $version = $pin.Matches[0].Groups[1].Value }
  }
  if (-not $version) {
    Fail 'the project pins no Flutter version: run `fvm use <version>` in it and commit .fvmrc, or choose a version'
  }
  & fvm use $version --force --skip-pub-get
  if ($LASTEXITCODE -ne 0 -or -not (Test-Path .fvm\flutter_sdk\bin\flutter.bat)) { Fail "fvm couldn't link Flutter $version here" }
  $flutter = (Resolve-Path .fvm\flutter_sdk\bin\flutter.bat).Path
}
$env:YONDER_FLUTTER = $flutter
$env:Path = (Split-Path $flutter) + ';' + $env:Path
& $flutter config --no-analytics | Out-Null
& $flutter --version
