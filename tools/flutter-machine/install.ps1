Step 'installing Flutter stable with fvm and making it the default'
& fvm install stable --setup
if ($LASTEXITCODE -ne 0) { Fail "fvm couldn't install Flutter stable (output above)" }
& fvm global stable --force
if ($LASTEXITCODE -ne 0) { Fail "fvm couldn't make stable the default" }
