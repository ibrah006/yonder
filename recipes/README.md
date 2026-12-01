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
| Flutter & Dart | `flutter-release` | Windows app, web, Android APK or App Bundle; the project's Flutter (fvm), an exact one or the machine's; Shorebird; obfuscation with symbols; zip, Inno Setup or MSIX; dart-defines, flavor, version override |
| | `shorebird-patch` | A Dart-only fix for a release, to staging or stable |
| | `flutter-tests` | Unit/widget tests (coverage, goldens) or integration tests on the desktop |
| | `flutter-analyze` | dart analyze (fatal warnings or infos) and dart format |
| | `dart-compile` | A Dart CLI as a native .exe |
| | `melos-workspace` | Bootstrap a monorepo and run its Melos scripts |
| Mobile | `android-release` | Gradle AAB or APK, signed with your saved keystore |
| | `react-native-android` | React Native Android release, signed |
| | `expo-android` | Expo prebuild + Gradle, without EAS cloud |
| Web & JavaScript | `node-build-test` | npm/pnpm/yarn/bun install and scripts, with the project's Node |
| | `playwright-tests` | End-to-end tests in Windows browsers; the HTML report comes back |
| | `cypress-tests` | Cypress in Windows browsers; screenshots and videos come back |
| | `web-dev-server` | The dev or preview server on the big machine, used through `yonder forward` |
| | `storybook-build` | A static Storybook |
| | `deno-tasks` | deno test and deno.json tasks |
| | `hugo-site` | A Hugo site (extended, with Sass) |
| | `lighthouse-audit` | Performance, accessibility, best practices and SEO scores, HTML report |
| | `k6-load-test` | A k6 load test from another network |
| Desktop apps | `electron-app` | electron-builder: NSIS, MSI, portable or zip; optional signing |
| | `tauri-app` | NSIS and MSI bundles |
| | `dotnet-publish` | Self-contained, single-file, trimmed or ready-to-run .NET apps |
| | `maui-windows` | .NET MAUI for Windows, unpackaged or MSIX |
| Windows packaging | `sign-windows-files` | Authenticode signing with your .pfx (a saved secret), timestamped |
| | `installer-smoke-test` | Install silently, check it starts, uninstall cleanly |
| | `winget-manifest` | A new version's winget manifest with WingetCreate |
| | `wix-installer` | An MSI from WiX v5 source |
| | `msix-package` | An MSIX from an app folder with MakeAppx, optionally signed |
| | `chocolatey-package` | A .nupkg, optionally test-installed |
| | `scoop-manifest` | A Scoop manifest with the download's SHA-256 |
| Python & data | `python-tests` | pytest with uv, Poetry or requirements.txt |
| | `python-script` | Any script with the project's packages; outputs come back |
| | `jupyter-run` | A notebook run top to bottom with parameters (papermill) |
| | `pyinstaller-exe` | A Python app as a Windows .exe |
| | `pytorch-train` | Training on the NVIDIA GPU; checkpoints come back |
| Systems languages | `rust-build-test` | cargo build/test/clippy (MSVC) |
| | `go-build-test` | Tests and cross-compiled binaries |
| | `goreleaser-snapshot` | Release archives and checksums, nothing published |
| | `cmake-vcpkg` | CMake + Ninja + MSVC, vcpkg dependencies, ctest |
| | `gradle-build` | Gradle tasks with the JDK you pick |
| | `maven-build` | Maven goals with the JDK you pick |
| | `zig-build` | Zig build and test, native or cross-compiled |
| | `ruby-tests` | Bundler, then RSpec, Minitest or rake |
| | `php-tests` | Composer, then PHPUnit or `composer test` |
| Games, 3D & media | `unity-build` | The project's Editor version; Windows player or your build method |
| | `blender-render` | A frame or an animation on the GPU |
| | `ffmpeg-batch` | H.264/H.265/AV1 conversion, NVENC on the GPU |
| | `godot-export` | A Godot export preset, with the version it needs |
| AI | `ollama-server` | Open models served on the machine; `yonder forward` to use them |
| | `whisper-transcribe` | Text and subtitles from recordings, on the GPU |
| | `comfyui-server` | ComfyUI's web UI on the GPU, through `yonder forward` |
| Machine | `windows-dev-machine` | Build settings plus the toolchains you pick |
| | `machine-health` | Disk, memory, restarts, Defender, GPU |
| | `wsl-command` | A Linux command in the project's copy, through WSL |
| | `terraform-plan` | init, validate and plan with credentials from secrets; nothing applied |
| | `dependency-audit` | Known vulnerabilities in lock files (OSV-Scanner) |
| | `docker-build` | An image from the Dockerfile, optionally pushed or saved |

The tools they set up (`tools/`): git, fvm, Flutter, the machine's Flutter, Shorebird,
Visual Studio C++ tools, NuGet, Inno Setup, Windows build settings, Node.js, Bun, uv,
Rust, Go, .NET SDK, SignTool, Blender, Ollama, NVIDIA GPU (check only), Unity Editor,
Java (Temurin), Android SDK, vcpkg, FFmpeg, GoReleaser, WingetCreate, WSL, Maven, Zig,
Ruby, PHP, Composer, Deno, WiX, Chocolatey, Hugo, Chrome, k6, Terraform, OSV-Scanner,
Godot, Docker (check only).

Some antivirus tools block unsigned programs that scripts start (Windows says "Access is
denied"). Tool checks say so by name; allow the program in the antivirus. Recipes run
Python and WiX through signed launchers (`uv run`, `dotnet`) to avoid it.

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
