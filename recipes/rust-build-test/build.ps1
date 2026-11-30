$env:CI = 'true'
$common = @('--workspace')
if ($env:YONDER_OPT_PROFILE -eq 'release') { $common += '--release' }
if ($env:YONDER_OPT_ALL_FEATURES -eq 'true') { $common += '--all-features' }
elseif ($env:YONDER_OPT_FEATURES) { $common += '--features', $env:YONDER_OPT_FEATURES }
& cargo --version
if ($env:YONDER_OPT_CLIPPY -eq 'true') {
  & rustup component add clippy
  & cargo clippy @common --all-targets -- -D warnings; if ($LASTEXITCODE) { exit $LASTEXITCODE }
}
& cargo build @common; if ($LASTEXITCODE) { exit $LASTEXITCODE }
if ($env:YONDER_OPT_TEST -eq 'true') { & cargo test @common; if ($LASTEXITCODE) { exit $LASTEXITCODE } }
