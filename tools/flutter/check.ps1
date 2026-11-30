$version = $env:YONDER_TOOL_VERSION
if (-not $version) { Missing 'no Flutter version was asked for' }
# Where fvm keeps SDKs: it says (fvm 3 and 4 differ), else the usual places.
$roots = @()
try { $roots += ((& fvm api context 2>$null | Out-String) | ConvertFrom-Json).context.versionsCachePath } catch { }
$roots += (Join-Path $HOME 'fvm\versions'), (Join-Path $env:LOCALAPPDATA 'fvm\versions')
foreach ($root in $roots | Where-Object { $_ }) {
  if (Test-Path (Join-Path $root "$version\bin\flutter.bat")) { Found "Flutter $version (fvm, $root)" }
}
Missing "Flutter $version isn't installed for $env:USERNAME"
