$jdk = Get-ChildItem (Join-Path $env:ProgramFiles 'Eclipse Adoptium') -Directory -Filter "jdk-$env:YONDER_OPT_JAVA*" | Select-Object -First 1
$env:JAVA_HOME = $jdk.FullName
$goals = @("$env:YONDER_OPT_GOALS" -split "`n" | ForEach-Object { $_.Trim() } | Where-Object { $_ })
$args2 = @('--batch-mode', '--no-transfer-progress') + $goals
if ($env:YONDER_OPT_SKIP_TESTS -eq 'true') { $args2 += '-DskipTests' }
$mvn = if (Test-Path .\mvnw.cmd) { '.\mvnw.cmd' } else { 'mvn' }
& $mvn @args2
exit $LASTEXITCODE
