$exe = @("$env:ProgramFiles\Google\Chrome\Application\chrome.exe", "${env:ProgramFiles(x86)}\Google\Chrome\Application\chrome.exe") | Where-Object { Test-Path $_ } | Select-Object -First 1
if ($exe) { Found "Chrome $((Get-Item $exe).VersionInfo.ProductVersion)" }
Missing 'Google Chrome is not installed'
