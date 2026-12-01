$docker = Join-Path $env:ProgramFiles 'Docker\Docker\resources\bin\docker.exe'
if (-not (Test-Path $docker)) { Missing 'Docker Desktop is not installed' }
$v = & $docker version --format '{{.Server.Version}}' 2>$null
if ($LASTEXITCODE -eq 0 -and $v) { Found "Docker engine $v" }
Missing "Docker Desktop is installed but its engine isn't running for $env:USERNAME (start Docker Desktop; add the account to docker-users)"
