if ($env:YONDER_OPT_COMMAND -eq 'script') { & composer test } else { & php vendor\bin\phpunit }
exit $LASTEXITCODE
