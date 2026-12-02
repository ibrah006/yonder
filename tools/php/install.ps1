Install-Package 'PHP' $null 'php'
# Chocolatey's PHP leaves the extensions Composer and most projects need switched off.
# Ask PHP itself (Chocolatey's php.exe is a launcher in another folder).
$ini = "$(& php -r 'echo php_ini_loaded_file();')".Trim()
if (-not $ini) {
  $dir = "$(& php -r 'echo dirname(PHP_BINARY);')".Trim()
  $ini = Join-Path $dir 'php.ini'
  Copy-Item (Join-Path $dir 'php.ini-production') $ini
}
$text = [IO.File]::ReadAllText($ini)
foreach ($ext in 'zip', 'openssl', 'mbstring', 'curl', 'fileinfo', 'intl', 'pdo_sqlite', 'sqlite3') {
  $text = $text -replace "(?m)^;extension=$ext\s*$", "extension=$ext"
}
$text = $text -replace '(?m)^;\s*extension_dir = "ext"', 'extension_dir = "ext"'
[IO.File]::WriteAllText($ini, $text)
Step "PHP extensions on in $ini"
