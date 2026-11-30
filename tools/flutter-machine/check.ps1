$cmd = Get-Command flutter -ErrorAction SilentlyContinue | Select-Object -First 1
if ($cmd) { Found "Flutter on PATH ($($cmd.Source))" }
$default = Join-Path $HOME 'fvm\default\bin\flutter.bat'
if (Test-Path $default) { Found "Flutter (fvm default) at $default" }
Missing "no Flutter for $env:USERNAME (none on PATH, no fvm default)"
