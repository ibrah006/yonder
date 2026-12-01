if (Has goreleaser) { Found ((& goreleaser --version) | Select-String 'GitVersion' | Select-Object -First 1) }
Missing 'GoReleaser is not installed'
