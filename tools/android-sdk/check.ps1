$sdk = Join-Path $env:LOCALAPPDATA 'Android\Sdk'
if ((Test-Path (Join-Path $sdk 'cmdline-tools\latest\bin\sdkmanager.bat')) -and (Test-Path (Join-Path $sdk 'platform-tools\adb.exe')) -and (Test-Path (Join-Path $sdk 'licenses'))) {
  Found "Android SDK at $sdk"
}
Missing "no Android SDK for $env:USERNAME"
