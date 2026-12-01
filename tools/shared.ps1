# Helpers every tool script on Windows starts with (Yonder puts this file first).
# Checks: Found "<what>" (exit 0) or Missing "<why>" (exit 1).
# Installs: Install-Package installs for every account, through winget when it works
# here and Chocolatey otherwise.
$ErrorActionPreference = 'Continue'
$ProgressPreference = 'SilentlyContinue'
$env:CI = 'true'

function Found([string]$what) { Write-Host $what; exit 0 }
function Missing([string]$why) { Write-Host $why; exit 1 }
function Step([string]$m) { Write-Host "  - $m" }
function Fail([string]$m) { Write-Host "  X $m" -ForegroundColor Red; exit 1 }
function Has([string]$command) { [bool](Get-Command $command -ErrorAction SilentlyContinue) }
function Is-Admin {
  $p = New-Object Security.Principal.WindowsPrincipal([Security.Principal.WindowsIdentity]::GetCurrent())
  $p.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
}

# Tools installed in this run, visible without a new window.
function Refresh-Path {
  $machine = [Environment]::GetEnvironmentVariable('Path', 'Machine')
  $user = [Environment]::GetEnvironmentVariable('Path', 'User')
  $env:Path = "$machine;$user"
}

# A command installed for every account, not only in someone's own folder (the build
# account can't see tools installed only for you).
function Shared([string]$command) {
  $found = Get-Command $command -ErrorAction SilentlyContinue | Select-Object -First 1
  $users = Join-Path $env:SystemDrive 'Users'
  [bool]($found -and $found.Source -and -not $found.Source.StartsWith($users, [StringComparison]::OrdinalIgnoreCase))
}

function Set-Reg($path, $name, $value) {
  if (-not (Test-Path $path)) { New-Item -Path $path -Force | Out-Null }
  New-ItemProperty -Path $path -Name $name -Value $value -PropertyType DWord -Force | Out-Null
}

# winget, when it's on this machine and usable from this account (it often isn't for
# SYSTEM, which runs administrator jobs).
function Winget-Path {
  $cmd = Get-Command winget -ErrorAction SilentlyContinue
  if ($cmd) { return $cmd.Source }
  $found = Get-ChildItem (Join-Path $env:ProgramFiles 'WindowsApps') -Filter 'Microsoft.DesktopAppInstaller_*_x64__8wekyb3d8bbwe' -Directory -ErrorAction SilentlyContinue |
    Sort-Object Name -Descending | Select-Object -First 1
  if ($found -and (Test-Path (Join-Path $found.FullName 'winget.exe'))) { return (Join-Path $found.FullName 'winget.exe') }
  $null
}

function Ensure-Chocolatey {
  if (Has choco) { return }
  Step 'installing Chocolatey'
  [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor 3072
  Invoke-Expression ((New-Object Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1'))
  Refresh-Path
  if (-not (Has choco)) { Fail "Chocolatey didn't install (output above)" }
}

# Installs a package for every account: winget id first, Chocolatey package otherwise.
function Install-Package([string]$label, [string]$wingetId, [string]$chocoId, [string[]]$chocoArgs = @()) {
  if (-not (Is-Admin)) { Fail "installing $label needs administrator rights" }
  $winget = if ($wingetId) { Winget-Path } else { $null }
  if ($winget) {
    Step "installing $label (winget)"
    & $winget install --id $wingetId --exact --scope machine --silent --accept-package-agreements --accept-source-agreements --disable-interactivity
    # 0: installed; -1978335189: already installed and up to date.
    if ($LASTEXITCODE -eq 0 -or $LASTEXITCODE -eq -1978335189) { Refresh-Path; $global:LASTEXITCODE = 0; return }
    Step "winget couldn't (exit $LASTEXITCODE); trying Chocolatey"
  }
  if (-not $chocoId) { Fail "couldn't install $label" }
  Ensure-Chocolatey
  Step "installing $label (Chocolatey)"
  & choco install $chocoId -y --no-progress @chocoArgs
  # 3010: installed; a restart finishes it.
  if ($LASTEXITCODE -ne 0 -and $LASTEXITCODE -ne 3010) { Fail "installing $label failed (choco exit $LASTEXITCODE)" }
  Refresh-Path
  $global:LASTEXITCODE = 0
}

# Runs a tool to see that it starts; an antivirus that blocks unsigned programs makes
# Windows say "Access is denied", which gets its own message.
function Starts([string]$command, [string[]]$arguments = @()) {
  try {
    $out = & $command @arguments 2>&1 | Select-Object -First 1
    return "$out"
  } catch {
    if ("$($_.Exception.Message)" -match 'Access is denied') {
      $av = (Get-CimInstance -Namespace root/SecurityCenter2 -ClassName AntiVirusProduct -ErrorAction SilentlyContinue |
        Where-Object displayName -ne 'Windows Defender' | Select-Object -First 1).displayName
      $who = if ($av) { $av } else { 'an antivirus or app control policy' }
      Missing "$command is installed, but $who blocks it from starting (Access is denied): allow it there"
    }
    Missing "$command is installed, but doesn't start: $($_.Exception.Message)"
  }
}
