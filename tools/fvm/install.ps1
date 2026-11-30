if (-not (Shared fvm)) { Install-Package 'fvm' $null 'fvm' }
if (-not (Has fvm)) { Fail "fvm didn't install (output above)" }
# fvm links each project's .fvm\flutter_sdk to its cache; without Developer Mode only
# administrators may make links.
Set-Reg 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\AppModelUnlock' 'AllowDevelopmentWithoutDevLicense' 1
Step "fvm $(& fvm --version), Developer Mode on"
