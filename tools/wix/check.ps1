# Run through dotnet (signed), not the tool's own wix.exe launcher, which some
# antivirus tools block as an unsigned program.
$dll = Get-ChildItem (Join-Path $HOME '.dotnet\tools\.store\wix') -Recurse -Filter wix.dll -ErrorAction SilentlyContinue | Select-Object -First 1
if (-not $dll) { Missing "WiX isn't installed for $env:USERNAME" }
Found "WiX $(& (Join-Path $env:ProgramFiles 'dotnet\dotnet.exe') $dll.FullName --version)"
