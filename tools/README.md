# Tools

The tools recipes can ask a machine for: one folder each, with a `tool.toml` and its
check and install scripts. Setup runs a tool's install only when its check says it's
missing. See `recipes/README.md` for how recipes use them.

```toml
id = "shorebird"
name = "Shorebird"
about = "Code push for Flutter apps"
scope = "user"            # user: the build account, no admin; machine: needs Admin
versions = false          # true: recipes can ask for a version (YONDER_TOOL_VERSION)
needs = ["git"]           # tools to install first
check = { windows = "check.ps1", unix = "check.sh" }
install = { windows = "install.ps1", unix = "install.sh" }
```

A check prints what it found and exits 0 when the tool is there (at
`YONDER_TOOL_VERSION`, when given), 1 when it isn't. An install must be safe to run
again.
