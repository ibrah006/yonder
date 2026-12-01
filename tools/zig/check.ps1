Refresh-Path
if (Has zig) { Found ((& zig version 2>&1) | Select-Object -First 1) }
Missing 'Zig is not installed'
