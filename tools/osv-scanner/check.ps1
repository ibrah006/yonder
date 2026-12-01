Refresh-Path
if (Has osv-scanner) { Found ((& osv-scanner --version 2>&1) | Select-Object -First 1) }
Missing 'OSV-Scanner is not installed'
