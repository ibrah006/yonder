$jdk = Get-ChildItem (Join-Path $env:ProgramFiles 'Eclipse Adoptium') -Directory -Filter "jdk-$env:YONDER_OPT_JAVA*" | Select-Object -First 1
$env:JAVA_HOME = $jdk.FullName
$tasks = @("$env:YONDER_OPT_TASKS" -split "`n" | ForEach-Object { $_.Trim() } | Where-Object { $_ })
& .\gradlew.bat @tasks --no-daemon
exit $LASTEXITCODE
