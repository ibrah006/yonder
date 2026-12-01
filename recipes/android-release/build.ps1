$jdk = Get-ChildItem (Join-Path $env:ProgramFiles 'Eclipse Adoptium') -Directory -Filter "jdk-$env:YONDER_OPT_JAVA*" | Select-Object -First 1
$env:JAVA_HOME = $jdk.FullName
$env:ANDROID_HOME = Join-Path $env:LOCALAPPDATA 'Android\Sdk'
$task = ":$($env:YONDER_OPT_MODULE):$($env:YONDER_OPT_KIND)$($env:YONDER_OPT_VARIANT)"
$args2 = @($task, '--no-daemon', '--stacktrace')
if ($env:YONDER_OPT_SIGN -eq 'true') {
  $args2 += "-Pandroid.injected.signing.store.file=$((Resolve-Path .yonder-release.keystore).Path)",
    "-Pandroid.injected.signing.store.password=$env:ANDROID_KEYSTORE_PASSWORD",
    "-Pandroid.injected.signing.key.alias=$env:ANDROID_KEY_ALIAS",
    "-Pandroid.injected.signing.key.password=$env:ANDROID_KEY_PASSWORD"
}
& .\gradlew.bat @args2
exit $LASTEXITCODE
