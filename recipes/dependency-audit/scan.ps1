& osv-scanner scan source --recursive --format json --output osv-report.json .
$code = $LASTEXITCODE
& osv-scanner scan source --recursive --format table . | Tee-Object -FilePath osv-report.txt
# 1: vulnerabilities found; 128: no lock files.
if ($code -eq 128) { Write-Host 'no lock files to scan'; exit 0 }
if ($code -eq 1 -and $env:YONDER_OPT_FAIL -ne 'true') { exit 0 }
exit $code
