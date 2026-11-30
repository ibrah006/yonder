$long = (Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\FileSystem' -ErrorAction SilentlyContinue).LongPathsEnabled
if ($long -ne 1) { Missing 'long paths are off' }
$policy = Get-ExecutionPolicy -Scope LocalMachine
if ($policy -in 'Restricted', 'AllSigned', 'Undefined') { Missing "PowerShell's policy ($policy) stops local scripts" }
# Only administrators can read Defender's exclusions; others can't tell, so it's not
# counted as missing then.
$defender = 'Defender exclusions'
try {
  $excluded = @((Get-MpPreference -ErrorAction Stop).ExclusionPath)
  $workspaces = Join-Path $env:ProgramData 'Yonder\agent\workspaces'
  if ($excluded -notcontains $workspaces) { Missing "Defender scans Yonder's project copies (builds are slower)" }
} catch {
  $defender = 'Defender not checked (needs administrator)'
}
Found "long paths, local scripts, $defender"
