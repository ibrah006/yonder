$long = (Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\FileSystem' -ErrorAction SilentlyContinue).LongPathsEnabled
if ($long -ne 1) { Missing 'long paths are off' }
$policy = Get-ExecutionPolicy -Scope LocalMachine
if ($policy -in 'Restricted', 'AllSigned', 'Undefined') { Missing "PowerShell's policy ($policy) stops local scripts" }
$excluded = @((Get-MpPreference -ErrorAction SilentlyContinue).ExclusionPath)
$workspaces = Join-Path $env:ProgramData 'Yonder\agent\workspaces'
if ($excluded -notcontains $workspaces) { Missing "Defender scans Yonder's project copies (builds are slower)" }
Found 'long paths, local scripts, Defender exclusions'
