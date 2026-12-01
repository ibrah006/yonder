$major = "$env:YONDER_TOOL_VERSION".Trim()
if (-not $major) { $major = '21' }
Install-Package "Temurin JDK $major" "EclipseAdoptium.Temurin.$major.JDK" "temurin$major"
