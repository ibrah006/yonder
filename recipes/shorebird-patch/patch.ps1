# Builds a Shorebird patch for a release and publishes it to the chosen track.
$ErrorActionPreference = 'Continue'
$env:CI = 'true'
function Fail([string]$m) { Write-Host "X $m" -ForegroundColor Red; exit 1 }

if (-not $env:SHOREBIRD_TOKEN) { Fail 'the SHOREBIRD_TOKEN secret is missing (shorebird login:ci, then save it in Yonder)' }
$target = $env:YONDER_OPT_TARGET
$release = $env:YONDER_OPT_RELEASE_VERSION
if (-not $release) {
  $release = (Select-String -Path pubspec.yaml -Pattern '^version:\s*(\S+)').Matches | Select-Object -First 1 | ForEach-Object { $_.Groups[1].Value }
}
if ($release -notmatch '^\d+\.\d+\.\d+\+\d+$') { Fail "patches name their release as <version>+<build>; pubspec says $release" }
$version = $release.Split('+')[0]

$args2 = @('patch', $target, "--release-version=$release", "--track=$env:YONDER_OPT_TRACK")
if ($env:YONDER_OPT_OBFUSCATE -eq 'true') {
  $symbols = "symbols\$version\$target-patch-$(Get-Date -Format 'yyyyMMdd-HHmmss')"
  $args2 += '--obfuscate', "--split-debug-info=$symbols"
}
if ($env:YONDER_OPT_ALLOW_ASSET_DIFFS -eq 'true') { $args2 += '--allow-asset-diffs' }
if ($env:YONDER_OPT_ALLOW_NATIVE_DIFFS -eq 'true') { $args2 += '--allow-native-diffs' }
# Flutter skips the Dart compile when its cache says it's up to date; patches build fresh.
Remove-Item -Recurse -Force .dart_tool\flutter_build -ErrorAction SilentlyContinue

Write-Host "Shorebird patch for $target release $release, to $env:YONDER_OPT_TRACK"
& shorebird @args2
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
if ($env:YONDER_OPT_TRACK -eq 'staging') {
  Write-Host "`nOn staging: nobody gets it yet. Try it on a machine with $release`:"
  Write-Host "  shorebird preview --release-version=$release --track=staging"
  Write-Host 'Then move it to stable: shorebird patches set-track --release-version=<release> --patch-number=<n> --track=stable'
}
