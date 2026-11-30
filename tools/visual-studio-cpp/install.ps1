$components = @(
  '--add Microsoft.VisualStudio.Workload.VCTools',
  '--add Microsoft.VisualStudio.Component.VC.Tools.x86.x64',
  '--add Microsoft.VisualStudio.Component.VC.CMake.Project',
  '--add Microsoft.VisualStudio.Component.Windows11SDK.22621',
  '--includeRecommended', '--quiet', '--norestart', '--locale en-US'
) -join ' '
Step 'installing Build Tools 2022 with Desktop development with C++ (several GB)'
# Chocolatey passes the components through; winget's override would replace its own flags.
Ensure-Chocolatey
& choco install visualstudio2022buildtools -y --no-progress --package-parameters $components
if ($LASTEXITCODE -ne 0 -and $LASTEXITCODE -ne 3010) { Fail "installing the Build Tools failed (choco exit $LASTEXITCODE)" }
$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
$vs = & $vswhere -products * -latest -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
if (-not $vs) { Fail 'the Build Tools installed without the C++ compiler; add "Desktop development with C++" in Visual Studio Installer' }
Step "installed at $vs"
