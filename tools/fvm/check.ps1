if (-not (Has fvm)) { Missing 'fvm is not installed' }
# fvm links each project's .fvm\flutter_sdk; without Developer Mode it can't.
$dev = (Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\AppModelUnlock' -ErrorAction SilentlyContinue).AllowDevelopmentWithoutDevLicense
if ($dev -ne 1) { Missing "fvm $(& fvm --version) is installed, but Developer Mode is off" }
Found "fvm $(& fvm --version)"
