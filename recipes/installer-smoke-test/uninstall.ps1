$exe = [Environment]::ExpandEnvironmentVariables($env:YONDER_OPT_EXE)
$dir = Split-Path $exe
$uninstaller = Get-ChildItem $dir -Filter 'unins*.exe' -ErrorAction SilentlyContinue | Select-Object -First 1
if (-not $uninstaller) { $uninstaller = Get-ChildItem $dir -Filter 'Uninstall*.exe' -ErrorAction SilentlyContinue | Select-Object -First 1 }
if ($env:YONDER_OPT_KIND -eq 'msi') {
  $installer = (Resolve-Path -LiteralPath $env:YONDER_OPT_INSTALLER).Path
  $p = Start-Process msiexec.exe -ArgumentList '/x', "`"$installer`"", '/qn' -PassThru
} elseif ($uninstaller) {
  $args2 = if ($env:YONDER_OPT_KIND -eq 'nsis') { '/S' } else { '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART' }
  $p = Start-Process $uninstaller.FullName -ArgumentList $args2 -PassThru
} else { Write-Host "X no uninstaller in $dir"; exit 1 }
$p.WaitForExit()
Start-Sleep -Seconds 2
if (Test-Path -LiteralPath $exe) { Write-Host "X $exe is still there after uninstalling"; exit 1 }
Write-Host 'OK uninstalled cleanly'
