if (-not (Shared git)) {
  Install-Package 'Git' 'Git.Git' 'git' @('--params', '/NoShellIntegration')
}
if (-not (Has git)) { Fail "Git didn't install (output above)" }
# Flutter, pub and CMake paths often pass Windows' old 260-character limit.
& git config --system core.longpaths true
Step "$(& git --version), long paths on"
