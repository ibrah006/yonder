//! From a recipe and its options to jobs: the readiness check, the installs for what's
//! missing, and the run itself.
//!
//! Scripts travel in environment variables (`YONDER_SCRIPT_<n>`, base64) next to a
//! short driver, so nothing has to fit on a command line and no option value is ever
//! pasted into a script: options reach scripts only as `YONDER_OPT_*` variables.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::catalog::{Catalog, Recipe, Tool};
use super::condition::{Condition, Value};
use super::format::{PerPlatform, Platform};
use super::options::Resolved;
use super::tool::Scope;
use crate::jobs::{JobProgram, JobSpec};
use crate::secrets::{SecretName, SecretTarget, SecretUse};

/// A tool a use of a recipe needs, at a version when one was asked for.
#[derive(Debug, Clone)]
pub struct NeededTool<'a> {
    pub tool: &'a Tool,
    pub version: Option<String>,
}

/// What a machine said about one tool.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolStatus {
    pub id: String,
    pub present: bool,
    /// What the check printed (e.g. the version found), last line.
    pub found: String,
}

/// Values recipes can read from the project: `{project.flutter_version}`, `{version}`.
pub fn project_facts(root: &Path) -> BTreeMap<String, String> {
    let mut facts = BTreeMap::new();
    // fvm: {"flutter": "3.47.5"}
    if let Ok(text) = std::fs::read_to_string(root.join(".fvmrc"))
        && let Ok(json) = serde_json::from_str::<serde_json::Value>(&text)
        && let Some(v) = json.get("flutter").and_then(|v| v.as_str())
    {
        facts.insert("project.flutter_version".into(), v.to_string());
    }
    if let Ok(pubspec) = std::fs::read_to_string(root.join("pubspec.yaml")) {
        for line in pubspec.lines() {
            // version: 1.8.55+1
            if let Some(v) = line.strip_prefix("version:") {
                let full = v.trim().trim_matches(['"', '\'']);
                facts.insert("project.version_full".into(), full.to_string());
                facts.insert(
                    "version".into(),
                    full.split('+').next().unwrap_or(full).to_string(),
                );
            }
            // An exact Flutter under environment: (two spaces in), unless .fvmrc said.
            if let Some(v) = line.strip_prefix("  flutter:") {
                let v = v.trim().trim_matches(['"', '\'']);
                if !v.is_empty() && v.chars().all(|c| c.is_ascii_digit() || c == '.') {
                    facts
                        .entry("project.flutter_version".into())
                        .or_insert(v.to_string());
                }
            }
        }
    }
    if let Ok(text) = std::fs::read_to_string(root.join("package.json"))
        && let Ok(json) = serde_json::from_str::<serde_json::Value>(&text)
        && let Some(v) = json.get("version").and_then(|v| v.as_str())
    {
        facts.entry("version".into()).or_insert(v.to_string());
    }
    if let Ok(text) = std::fs::read_to_string(root.join(".nvmrc"))
        .or_else(|_| std::fs::read_to_string(root.join(".node-version")))
    {
        facts.insert(
            "project.node_version".into(),
            text.trim().trim_start_matches('v').to_string(),
        );
    }
    // m_EditorVersion: 2022.3.20f1
    if let Ok(text) = std::fs::read_to_string(root.join("ProjectSettings/ProjectVersion.txt"))
        && let Some(v) = text
            .lines()
            .find_map(|l| l.strip_prefix("m_EditorVersion:"))
    {
        facts.insert("project.unity_version".into(), v.trim().to_string());
    }
    if let Ok(text) = std::fs::read_to_string(root.join(".python-version")) {
        facts.insert("project.python_version".into(), text.trim().to_string());
    }
    facts
}

/// Fills `{name}` in `template` from options and project facts. Unknown names stay
/// empty; `None` if anything it named was empty.
pub fn fill(
    template: &str,
    resolved: &Resolved,
    facts: &BTreeMap<String, String>,
) -> Option<String> {
    let mut out = String::new();
    let mut rest = template;
    let mut complete = true;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        let Some(end) = rest[start..].find('}') else {
            out.push_str(&rest[start..]);
            return Some(out);
        };
        let name = &rest[start + 1..start + end];
        let value = facts
            .get(name)
            .cloned()
            .or_else(|| resolved.scope.get(name).map(ToString::to_string))
            .unwrap_or_default();
        if value.is_empty() {
            complete = false;
        }
        out.push_str(&value);
        rest = &rest[start + end + 1..];
    }
    out.push_str(rest);
    complete.then_some(out)
}

