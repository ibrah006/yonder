# Visual Studio's developer environment (cl, CMake, Ninja), then configure, build, test.
$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
$vs = & $vswhere -products * -latest -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
Import-Module (Join-Path $vs 'Common7\Tools\Microsoft.VisualStudio.DevShell.dll')
Enter-VsDevShell -VsInstallPath $vs -SkipAutomaticLocation -DevCmdArguments '-arch=x64' | Out-Null
$configure = @('-S', '.', '-B', 'build', '-G', 'Ninja', "-DCMAKE_BUILD_TYPE=$env:YONDER_OPT_CONFIG")
if ($env:YONDER_OPT_VCPKG -eq 'true') {
  $root = Join-Path $env:LOCALAPPDATA 'vcpkg'
  $configure += "-DCMAKE_TOOLCHAIN_FILE=$root\scripts\buildsystems\vcpkg.cmake"
}
foreach ($d in ("$env:YONDER_OPT_DEFINES" -split "`n")) { if ($d.Trim()) { $configure += "-D$($d.Trim())" } }
& cmake @configure; if ($LASTEXITCODE) { exit $LASTEXITCODE }
& cmake --build build --config $env:YONDER_OPT_CONFIG; if ($LASTEXITCODE) { exit $LASTEXITCODE }
if ($env:YONDER_OPT_TEST -eq 'true') { & ctest --test-dir build -C $env:YONDER_OPT_CONFIG --output-on-failure; exit $LASTEXITCODE }
