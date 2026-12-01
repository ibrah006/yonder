# Packages the build into dist\<version>\: a zip, an Inno Setup installer or an MSIX.
$ErrorActionPreference = 'Continue'
function Fail([string]$m) { Write-Host "X $m" -ForegroundColor Red; exit 1 }

$name = $env:YONDER_APP_NAME
$version = $env:YONDER_APP_VERSION
$dist = "dist\$version"
# Only this build's packages: earlier ones in the copy would come back too.
Remove-Item -Recurse -Force $dist -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $dist | Out-Null
$distFull = (Resolve-Path $dist).Path

if ($env:YONDER_OPT_TARGET -in 'apk', 'appbundle') {
  $from = if ($env:YONDER_OPT_TARGET -eq 'apk') { 'build\app\outputs\flutter-apk\*.apk' } else { 'build\app\outputs\bundle\*\*.aab' }
  Get-ChildItem $from | Copy-Item -Destination $dist
} elseif ($env:YONDER_OPT_TARGET -eq 'web') {
  Compress-Archive -Path build\web\* -DestinationPath "$dist\$name-$version-web.zip" -Force
} else {
  $release = 'build\windows\x64\runner\Release'
  if (-not (Test-Path $release)) { Fail "the build left nothing in $release" }
  switch ($env:YONDER_OPT_PACKAGE) {
    'inno' {
      $iss = $env:YONDER_OPT_INNO_SCRIPT
      if (-not $iss) {
        $iss = Get-ChildItem windows -Recurse -Filter *.iss -ErrorAction SilentlyContinue | Select-Object -First 1 | ForEach-Object { $_.FullName }
      }
      if (-not $iss -or -not (Test-Path -LiteralPath $iss)) { Fail 'no Inno Setup script (.iss) under windows/' }
      $iscc = Join-Path ${env:ProgramFiles(x86)} 'Inno Setup 6\ISCC.exe'
      & $iscc /Q "/DAppVersion=$env:YONDER_APP_FULL_VERSION" "/DVersionName=$version" "/DSourceDir=$((Resolve-Path $release).Path)" "/DOutputDir=$distFull" $iss
      if ($LASTEXITCODE -ne 0) { Fail "Inno Setup failed (exit $LASTEXITCODE)" }
    }
    'msix' {
      if (-not (Select-String -Path pubspec.yaml -Pattern '^\s+msix:' -Quiet)) {
        Fail 'MSIX packaging needs the msix package: dart pub add --dev msix, with msix_config in pubspec'
      }
      & $env:YONDER_FLUTTER pub run msix:create --build-windows false --output-path $distFull --output-name "$name-$version"
      if ($LASTEXITCODE -ne 0) { Fail "msix:create failed (exit $LASTEXITCODE)" }
    }
    default {
      Compress-Archive -Path "$release\*" -DestinationPath "$dist\$name-$version-windows.zip" -Force
    }
  }
}
Write-Host "`nIn ${dist}:"
Get-ChildItem $dist | ForEach-Object { Write-Host ("  {0} ({1:N1} MB)" -f $_.Name, ($_.Length / 1MB)) }
