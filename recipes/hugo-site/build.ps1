$args2 = @('--gc')
if ($env:YONDER_OPT_MINIFY -eq 'true') { $args2 += '--minify' }
if ($env:YONDER_OPT_DRAFTS -eq 'true') { $args2 += '--buildDrafts' }
if ($env:YONDER_OPT_BASE_URL) { $args2 += '--baseURL', $env:YONDER_OPT_BASE_URL }
Remove-Item -Recurse -Force public -ErrorAction SilentlyContinue
& hugo @args2
exit $LASTEXITCODE
