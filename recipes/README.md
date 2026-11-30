# Recipes

A recipe is a reusable job with its setup: "build a Flutter release", "run the Flutter
tests", "send a Shorebird patch". You choose a few options, Yonder checks the machine
has the tools the recipe needs (and installs what's missing when you ask), sends your
project, runs the steps, and brings the results back.

```sh
cd my-flutter-app
yonder recipe list                       # ★ marks the ones that fit this project
yonder recipe show flutter-release       # options, with this project's defaults
yonder recipe check win flutter-release  # what the machine has (installs nothing)
yonder run win --recipe flutter-release --setup --opt package=inno --save
yonder run win --recipe                  # next time: the saved recipe and choices
```

- **Options** default from your project: Shorebird is on when `shorebird.yaml` exists,
  the Flutter version comes from `.fvmrc`, the installer from a `.iss` file. Change one
  with `--opt name=value`; `--save` keeps your choices in `.yonder/use.toml` (commit it
  and your team gets the same one-command release).
- **Setup** installs only what's missing: tools for the build account straight away,
  machine-wide ones (Git, Visual Studio's C++ tools…) as an administrator job, which
  needs the Admin permission on the machine (`yonder-agent allow <device> admin`).
- **Secrets** a recipe uses (like `SHOREBIRD_TOKEN`) come from the ones you saved on the
  machine (`yonder secret set win SHOREBIRD_TOKEN`).

## Built-in recipes

All run on Windows machines today; macOS and Linux arrive with those agents.

| Category | Recipe | What it does |
|---|---|---|
| Flutter & Dart | `flutter-release` | Windows app or web; the project's Flutter (fvm), an exact one or the machine's; Shorebird; obfuscation with symbols; zip, Inno Setup or MSIX; dart-defines, flavor, version override |
| | `shorebird-patch` | A Dart-only fix for a release, to staging or stable |
| | `flutter-tests` | Unit/widget tests (coverage, goldens) or integration tests on the desktop |
| Web & JavaScript | `node-build-test` | npm/pnpm/yarn/bun install and scripts, with the project's Node |
| | `playwright-tests` | End-to-end tests in Windows browsers; the HTML report comes back |
| Desktop apps | `electron-app` | electron-builder: NSIS, MSI, portable or zip; optional signing |
| | `tauri-app` | NSIS and MSI bundles |
| | `dotnet-publish` | Self-contained, single-file, trimmed or ready-to-run .NET apps |
| Windows packaging | `sign-windows-files` | Authenticode signing with your .pfx (a saved secret), timestamped |
| Python & data | `python-tests` | pytest with uv, Poetry or requirements.txt |
| | `pyinstaller-exe` | A Python app as a Windows .exe |
| | `pytorch-train` | Training on the NVIDIA GPU; checkpoints come back |
| Systems languages | `rust-build-test` | cargo build/test/clippy (MSVC) |
| | `go-build-test` | Tests and cross-compiled binaries |
| Games & 3D | `unity-build` | The project's Editor version; Windows player or your build method |
| | `blender-render` | A frame or an animation on the GPU |
| AI | `ollama-server` | Open models served on the machine; `yonder forward` to use them |
| Machine | `windows-dev-machine` | Build settings plus the toolchains you pick |

The tools they set up (`tools/`): git, fvm, Flutter, the machine's Flutter, Shorebird,
Visual Studio C++ tools, NuGet, Inno Setup, Windows build settings, Node.js, Bun, uv,
Rust, Go, .NET SDK, SignTool, Blender, Ollama, NVIDIA GPU (check only), Unity Editor.

## Writing a recipe

A recipe is a folder with a `recipe.toml` and the scripts it names. Put your own in
`~/.yonder/recipes/<name>/`, or a project's in `<project>/.yonder/recipes/<name>/` (it
travels with the project). The same id in several places: the project's wins, then
yours, then the built-in one.

```toml
id = "me/my-release"              # publisher/name
name = "My release"
version = "1.0.0"
summary = "One line about what it does."
category = "Flutter & Dart"

[platforms]                       # machine OS → named lists options can use
windows = { targets = ["windows", "web"] }

[fits]                            # suggest it for projects that have these
files = ["pubspec.yaml"]

[[options]]
id = "target"                     # scripts see YONDER_OPT_TARGET
label = "What to build"
type = "choice"                   # bool, choice, text, number, list
choices = "platform.targets"
default = { detect = "flutter-target" }

[[options]]
id = "shorebird"
type = "bool"
default = { if_file = "shorebird.yaml" }
show_if = "target != 'web'"       # a condition: ==, !=, in, not in, and, or, not

[[needs]]                         # tools from ../tools (or your own)
tool = "flutter"
version = "{project.flutter_version}"
[[needs]]
tool = "shorebird"
if = "shorebird"

[secrets]
SHOREBIRD_TOKEN = { if = "shorebird", about = "From `shorebird login:ci`." }

[[steps]]
name = "Build"
script = { windows = "build.ps1", unix = "build.sh" }
[[steps]]
name = "Say done"
run = "Write-Host done"

[results]
bring_back = ["dist/{version}/**"]
```

- **Defaults** can be a value or a rule read from the project (on your computer; no
  recipe code runs there): `{ if_file = "path or glob" }`, `{ if_contains = { file =
  "pubspec.yaml", text = "flutter:" } }`, with `then = <value>`, `{ first_of = [rules
  or values] }`, or a built-in detector: `flutter-target`, `node-package-manager`,
  `python-tool`.
- **Choices** can be limited to platforms (`platforms = ["windows"]`) or to projects
  with a file (`needs_file = "windows/**/*.iss"`).
- **Templates** in versions and results: `{option_id}`, `{version}` (the project's,
  from pubspec or package.json), `{project.flutter_version}`, `{project.node_version}`,
  `{project.python_version}`.
- **Steps** run in order in the project's copy, in one shell session (PowerShell on
  Windows), so environment variables a step sets reach the next ones. The job stops at
  the first step that fails. Options reach scripts only as `YONDER_OPT_<ID>`
  environment variables (lists one item per line), never pasted into a script.
- Tools a recipe needs come from `tools/` (see `tools/README.md`); their folders are
  on PATH for the steps.

Check a recipe while writing it: `yonder recipe show <name>` reads it (and reports
mistakes), and `yonder recipe check <machine> <name>` tries its tools on a machine.

## Shortcuts

`yonder setup <machine>` and `yonder prep <machine>` set the machine up for the
project's recipe (the one it saved, or the one that fits it); `yonder doctor <machine>`
only checks. In the app, a machine's **Prepare** button opens its Recipes tab.
