Install-Package 'PHP' $null 'php'
# Chocolatey's PHP leaves the extensions Composer and most projects need switched off.
$ini = ((& php --ini) | Select-String 'Loaded Configuration File:\s*(.+)$').Matches[0].Groups[1].Value.Trim()
if (-not $ini -or $ini -eq '(none)') {
  $dir = Split-Path (Get-Command php).Source
  $ini = Join-Path $dir 'php.ini'
  Copy-Item (Join-Path $dir 'php.ini-production') $ini
}
$text = Get-Content $ini -Raw
foreach ($ext in 'zip', 'openssl', 'mbstring', 'curl', 'fileinfo', 'intl', 'pdo_sqlite', 'sqlite3') {
  $text = $text -replace "(?m)^;extension=$ext\s*$", "extension=$ext"
}
$text = $text -replace '(?m)^;\s*extension_dir = "ext"', 'extension_dir = "ext"'
Set-Content -Path $ini -Value $text -Encoding ASCII
Step "PHP extensions on in $ini"