/// The tools this use needs on `platform`, in install order (each after what it
/// needs), with versions filled in.
pub fn needed_tools<'a>(
    catalog: &'a Catalog,
    recipe: &Recipe,
    resolved: &Resolved,
    platform: Platform,
    facts: &BTreeMap<String, String>,
) -> Result<Vec<NeededTool<'a>>, String> {
    let mut wanted: Vec<(String, Option<String>)> = Vec::new();
    for need in &recipe.file.needs {
        let applies = match &need.when {
            Some(c) => Condition::parse(c)?.holds(&resolved.scope),
            None => true,
        };
        if !applies {
            continue;
        }
        let version = match &need.version {
            Some(template) => Some(fill(template, resolved, facts).ok_or_else(|| {
                format!(
                    "{} needs a {} version, and none was given or found in the project",
                    recipe.file.name, need.tool
                )
            })?),
            None => None,
        };
        wanted.push((need.tool.clone(), version));
    }

    let mut ordered: Vec<NeededTool<'a>> = Vec::new();
    let mut placed = BTreeSet::new();
    fn place<'a>(
        catalog: &'a Catalog,
        id: &str,
        version: Option<String>,
        platform: Platform,
        placed: &mut BTreeSet<String>,
        ordered: &mut Vec<NeededTool<'a>>,
        visiting: &mut Vec<String>,
    ) -> Result<(), String> {
        if placed.contains(id) {
            if let Some(existing) = ordered.iter_mut().find(|n| n.tool.file.id == id)
                && existing.version.is_none()
            {
                existing.version = version;
            }
            return Ok(());
        }
        if visiting.iter().any(|v| v == id) {
            return Err(format!(
                "tools need each other in a circle: {} → {id}",
                visiting.join(" → ")
            ));
        }
        let tool = catalog
            .tool(id)
            .ok_or_else(|| format!("there's no tool \"{id}\""))?;
        if !tool.file.platforms().contains(&platform) {
            return Err(format!(
                "{} can't be set up on {} yet",
                tool.file.name,
                platform.name()
            ));
        }
        visiting.push(id.to_string());
        for dep in &tool.file.needs {
            place(catalog, dep, None, platform, placed, ordered, visiting)?;
        }
        visiting.pop();
        placed.insert(id.to_string());
        ordered.push(NeededTool { tool, version });
        Ok(())
    }
    for (id, version) in wanted {
        place(
            catalog,
            &id,
            version,
            platform,
            &mut placed,
            &mut ordered,
            &mut Vec::new(),
        )?;
    }
    Ok(ordered)
}

/// Marks the readiness check's lines in the log.
const CHECK_MARK: &str = "YONDER-TOOL";

/// One job that runs every needed tool's check and reports each (read-only, no admin).
pub fn check_job(catalog: &Catalog, tools: &[NeededTool<'_>], platform: Platform) -> JobSpec {
    let mut driver = Driver::new(platform);
    for needed in tools {
        let script = script_of(catalog, needed.tool, &needed.tool.file.check, platform);
        driver.check(&needed.tool.file.id, needed.version.as_deref(), script);
    }
    driver.into_job("Check tools", false)
}

/// Reads the check job's log: one status per tool it checked.
pub fn read_check(log: &str) -> Vec<ToolStatus> {
    let lines: Vec<&str> = log.lines().collect();
    let mut statuses = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let Some(rest) = line.trim().strip_prefix(CHECK_MARK) else {
            continue;
        };
        let mut parts = rest.split_whitespace();
        let (Some(id), Some(code)) = (parts.next(), parts.next()) else {
            continue;
        };
        // The check's own output is just above its mark, after the previous mark.
        let found = lines[..i]
            .iter()
            .rev()
            .take_while(|l| !l.trim().starts_with(CHECK_MARK))
            .map(|l| l.trim())
            .find(|l| !l.is_empty())
            .unwrap_or("")
            .to_string();
        statuses.push(ToolStatus {
            id: id.to_string(),
            present: code == "0",
            found,
        });
    }
    statuses
}

