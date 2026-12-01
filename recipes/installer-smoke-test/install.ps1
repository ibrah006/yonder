$installer = (Resolve-Path -LiteralPath $env:YONDER_OPT_INSTALLER -ErrorAction SilentlyContinue).Path
if (-not $installer) { Write-Host "X there's no $env:YONDER_OPT_INSTALLER in the project"; exit 1 }
$p = switch ($env:YONDER_OPT_KIND) {
  'nsis' { Start-Process $installer -ArgumentList '/S' -PassThru }
  'msi' { Start-Process msiexec.exe -ArgumentList '/i', "`"$installer`"", '/qn', '/norestart' -PassThru }
  default { Start-Process $installer -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/SP-' -PassThru }
}
# The installer process, not the app it may start: [Diagnostics.Process] waits only for it.
$p.WaitForExit()
Write-Host "installer exited with $($p.ExitCode)"
if ($p.ExitCode -ne 0 -and $p.ExitCode -ne 3010) { exit $p.ExitCode }
$exe = [Environment]::ExpandEnvironmentVariables($env:YONDER_OPT_EXE)
if (-not (Test-Path -LiteralPath $exe)) { Write-Host "X $exe isn't there after installing"; exit 1 }
Write-Host "OK $exe, version $((Get-Item $exe).VersionInfo.ProductVersion)"
