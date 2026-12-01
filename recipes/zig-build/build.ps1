$args2 = @("-Doptimize=$env:YONDER_OPT_OPTIMIZE")
if ($env:YONDER_OPT_TARGET) { $args2 += "-Dtarget=$env:YONDER_OPT_TARGET" }
& zig build @args2; if ($LASTEXITCODE) { exit $LASTEXITCODE }
if ($env:YONDER_OPT_TEST -eq 'true') { & zig build test @args2; exit $LASTEXITCODE }
