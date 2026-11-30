$cargo = Join-Path $HOME '.cargo\bin\cargo.exe'
if (Test-Path $cargo) { Found (& $cargo --version) }
Missing "Rust isn't installed for $env:USERNAME"
