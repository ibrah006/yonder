& docker build -t $env:YONDER_OPT_TAG .; if ($LASTEXITCODE) { exit $LASTEXITCODE }
if ($env:YONDER_OPT_PUSH -eq 'true') {
  $registry = if ($env:YONDER_OPT_TAG -match '^([^/]+\.[^/]+)/') { $Matches[1] } else { '' }
  $env:DOCKER_PASSWORD | & docker login $registry --username $env:DOCKER_USERNAME --password-stdin; if ($LASTEXITCODE) { exit $LASTEXITCODE }
  & docker push $env:YONDER_OPT_TAG; if ($LASTEXITCODE) { exit $LASTEXITCODE }
}
if ($env:YONDER_OPT_SAVE -eq 'true') { & docker save -o image.tar $env:YONDER_OPT_TAG; exit $LASTEXITCODE }
