if (-not (Shared nuget)) { Install-Package 'NuGet' 'Microsoft.NuGet' 'nuget.commandline' }
if (-not (Has nuget)) { Fail "NuGet didn't install (output above)" }