/// The installs for `missing` tools: machine-wide ones as one administrator job (needs
/// the Admin permission), then the build account's as another. Either may be absent.
pub fn setup_jobs(
    catalog: &Catalog,
    missing: &[NeededTool<'_>],
    platform: Platform,
) -> (Option<JobSpec>, Option<JobSpec>) {
    let job = |scope: Scope, admin: bool, label: &str| {
        let mut driver = Driver::new(platform);
        let mut any = false;
        for needed in missing.iter().filter(|n| n.tool.file.scope == scope) {
            let script = script_of(catalog, needed.tool, &needed.tool.file.install, platform);
            driver.step(
                &format!("Install {}", needed.tool.file.name),
                needed.version.as_deref(),
                script,
            );
            any = true;
        }
        any.then(|| driver.into_job(label, admin))
    };
    (
        job(Scope::Machine, true, "Set up tools (administrator)"),
        job(Scope::User, false, "Set up tools"),
    )
}

/// The recipe's steps as one job in the project's copy (`cwd`), with the options and
/// secrets it asked for, and every needed tool's folders on PATH.
pub fn run_job(
    recipe: &Recipe,
    resolved: &Resolved,
    tools: &[NeededTool<'_>],
    platform: Platform,
    cwd: Option<String>,
) -> Result<JobSpec, String> {
    if !resolved.is_ok() {
        let problems: Vec<&str> = resolved.problems.iter().map(|(_, p)| p.as_str()).collect();
        return Err(problems.join("; "));
    }
    let mut driver = Driver::new(platform);
    for needed in tools {
        for path in needed.tool.file.paths_for(platform) {
            driver.path(path);
        }
    }
    for step in &recipe.file.steps {
        if let Some(c) = &step.when
            && !Condition::parse(c)?.holds(&resolved.scope)
        {
            continue;
        }
        let script = match (&step.run, &step.script) {
            (Some(run), _) => run.clone(),
            (None, Some(files)) => {
                let file = files.for_platform(platform).ok_or_else(|| {
                    format!(
                        "step \"{}\" has no script for {}",
                        step.name,
                        platform.name()
                    )
                })?;
                recipe
                    .script(file)
                    .ok_or_else(|| format!("{} has no file {file}", recipe.file.name))?
                    .to_string()
            }
            (None, None) => continue,
        };
        driver.step(&step.name, None, script);
    }
    let mut job = driver.into_job(&recipe.file.name, false);
    job.cwd = cwd;
    job.env.extend(resolved.env());
    job.env
        .push(("YONDER_RECIPE".into(), recipe.file.id.clone()));
    // The version each tool was set up at, for steps that pick one (YONDER_TOOL_NODE_VERSION).
    for needed in tools {
        if let Some(v) = &needed.version {
            let id = needed.tool.file.id.to_uppercase().replace('-', "_");
            job.env
                .push((format!("YONDER_TOOL_{id}_VERSION"), v.clone()));
        }
    }
    job.secrets = secrets(recipe, resolved)?;
    Ok(job)
}

/// The saved secrets this use asks for.
pub fn secrets(recipe: &Recipe, resolved: &Resolved) -> Result<Vec<SecretUse>, String> {
    let mut uses = Vec::new();
    for (name, need) in &recipe.file.secrets {
        if let Some(c) = &need.when
            && !Condition::parse(c)?.holds(&resolved.scope)
        {
            continue;
        }
        let name =
            SecretName::parse(name).ok_or_else(|| format!("\"{name}\" isn't a secret name"))?;
        let target = match &need.file {
            Some(path) => SecretTarget::File(path.clone()),
            None => SecretTarget::Env(name.as_str().to_string()),
        };
        uses.push(SecretUse { name, target });
    }
    Ok(uses)
}

/// What to bring back after the run: the recipe's patterns, filled in.
pub fn bring_back(
    recipe: &Recipe,
    resolved: &Resolved,
    facts: &BTreeMap<String, String>,
) -> Vec<String> {
    recipe
        .file
        .results
        .bring_back
        .iter()
        .flat_map(|p| {
            // A list option on its own ("{outputs}") gives one pattern per item.
            if let Some(name) = p.strip_prefix('{').and_then(|p| p.strip_suffix('}'))
                && let Some(Value::List(items)) = resolved.scope.get(name)
            {
                return items.iter().map(ToString::to_string).collect::<Vec<_>>();
            }
            fill(p, resolved, facts).into_iter().collect()
        })
        .collect()
}

/// A tool's script for `platform`, after the shared helpers.
fn script_of(catalog: &Catalog, tool: &Tool, files: &PerPlatform, platform: Platform) -> String {
    let script = files
        .for_platform(platform)
        .and_then(|f| tool.script(f))
        .unwrap_or_default();
    let helpers = catalog.shared_helpers(platform);
    if helpers.is_empty() {
        script.to_string()
    } else {
        format!("{helpers}\n{script}")
    }
}

/// Builds a job: a short driver on the command line, scripts in environment variables.
struct Driver {
    platform: Platform,
    lines: Vec<String>,
    env: Vec<(String, String)>,
}

impl Driver {
    fn new(platform: Platform) -> Driver {
        let lines = if platform == Platform::Windows {
            vec![
                "$ErrorActionPreference = 'Continue'".to_string(),
                // The step markers (▸ ✗) and tools' own output arrive as UTF-8.
                "[Console]::OutputEncoding = [Text.Encoding]::UTF8".to_string(),
                // Runs the script in YONDER_SCRIPT_<n> from a temporary file; its exit code.
                "function Invoke-YonderScript([int]$n, [string]$version) { \
                 $f = Join-Path $env:TEMP (\"yonder-$PID-$n.ps1\"); \
                 $text = [Text.Encoding]::UTF8.GetString([Convert]::FromBase64String((Get-Item \"env:YONDER_SCRIPT_$n\").Value)); \
                 [IO.File]::WriteAllText($f, $text, (New-Object Text.UTF8Encoding $true)); \
                 $env:YONDER_TOOL_VERSION = $version; $global:LASTEXITCODE = 0; \
                 try { & $f | Out-Host; if ($LASTEXITCODE) { $LASTEXITCODE } else { 0 } } \
                 catch { Write-Host $_; 1 } finally { Remove-Item -LiteralPath $f -ErrorAction SilentlyContinue } }"
                    .to_string(),
            ]
        } else {
            vec![
                "run_script() { f=\"${TMPDIR:-/tmp}/yonder-$$-$1.sh\"; \
                 eval \"printf '%s' \\\"\\$YONDER_SCRIPT_$1\\\"\" | base64 -d > \"$f\"; \
                 YONDER_TOOL_VERSION=\"$2\" bash \"$f\"; code=$?; rm -f \"$f\"; return $code; }"
                    .to_string(),
            ]
        };
        Driver {
            platform,
            lines,
            env: Vec::new(),
        }
    }

    fn add_script(&mut self, script: String) -> usize {
        let n = self.env.len() + 1;
        self.env.push((
            format!("YONDER_SCRIPT_{n}"),
            data_encoding::BASE64.encode(script.as_bytes()),
        ));
        n
    }

    fn path(&mut self, folder: &str) {
        let encoded = data_encoding::BASE64.encode(folder.as_bytes());
        self.lines.push(if self.platform == Platform::Windows {
            format!(
                "$env:Path = [Environment]::ExpandEnvironmentVariables([Text.Encoding]::UTF8.GetString([Convert]::FromBase64String('{encoded}'))) + ';' + $env:Path"
            )
        } else {
            format!("PATH=\"$(eval echo \"$(printf '%s' '{encoded}' | base64 -d)\"):$PATH\"; export PATH")
        });
    }

    /// A step: announced, run, and the job stops with its exit code if it fails.
    fn step(&mut self, name: &str, version: Option<&str>, script: String) {
        let n = self.add_script(script);
        let title = data_encoding::BASE64.encode(name.as_bytes());
        let version = version.unwrap_or("");
        let version_ok = version
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || ".-+_".contains(c));
        let version = if version_ok { version } else { "" };
        self.lines.push(if self.platform == Platform::Windows {
            format!(
                "$t = [Text.Encoding]::UTF8.GetString([Convert]::FromBase64String('{title}')); Write-Host \"`n▸ $t\"; \
                 $code = Invoke-YonderScript {n} '{version}' | Select-Object -Last 1; \
                 if ($code -ne 0) {{ Write-Host \"`n✗ $t failed (exit $code)\"; exit $code }}"
            )
        } else {
            format!(
                "t=\"$(printf '%s' '{title}' | base64 -d)\"; printf '\\n▸ %s\\n' \"$t\"; \
                 run_script {n} '{version}' || {{ code=$?; printf '\\n✗ %s failed (exit %s)\\n' \"$t\" \"$code\"; exit $code; }}"
            )
        });
    }

    /// A tool's check: never stops the job; reports `YONDER-TOOL <id> <exit code>`.
    fn check(&mut self, id: &str, version: Option<&str>, script: String) {
        let n = self.add_script(script);
        let version = version
            .filter(|v| {
                v.chars()
                    .all(|c| c.is_ascii_alphanumeric() || ".-+_".contains(c))
            })
            .unwrap_or("");
        // Tool ids are lowercase letters, digits and dashes: safe in a script.
        self.lines.push(if self.platform == Platform::Windows {
            format!("$code = Invoke-YonderScript {n} '{version}' | Select-Object -Last 1; Write-Host \"{CHECK_MARK} {id} $code\"")
        } else {
            format!("run_script {n} '{version}'; echo \"{CHECK_MARK} {id} $?\"")
        });
    }

    fn into_job(self, label: &str, admin: bool) -> JobSpec {
        let mut lines = self.lines;
        lines.push("exit 0".into());
        let mut job = if self.platform == Platform::Windows {
            JobSpec {
                program: JobProgram::Exec {
                    program: "powershell.exe".into(),
                    args: vec![
                        "-NoProfile".into(),
                        "-NonInteractive".into(),
                        "-ExecutionPolicy".into(),
                        "Bypass".into(),
                        "-OutputFormat".into(),
                        "Text".into(),
                        "-Command".into(),
                        lines.join("\n"),
                    ],
                },
                ..JobSpec::shell("")
            }
        } else {
            JobSpec::shell(lines.join("\n"))
        };
        job.env = self.env;
        job.label = Some(label.to_string());
        job.admin = admin;
        job
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recipe::options::resolve;

    fn catalog() -> (tempfile::TempDir, Catalog) {
        let home = tempfile::tempdir().unwrap();
        let tool = |id: &str, scope: &str, needs: &str, paths: &str| {
            let dir = home.path().join("tools").join(id);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(
                dir.join("tool.toml"),
                format!(
                    "id = \"{id}\"\nname = \"{id}\"\nabout = \"x\"\nscope = \"{scope}\"\nneeds = [{needs}]\n\
                     check = {{ windows = \"check.ps1\", unix = \"check.sh\" }}\n\
                     install = {{ windows = \"install.ps1\", unix = \"install.sh\" }}\n{paths}"
                ),
            )
            .unwrap();
            for f in ["check.ps1", "check.sh", "install.ps1", "install.sh"] {
                std::fs::write(dir.join(f), format!("echo {id} {f}")).unwrap();
            }
        };
        tool("git", "machine", "", "");
        tool("fvm", "user", "\"git\"", "");
        tool(
            "shorebird",
            "user",
            "\"git\"",
            "paths = { windows = ['%USERPROFILE%\\.shorebird\\bin'] }",
        );
        let dir = home.path().join("recipes/release");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("recipe.toml"),
            r#"
id = "me/release"
name = "Release"
version = "1.0.0"
summary = "x"
[platforms]
windows = {}
linux = {}
[[options]]
id = "shorebird"
type = "bool"
default = { if_file = "shorebird.yaml" }
[[needs]]
tool = "shorebird"
if = "shorebird"
[[needs]]
tool = "fvm"
version = "{project.flutter_version}"
[secrets]
SHOREBIRD_TOKEN = { if = "shorebird" }
[[steps]]
name = "Packages"
run = "flutter pub get"
[[steps]]
name = "Build"
script = { windows = "build.ps1", unix = "build.sh" }
[results]
bring_back = ["dist/{version}/**"]
"#,
        )
        .unwrap();
        std::fs::write(dir.join("build.ps1"), "flutter build windows").unwrap();
        std::fs::write(dir.join("build.sh"), "flutter build linux").unwrap();
        let catalog = Catalog::load(Some(home.path()), None);
        assert!(catalog.problems.is_empty(), "{:?}", catalog.problems);
        (home, catalog)
    }

    fn project() -> tempfile::TempDir {
        let p = tempfile::tempdir().unwrap();
        std::fs::write(p.path().join("shorebird.yaml"), "").unwrap();
        std::fs::write(p.path().join(".fvmrc"), r#"{"flutter": "3.47.5"}"#).unwrap();
        std::fs::write(
            p.path().join("pubspec.yaml"),
            "name: app\nversion: 1.8.55+2\n",
        )
        .unwrap();
        p
    }

    fn decode_scripts(job: &JobSpec) -> Vec<String> {
        job.env
            .iter()
            .filter(|(k, _)| k.starts_with("YONDER_SCRIPT_"))
            .map(|(_, v)| {
                String::from_utf8(data_encoding::BASE64.decode(v.as_bytes()).unwrap()).unwrap()
            })
            .collect()
    }

    #[test]
    fn tools_come_in_install_order_with_versions() {
        let (_home, catalog) = catalog();
        let p = project();
        let recipe = catalog.recipe("release").unwrap();
        let resolved = resolve(
            &recipe.file,
            Platform::Windows,
            Some(p.path()),
            &BTreeMap::new(),
        );
        let facts = project_facts(p.path());
        assert_eq!(facts["version"], "1.8.55");
        let tools = needed_tools(&catalog, recipe, &resolved, Platform::Windows, &facts).unwrap();
        let order: Vec<_> = tools.iter().map(|t| t.tool.file.id.as_str()).collect();
        assert_eq!(order, ["git", "shorebird", "fvm"]);
        assert_eq!(tools[2].version.as_deref(), Some("3.47.5"));

        // Without Shorebird, it isn't needed (and neither is its secret).
        let off = BTreeMap::from([("shorebird".into(), "false".into())]);
        let resolved = resolve(&recipe.file, Platform::Windows, Some(p.path()), &off);
        let tools = needed_tools(&catalog, recipe, &resolved, Platform::Windows, &facts).unwrap();
        assert!(!tools.iter().any(|t| t.tool.file.id == "shorebird"));
        assert!(secrets(recipe, &resolved).unwrap().is_empty());
    }

    #[test]
    fn a_missing_version_is_explained() {
        let (_home, catalog) = catalog();
        let bare = tempfile::tempdir().unwrap();
        let recipe = catalog.recipe("release").unwrap();
        let resolved = resolve(
            &recipe.file,
            Platform::Windows,
            Some(bare.path()),
            &BTreeMap::new(),
        );
        let err = needed_tools(
            &catalog,
            recipe,
            &resolved,
            Platform::Windows,
            &project_facts(bare.path()),
        )
        .unwrap_err();
        assert!(err.contains("fvm version"), "{err}");
    }

    #[test]
    fn check_setup_and_run_jobs() {
        let (_home, catalog) = catalog();
        let p = project();
        let recipe = catalog.recipe("release").unwrap();
        let resolved = resolve(
            &recipe.file,
            Platform::Windows,
            Some(p.path()),
            &BTreeMap::new(),
        );
        let facts = project_facts(p.path());
        let tools = needed_tools(&catalog, recipe, &resolved, Platform::Windows, &facts).unwrap();

        let check = check_job(&catalog, &tools, Platform::Windows);
        assert!(!check.admin);
        let checks = decode_scripts(&check);
        // Each tool script starts with the shared helpers.
        let tails: Vec<&str> = checks.iter().map(|c| c.lines().last().unwrap()).collect();
        assert_eq!(
            tails,
            [
                "echo git check.ps1",
                "echo shorebird check.ps1",
                "echo fvm check.ps1"
            ]
        );

        let (machine, user) = setup_jobs(&catalog, &tools, Platform::Windows);
        assert!(machine.unwrap().admin);
        let user = user.unwrap();
        let installs = decode_scripts(&user);
        let tails: Vec<&str> = installs.iter().map(|c| c.lines().last().unwrap()).collect();
        assert_eq!(
            tails,
            ["echo shorebird install.ps1", "echo fvm install.ps1"]
        );
        assert!(!user.admin);

        let run = run_job(
            recipe,
            &resolved,
            &tools,
            Platform::Windows,
            Some("C:\\w".into()),
        )
        .unwrap();
        assert_eq!(
            decode_scripts(&run),
            ["flutter pub get", "flutter build windows"]
        );
        assert!(
            run.env
                .iter()
                .any(|(k, v)| k == "YONDER_OPT_SHOREBIRD" && v == "true")
        );
        assert_eq!(run.secrets.len(), 1);
        assert_eq!(run.cwd.as_deref(), Some("C:\\w"));
        let JobProgram::Exec { args, .. } = &run.program else {
            panic!()
        };
        let driver = args.last().unwrap();
        assert!(driver.contains("ExpandEnvironmentVariables"), "{driver}");
        // Nothing from the recipe or options is pasted in: only base64 and numbers.
        assert!(!driver.contains("flutter"));
        assert!(driver.len() < 8_000, "{}", driver.len());

        assert_eq!(bring_back(recipe, &resolved, &facts), ["dist/1.8.55/**"]);
    }

    #[test]
    fn check_logs_are_read() {
        let log = "Git 2.47\nYONDER-TOOL git 0\n\nYONDER-TOOL fvm 1\nShorebird 1.6\nYONDER-TOOL shorebird 0\n";
        assert_eq!(
            read_check(log),
            [
                ToolStatus {
                    id: "git".into(),
                    present: true,
                    found: "Git 2.47".into()
                },
                ToolStatus {
                    id: "fvm".into(),
                    present: false,
                    found: String::new()
                },
                ToolStatus {
                    id: "shorebird".into(),
                    present: true,
                    found: "Shorebird 1.6".into()
                },
            ]
        );
    }

    #[test]
    fn the_built_in_flutter_release_plans_a_shorebird_installer_build() {
        let catalog = Catalog::built_in();
        let recipe = catalog.recipe("flutter-release").expect("built in");
        let p = project();
        std::fs::write(
            p.path().join("pubspec.yaml"),
            "name: app\nversion: 1.8.55+2\nflutter:\n",
        )
        .unwrap();
        std::fs::create_dir_all(p.path().join("windows/packaging")).unwrap();
        std::fs::write(p.path().join("windows/packaging/app.iss"), "").unwrap();
        assert!(recipe.fits(p.path()));

        let resolved = resolve(
            &recipe.file,
            Platform::Windows,
            Some(p.path()),
            &BTreeMap::new(),
        );
        assert!(resolved.is_ok(), "{:?}", resolved.problems);
        let env: BTreeMap<_, _> = resolved.env().into_iter().collect();
        assert_eq!(env["YONDER_OPT_TARGET"], "windows");
        assert_eq!(env["YONDER_OPT_FLUTTER"], "project");
        assert_eq!(env["YONDER_OPT_SHOREBIRD"], "true");
        assert_eq!(env["YONDER_OPT_PACKAGE"], "inno");

        let facts = project_facts(p.path());
        let tools = needed_tools(&catalog, recipe, &resolved, Platform::Windows, &facts).unwrap();
        let ids: Vec<_> = tools.iter().map(|t| t.tool.file.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "git",
                "fvm",
                "flutter",
                "shorebird",
                "visual-studio-cpp",
                "nuget",
                "windows-build-settings",
                "inno-setup"
            ]
        );
        assert_eq!(tools[2].version.as_deref(), Some("3.47.5"));

        let run = run_job(recipe, &resolved, &tools, Platform::Windows, None).unwrap();
        assert_eq!(run.secrets.len(), 1);
        assert_eq!(decode_scripts(&run).len(), 4);
        assert_eq!(
            bring_back(recipe, &resolved, &facts),
            ["dist/1.8.55/**", "symbols/1.8.55/**"]
        );

        // Web: no Shorebird, obfuscation or installer questions, and no C++ tools.
        let web = BTreeMap::from([("target".into(), "web".into())]);
        let resolved = resolve(&recipe.file, Platform::Windows, Some(p.path()), &web);
        assert!(resolved.is_ok(), "{:?}", resolved.problems);
        let tools = needed_tools(&catalog, recipe, &resolved, Platform::Windows, &facts).unwrap();
        assert!(!tools.iter().any(|t| {
            ["shorebird", "visual-studio-cpp", "inno-setup"].contains(&t.tool.file.id.as_str())
        }));
    }

    /// Every built-in recipe, on every platform it lists, in a project made to fit it:
    /// options resolve (required ones given), tools are found, and the run job builds.
    #[test]
    fn every_built_in_recipe_plans() {
        let catalog = Catalog::built_in();
        let mut planned = 0;
        for recipe in catalog.recipes() {
            for platform in recipe.file.platforms.keys() {
                let p = tempfile::tempdir().unwrap();
                for f in &recipe.file.fits.files {
                    let name = f
                        .replace("*.{csproj,sln,slnx}", "app.csproj")
                        .replace('*', "x");
                    let path = p.path().join(name.trim_end_matches('/'));
                    if f.ends_with('/') {
                        std::fs::create_dir_all(&path).unwrap();
                    } else {
                        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                        std::fs::write(&path, "").unwrap();
                    }
                }
                for (file, text) in &recipe.file.fits.contains {
                    let path = p.path().join(file);
                    let mut content = std::fs::read_to_string(&path).unwrap_or_default();
                    content.push_str(&format!("\n{text}\n"));
                    std::fs::write(&path, content).unwrap();
                }
                // Versions the project would pin.
                std::fs::write(p.path().join(".fvmrc"), r#"{"flutter": "3.47.5"}"#).unwrap();
                std::fs::write(p.path().join(".nvmrc"), "22").unwrap();
                std::fs::create_dir_all(p.path().join("ProjectSettings")).unwrap();
                std::fs::write(
                    p.path().join("ProjectSettings/ProjectVersion.txt"),
                    "m_EditorVersion: 6000.0.1f1\n",
                )
                .unwrap();
                assert!(
                    recipe.misfit(p.path()).is_none(),
                    "{}: made project doesn't fit",
                    recipe.file.id
                );

                // Required options that are empty by default get a sample value.
                let first = resolve(&recipe.file, *platform, Some(p.path()), &BTreeMap::new());
                let mut given = BTreeMap::new();
                for o in &first.options {
                    if o.required && !o.hidden && !o.value.truthy() {
                        let sample = match o.id.as_str() {
                            "flutter_version" => "3.47.5",
                            "node_version" => "22",
                            "version" => "1.2.3",
                            "package" => "Publisher.App",
                            "urls" => "https://example.com/app.exe",
                            "url" => "https://example.com/app.zip",
                            "method" => "Builder.Build",
                            "exe" => "%LOCALAPPDATA%\\App\\app.exe",
                            _ => "sample",
                        };
                        given.insert(o.id.clone(), sample.to_string());
                    }
                }
                let resolved = resolve(&recipe.file, *platform, Some(p.path()), &given);
                assert!(
                    resolved.is_ok(),
                    "{}: {:?}",
                    recipe.file.id,
                    resolved.problems
                );
                let facts = project_facts(p.path());
                let tools = needed_tools(&catalog, recipe, &resolved, *platform, &facts)
                    .unwrap_or_else(|e| panic!("{}: {e}", recipe.file.id));
                let job = run_job(recipe, &resolved, &tools, *platform, Some("C:\\w".into()))
                    .unwrap_or_else(|e| panic!("{}: {e}", recipe.file.id));
                assert!(
                    !decode_scripts(&job).is_empty(),
                    "{}: no steps",
                    recipe.file.id
                );
                let _ = check_job(&catalog, &tools, *platform);
                let _ = setup_jobs(&catalog, &tools, *platform);
                // Every script fits in an environment variable (32,767 characters).
                for (k, v) in &job.env {
                    assert!(
                        v.len() < 32_000,
                        "{}: {k} is {} characters",
                        recipe.file.id,
                        v.len()
                    );
                }
                planned += 1;
            }
        }
        assert!(planned >= 37, "only {planned} recipes planned");
    }
}
