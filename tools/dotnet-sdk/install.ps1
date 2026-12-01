$channel = "$env:YONDER_TOOL_VERSION".Trim()
if (-not $channel) { $channel = '8.0' }
$major = $channel.Split('.')[0]
Install-Package ".NET SDK $channel" "Microsoft.DotNet.SDK.$major" "dotnet-$channel-sdk"
