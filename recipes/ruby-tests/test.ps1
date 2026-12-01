switch ($env:YONDER_OPT_COMMAND) {
  'bundle exec rspec' { & bundle exec rspec }
  'bundle exec rails test' { & bundle exec rails test }
  default { & bundle exec rake }
}
exit $LASTEXITCODE
