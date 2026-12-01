New-Item -ItemType Directory -Force lighthouse | Out-Null
$chrome = @("$env:ProgramFiles\Google\Chrome\Application\chrome.exe", "${env:ProgramFiles(x86)}\Google\Chrome\Application\chrome.exe") | Where-Object { Test-Path $_ } | Select-Object -First 1
$env:CHROME_PATH = $chrome
$args2 = @('--yes', 'lighthouse', $env:YONDER_OPT_URL, '--output=html', '--output=json', '--output-path=lighthouse/report', '--chrome-flags=--headless=new', '--quiet')
if ($env:YONDER_OPT_DEVICE -eq 'desktop') { $args2 += '--preset=desktop' }
& npx @args2
if ($LASTEXITCODE) { exit $LASTEXITCODE }
$r = Get-Content lighthouse\report.report.json -Raw | ConvertFrom-Json
foreach ($c in $r.categories.PSObject.Properties) { Write-Host ("{0,-16} {1}" -f $c.Value.title, [int]($c.Value.score * 100)) }
if ($env:YONDER_OPT_MIN_SCORE -and [int]($r.categories.performance.score * 100) -lt [int]$env:YONDER_OPT_MIN_SCORE) {
  Write-Host "X performance is below $env:YONDER_OPT_MIN_SCORE"; exit 1
}
