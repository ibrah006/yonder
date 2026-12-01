Refresh-Path
if (Has terraform) { Found ((& terraform version 2>&1) | Select-Object -First 1) }
Missing 'Terraform is not installed'
