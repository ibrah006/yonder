$sdk = Join-Path $env:LOCALAPPDATA 'Android\Sdk'
$tools = Join-Path $sdk 'cmdline-tools\latest'
if (-not (Test-Path (Join-Path $tools 'bin\sdkmanager.bat'))) {
  Step 'downloading the Android command-line tools'
  $zip = Join-Path $env:TEMP 'android-cmdline-tools.zip'
  Invoke-WebRequest -UseBasicParsing 'https://dl.google.com/android/repository/commandlinetools-win-13114758_latest.zip' -OutFile $zip
  $tmp = Join-Path $env:TEMP 'android-cmdline-tools'
  Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
  Expand-Archive -LiteralPath $zip -DestinationPath $tmp -Force
  New-Item -ItemType Directory -Force (Split-Path $tools) | Out-Null
  Remove-Item -Recurse -Force $tools -ErrorAction SilentlyContinue
  Move-Item (Join-Path $tmp 'cmdline-tools') $tools
  Remove-Item -LiteralPath $zip -ErrorAction SilentlyContinue
}
$jdk = Get-ChildItem (Join-Path $env:ProgramFiles 'Eclipse Adoptium') -Directory -Filter 'jdk-*' -ErrorAction SilentlyContinue | Sort-Object Name -Descending | Select-Object -First 1
if ($jdk) { $env:JAVA_HOME = $jdk.FullName; $env:Path = "$($jdk.FullName)\bin;$env:Path" }
$sdkmanager = Join-Path $tools 'bin\sdkmanager.bat'
Step 'accepting the SDK licenses'
('y`n' * 20) -split '`n' | & $sdkmanager --sdk_root=$sdk --licenses | Out-Null
Step 'installing platform-tools, platforms;android-35 and build-tools;35.0.0'
& $sdkmanager --sdk_root=$sdk 'platform-tools' 'platforms;android-35' 'build-tools;35.0.0'
if ($LASTEXITCODE -ne 0) { Fail "sdkmanager failed (exit $LASTEXITCODE)" }
[Environment]::SetEnvironmentVariable('ANDROID_HOME', $sdk, 'User')
