Step "installing rustup and stable Rust for $env:USERNAME"
$init = Join-Path $env:TEMP 'rustup-init.exe'
Invoke-WebRequest -UseBasicParsing 'https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-msvc/rustup-init.exe' -OutFile $init
& $init -y --default-toolchain stable --profile minimal --no-modify-path
$code = $LASTEXITCODE
Remove-Item -LiteralPath $init -ErrorAction SilentlyContinue
if ($code -ne 0) { Fail "rustup-init failed (exit $code)" }
