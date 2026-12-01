$out = Join-Path (Get-Location) 'terraform-plan.txt'
Push-Location $env:YONDER_OPT_DIR
& terraform init -input=false -no-color; if ($LASTEXITCODE) { Pop-Location; exit $LASTEXITCODE }
& terraform validate -no-color; if ($LASTEXITCODE) { Pop-Location; exit $LASTEXITCODE }
$args2 = @('plan', '-input=false', '-no-color', '-out=tfplan')
if ($env:YONDER_OPT_VAR_FILE) { $args2 += "-var-file=$env:YONDER_OPT_VAR_FILE" }
& terraform @args2; $code = $LASTEXITCODE
if (-not $code) { & terraform show -no-color tfplan | Set-Content -Path $out -Encoding UTF8 }
Pop-Location
exit $code
