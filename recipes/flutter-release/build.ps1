# Builds the release: `shorebird release` (patchable later) or `flutter build`, with the
# options chosen. Sets $env:YONDER_APP_* for the packaging step.
$ErrorActionPreference = 'Continue'
$env:CI = 'true'
function Fail([string]$m) { Write-Host "X $m" -ForegroundColor Red; exit 1 }

$target = $env:YONDER_OPT_TARGET
$name = (Select-String -Path pubspec.yaml -Pattern '^name:\s*(\S+)').Matches[0].Groups[1].Value
$full = (Select-String -Path pubspec.yaml -Pattern '^version:\s*(\S+)').Matches | Select-Object -First 1 | ForEach-Object { $_.Groups[1].Value }
if (-not $full) { $full = '1.0.0' }
$version = if ($env:YONDER_OPT_BUILD_NAME) { $env:YONDER_OPT_BUILD_NAME } else { $full.Split('+')[0] }
$build = if ($env:YONDER_OPT_BUILD_NUMBER) { $env:YONDER_OPT_BUILD_NUMBER } elseif ($full -match '\+(\d+)') { $Matches[1] } else { '' }
$env:YONDER_APP_NAME = $name
$env:YONDER_APP_VERSION = $version
$env:YONDER_APP_FULL_VERSION = if ($build) { "$version+$build" } else { $version }

# Arguments for flutter build (Shorebird passes them on after `--`).
$flutterArgs = @()
if ($env:YONDER_OPT_BUILD_NAME) { $flutterArgs += "--build-name=$env:YONDER_OPT_BUILD_NAME" }
if ($env:YONDER_OPT_BUILD_NUMBER) { $flutterArgs += "--build-number=$env:YONDER_OPT_BUILD_NUMBER" }
foreach ($define in ("$env:YONDER_OPT_DEFINES" -split "`n")) {
  if ($define.Trim()) { $flutterArgs += "--dart-define=$($define.Trim())" }
}
if ($env:YONDER_OPT_DEFINE_FILE) {
  if (-not (Test-Path -LiteralPath $env:YONDER_OPT_DEFINE_FILE)) {
    Fail "$env:YONDER_OPT_DEFINE_FILE isn't in the project's copy; list it in .yonderinclude so it's sent"
  }
  $flutterArgs += "--dart-define-from-file=$env:YONDER_OPT_DEFINE_FILE"
}
# Arguments both understand.
$args2 = @()
if ($env:YONDER_OPT_FLAVOR) { $args2 += "--flavor=$env:YONDER_OPT_FLAVOR" }
if ($env:YONDER_OPT_OBFUSCATE -eq 'true') {
  $symbols = "symbols\$version\$target"
  # Never delete symbols: an earlier build's are kept aside.
  if (Test-Path $symbols) { Move-Item $symbols "$symbols-old-$(Get-Date -Format 'yyyyMMdd-HHmmss')" }
  $args2 += '--obfuscate', "--split-debug-info=$symbols"
}

# Android builds: the JDK and SDK the recipe set up.
if ($target -in 'apk', 'appbundle') {
  $jdk = Get-ChildItem (Join-Path $env:ProgramFiles 'Eclipse Adoptium') -Directory -Filter 'jdk-17*' | Select-Object -First 1
  if ($jdk) { $env:JAVA_HOME = $jdk.FullName }
  $env:ANDROID_HOME = Join-Path $env:LOCALAPPDATA 'Android\Sdk'
}

# Releases build from scratch: CMake refuses a cache from another Visual Studio or
# Flutter, Flutter skips the Dart compile (and writes no symbols) when its cache says
# it's up to date, and nothing stale should reach users.
Remove-Item -Recurse -Force .dart_tool\flutter_build, "build\$target" -ErrorAction SilentlyContinue

if ($env:YONDER_OPT_SHOREBIRD -eq 'true') {
  if (-not (Test-Path shorebird.yaml)) {
    Fail 'the project has no shorebird.yaml: run `shorebird init` in it once on your computer and commit the file'
  }
  if (-not $env:SHOREBIRD_TOKEN) { Fail 'the SHOREBIRD_TOKEN secret is missing (shorebird login:ci, then save it in Yonder)' }
  if (-not $build) { Fail 'Shorebird names releases <version>+<build>: give pubspec a build number, e.g. 1.2.3+4' }
  # Shorebird builds with its own copy of Flutter: the same version, so the release is
  # what was developed and tested.
  $flutterVersion = ((& $env:YONDER_FLUTTER --version --machine | Out-String) | ConvertFrom-Json).frameworkVersion
  Write-Host "Shorebird release $name $version+$build for $target (Flutter $flutterVersion)"
  & shorebird release $target "--flutter-version=$flutterVersion" @args2 -- @flutterArgs
} else {
  Write-Host "flutter build $target $name $version"
  & $env:YONDER_FLUTTER build $target --release @args2 @flutterArgs
}
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
if ($env:YONDER_OPT_OBFUSCATE -eq 'true' -and -not (Get-ChildItem $symbols -Filter *.symbols -ErrorAction SilentlyContinue)) {
  Fail "no debug symbols were written to $symbols"
}
