//! A recipe's options for one use: what the person chose, or the defaults worked out
//! from the project's files, checked against each option's type and choices.
//!
//! The result feeds the form in the app (choices offered, what's shown), the
//! conditions (`if`, `show_if`) and the job (each option as `YONDER_OPT_<ID>`).

use std::collections::BTreeMap;
use std::path::Path;

use super::condition::{Condition, Scope, Value};
use super::format::{Choice, Choices, Default, OptionDef, OptionKind, Platform, RecipeFile, Rule};

/// One option as the form shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct OptionView {
    pub id: String,
    pub label: String,
    pub help: Option<String>,
    pub kind: OptionKind,
    /// (value, label) for choice options, already narrowed to this machine and project.
    pub choices: Vec<(String, String)>,
    pub value: Value,
    pub advanced: bool,
    pub required: bool,
    /// Hidden by its `show_if`; its value isn't passed on.
    pub hidden: bool,
}

/// A recipe's options worked out for one machine and project.
#[derive(Debug, Clone)]
pub struct Resolved {
    pub options: Vec<OptionView>,
    /// Values of the shown options, plus `platform`: what conditions read.
    pub scope: Scope,
    /// What's wrong with the given values, per option id.
    pub problems: Vec<(String, String)>,
}

impl Resolved {
    pub fn is_ok(&self) -> bool {
        self.problems.is_empty()
    }

    /// `YONDER_OPT_<ID>` for each shown option, for the job's scripts. Lists are one
    /// item per line; booleans `true`/`false`.
    pub fn env(&self) -> Vec<(String, String)> {
        self.options
            .iter()
            .filter(|o| !o.hidden)
            .map(|o| {
                let value = match &o.value {
                    Value::List(items) => items
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join("\n"),
                    other => other.to_string(),
                };
                (format!("YONDER_OPT_{}", o.id.to_uppercase()), value)
            })
            .collect()
    }

    /// The chosen values as text, to save and give back next time.
    pub fn chosen(&self) -> BTreeMap<String, String> {
        self.options
            .iter()
            .filter(|o| !o.hidden)
            .map(|o| {
                let text = match &o.value {
                    Value::List(items) => items
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join("\n"),
                    other => other.to_string(),
                };
                (o.id.clone(), text)
            })
            .collect()
    }
}

/// Works out the options of `recipe` on `platform` for the project at `project` (when
/// there is one here), using `given` values (as typed: text, `true`/`false`, lists one
/// item per line) where there are some.
pub fn resolve(
    recipe: &RecipeFile,
    platform: Platform,
    project: Option<&Path>,
    given: &BTreeMap<String, String>,
) -> Resolved {
    let mut problems = Vec::new();
    let mut views = Vec::new();
    let mut scope = Scope::new();
    scope.insert("platform".into(), Value::Text(platform.name().into()));

    for id in given.keys() {
        if !recipe.options.iter().any(|o| &o.id == id) {
            problems.push((
                id.clone(),
                format!("{} has no option \"{id}\"", recipe.name),
            ));
        }
    }

    for option in &recipe.options {
        let choices = choices(recipe, option, platform, project);
        let value = match given.get(&option.id) {
            Some(text) => match parse(option, text, &choices) {
                Ok(v) => v,
                Err(e) => {
                    problems.push((option.id.clone(), e));
                    Value::None
                }
            },
            None => match default(option, platform, project, &choices) {
                Ok(v) => v,
                Err(e) => {
                    problems.push((option.id.clone(), e));
                    Value::None
                }
            },
        };
        scope.insert(option.id.clone(), value.clone());
        views.push(OptionView {
            id: option.id.clone(),
            label: option
                .label
                .clone()
                .unwrap_or_else(|| option.id.replace('_', " ")),
            help: option.help.clone(),
            kind: option.kind,
            choices,
            value,
            advanced: option.advanced,
            required: option.required,
            hidden: false,
        });
    }

    // Visibility depends on values, which are all known now. A hidden option reads as
    // empty, which may hide others in turn: repeat until nothing changes.
    loop {
        let mut changed = false;
        for (view, option) in views.iter_mut().zip(&recipe.options) {
            let hidden = option
                .show_if
                .as_deref()
                .and_then(|c| Condition::parse(c).ok())
                .is_some_and(|c| !c.holds(&scope));
            if hidden != view.hidden {
                view.hidden = hidden;
                scope.insert(
                    view.id.clone(),
                    if hidden {
                        Value::None
                    } else {
                        view.value.clone()
                    },
                );
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }

    for view in &views {
        if view.hidden {
            continue;
        }
        if view.required && !view.value.truthy() {
            problems.push((view.id.clone(), format!("{} is needed", view.label)));
        }
        if let (Some(pattern), Some(option)) = (
            recipe
                .options
                .iter()
                .find(|o| o.id == view.id)
                .and_then(|o| o.pattern.as_deref()),
            recipe.options.iter().find(|o| o.id == view.id),
        ) {
            let Ok(re) = regex_lite::Regex::new(&format!("^(?:{pattern})$")) else {
                continue;
            };
            let texts: Vec<String> = match &view.value {
                Value::List(items) => items.iter().map(ToString::to_string).collect(),
                Value::None => vec![],
                Value::Text(t) if t.is_empty() => vec![],
                other => vec![other.to_string()],
            };
            if let Some(bad) = texts.iter().find(|t| !re.is_match(t)) {
                problems.push((
                    option.id.clone(),
                    format!("\"{bad}\" doesn't fit {}", view.label),
                ));
            }
        }
    }

    Resolved {
        options: views,
        scope,
        problems,
    }
}

/// The choices of a choice option on this platform and project.
fn choices(
    recipe: &RecipeFile,
    option: &OptionDef,
    platform: Platform,
    project: Option<&Path>,
) -> Vec<(String, String)> {
    match &option.choices {
        Some(Choices::FromPlatform(list)) => {
            let name = list.trim_start_matches("platform.");
            recipe
                .platforms
                .get(&platform)
                .and_then(|lists| lists.get(name))
                .map(|values| values.iter().map(|v| (v.clone(), v.clone())).collect())
                .unwrap_or_default()
        }
        Some(Choices::List(list)) => list
            .iter()
            .filter(|c| match c {
                Choice::Plain(_) => true,
                Choice::Full(def) => {
                    def.platforms
                        .as_ref()
                        .is_none_or(|ps| ps.contains(&platform))
                        && def
                            .needs_file
                            .as_deref()
                            .is_none_or(|glob| has_file(project, glob))
                }
            })
            .map(|c| (c.value().to_string(), c.label().to_string()))
            .collect(),
        None => Vec::new(),
    }
}

/// Reads typed text as the option's kind.
fn parse(option: &OptionDef, text: &str, choices: &[(String, String)]) -> Result<Value, String> {
    let label = option.label.as_deref().unwrap_or(&option.id);
    Ok(match option.kind {
        OptionKind::Bool => match text.trim() {
            "true" | "yes" | "on" | "1" => Value::Bool(true),
            "false" | "no" | "off" | "0" | "" => Value::Bool(false),
            other => return Err(format!("{label}: \"{other}\" isn't yes or no")),
        },
        OptionKind::Choice => {
            let text = text.trim();
            if !choices.iter().any(|(v, _)| v == text) {
                let offered: Vec<&str> = choices.iter().map(|(v, _)| v.as_str()).collect();
                return Err(format!(
                    "{label}: \"{text}\" isn't one of {}",
                    offered.join(", ")
                ));
            }
            Value::Text(text.into())
        }
        OptionKind::Text => Value::Text(text.trim().into()),
        OptionKind::Number => Value::Number(
            text.trim()
                .parse()
                .map_err(|_| format!("{label}: \"{}\" isn't a number", text.trim()))?,
        ),
        OptionKind::List => Value::List(
            text.lines()
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .map(|l| Value::Text(l.into()))
                .collect(),
        ),
    })
}

/// The option's default for this platform and project.
fn default(
    option: &OptionDef,
    platform: Platform,
    project: Option<&Path>,
    choices: &[(String, String)],
) -> Result<Value, String> {
    let fallback = || match option.kind {
        OptionKind::Bool => Value::Bool(false),
        OptionKind::Choice => choices
            .first()
            .map(|(v, _)| Value::Text(v.clone()))
            .unwrap_or(Value::None),
        OptionKind::List => Value::List(Vec::new()),
        OptionKind::Text => Value::Text(String::new()),
        OptionKind::Number => Value::None,
    };
    let Some(spec) = &option.default else {
        return Ok(fallback());
    };
    let value = evaluate(spec, option, platform, project, choices)?.unwrap_or_else(fallback);
    // A default that isn't on offer here (e.g. a target this machine can't build) falls back.
    if option.kind == OptionKind::Choice
        && let Value::Text(v) = &value
        && !choices.iter().any(|(c, _)| c == v)
    {
        return Ok(fallback());
    }
    Ok(value)
}

/// A default spec's value, or None when its rule doesn't apply.
fn evaluate(
    spec: &Default,
    option: &OptionDef,
    platform: Platform,
    project: Option<&Path>,
    choices: &[(String, String)],
) -> Result<Option<Value>, String> {
    Ok(Some(match spec {
        Default::Bool(b) => Value::Bool(*b),
        Default::Number(n) => Value::Number(*n),
        Default::Text(t) => Value::Text(t.clone()),
        Default::List(l) => Value::List(l.iter().map(|t| Value::Text(t.clone())).collect()),
        Default::Rule(rule) => return rule_value(rule, option, platform, project, choices),
    }))
}

fn rule_value(
    rule: &Rule,
    option: &OptionDef,
    platform: Platform,
    project: Option<&Path>,
    choices: &[(String, String)],
) -> Result<Option<Value>, String> {
    if let Some(list) = &rule.first_of {
        for spec in list {
            if let Some(v) = evaluate(spec, option, platform, project, choices)? {
                return Ok(Some(v));
            }
        }
        return Ok(None);
    }
    if let Some(name) = &rule.detect {
        return detect(name, platform, project, choices);
    }
    let test = match (&rule.if_file, &rule.if_contains) {
        (Some(glob), None) => Some(has_file(project, glob)),
        (None, Some(c)) => Some(
            project
                .and_then(|p| std::fs::read_to_string(p.join(&c.file)).ok())
                .is_some_and(|text| text.contains(&c.text)),
        ),
        (None, None) => None,
        (Some(_), Some(_)) => {
            return Err("a default rule tests one thing: if_file or if_contains".into());
        }
    };
    let then = rule.then.as_ref().map(toml_value).transpose()?;
    Ok(match test {
        // A plain test: true or false for a bool option, the `then` value otherwise.
        Some(holds) if then.is_none() && option.kind == OptionKind::Bool => {
            Some(Value::Bool(holds))
        }
        Some(true) => then.or(Some(Value::Bool(true))),
        Some(false) => None,
        None => then,
    })
}

fn toml_value(value: &toml::Value) -> Result<Value, String> {
    Ok(match value {
        toml::Value::String(s) => Value::Text(s.clone()),
        toml::Value::Boolean(b) => Value::Bool(*b),
        toml::Value::Integer(i) => Value::Number(*i as f64),
        toml::Value::Float(f) => Value::Number(*f),
        toml::Value::Array(items) => {
            Value::List(items.iter().map(toml_value).collect::<Result<_, _>>()?)
        }
        other => return Err(format!("{other} can't be an option's value")),
    })
}

/// Whether the project has a file matching `glob` (a plain path, or a pattern like
/// `windows/packaging/*.iss`, matched within two folder levels of its parent).
fn has_file(project: Option<&Path>, glob: &str) -> bool {
    let Some(root) = project else {
        return false;
    };
    if !glob.contains(['*', '?', '[']) {
        return root.join(glob.trim_end_matches('/')).exists();
    }
    let Ok(matcher) = globset::Glob::new(glob).map(|g| g.compile_matcher()) else {
        return false;
    };
    // Search under the pattern's fixed leading folders only.
    let fixed: Vec<&str> = glob
        .split('/')
        .take_while(|p| !p.contains(['*', '?', '[']))
        .collect();
    let start = root.join(fixed.join("/"));
    let depth = glob.split('/').count() - fixed.len();
    walk(&start, depth.min(4)).iter().any(|p| {
        p.strip_prefix(root)
            .is_ok_and(|rel| matcher.is_match(rel.to_string_lossy().replace('\\', "/")))
    })
}

fn walk(dir: &Path, depth: usize) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    if depth == 0 {
        return out;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            out.extend(walk(&path, depth - 1));
        }
        out.push(path);
    }
    out
}

/// Detectors Yonder has built in: values worked out from a project and the machine.
fn detect(
    name: &str,
    platform: Platform,
    project: Option<&Path>,
    choices: &[(String, String)],
) -> Result<Option<Value>, String> {
    let offered = |v: &str| choices.iter().any(|(c, _)| c == v);
    let has = |p: &str| project.is_some_and(|root| root.join(p).exists());
    Ok(match name {
        // The machine's own desktop app when the project has it, else the first target.
        "flutter-target" => {
            let own = platform.name();
            if has(own) && offered(own) {
                Some(Value::Text(own.into()))
            } else {
                None
            }
        }
        // npm, pnpm, yarn or bun, from the project's lock file.
        "node-package-manager" => [
            ("pnpm-lock.yaml", "pnpm"),
            ("yarn.lock", "yarn"),
            ("bun.lockb", "bun"),
            ("bun.lock", "bun"),
            ("package-lock.json", "npm"),
        ]
        .into_iter()
        .find(|(file, _)| has(file))
        .map(|(_, pm)| Value::Text(pm.into())),
        // uv, poetry or pip, from the project's files.
        "python-tool" => [
            ("uv.lock", "uv"),
            ("poetry.lock", "poetry"),
            ("requirements.txt", "pip"),
        ]
        .into_iter()
        .find(|(file, _)| has(file))
        .map(|(_, t)| Value::Text(t.into())),
        other => return Err(format!("no detector called \"{other}\"")),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const RECIPE: &str = r#"
id = "yonder/flutter-release"
name = "Flutter release"
version = "1.0.0"
summary = "Build a release."

[platforms]
windows = { targets = ["windows", "apk", "web"] }
linux = { targets = ["linux", "apk", "web"] }

[[options]]
id = "target"
type = "choice"
choices = "platform.targets"
default = { detect = "flutter-target" }

[[options]]
id = "shorebird"
type = "bool"
default = { if_file = "shorebird.yaml" }

[[options]]
id = "flutter"
type = "choice"
choices = ["fvm", "machine"]
default = { first_of = [{ if_file = ".fvmrc", then = "fvm" }, "machine"] }

[[options]]
id = "package"
type = "choice"
choices = ["folder", { value = "inno", platforms = ["windows"], needs_file = "windows/packaging/*.iss" }]
show_if = "target == 'windows'"

[[options]]
id = "version"
type = "text"
pattern = '\d+\.\d+\.\d+'

[[options]]
id = "defines"
type = "list"
advanced = true

[[steps]]
name = "Build"
run = "flutter build"
"#;

    fn recipe() -> RecipeFile {
        RecipeFile::parse(RECIPE).unwrap()
    }

    fn project(files: &[&str]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        for f in files {
            let path = dir.path().join(f);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            if f.ends_with('/') {
                std::fs::create_dir_all(&path).unwrap();
            } else {
                std::fs::write(path, "").unwrap();
            }
        }
        dir
    }

    fn view<'a>(r: &'a Resolved, id: &str) -> &'a OptionView {
        r.options.iter().find(|o| o.id == id).unwrap()
    }

    #[test]
    fn defaults_come_from_the_project() {
        let p = project(&[
            "windows/",
            "shorebird.yaml",
            ".fvmrc",
            "windows/packaging/app.iss",
        ]);
        let r = resolve(
            &recipe(),
            Platform::Windows,
            Some(p.path()),
            &BTreeMap::new(),
        );
        assert!(r.is_ok(), "{:?}", r.problems);
        assert_eq!(view(&r, "target").value, Value::Text("windows".into()));
        assert_eq!(view(&r, "shorebird").value, Value::Bool(true));
        assert_eq!(view(&r, "flutter").value, Value::Text("fvm".into()));
        assert_eq!(view(&r, "package").choices.len(), 2);
        assert!(!view(&r, "package").hidden);
    }

    #[test]
    fn a_bare_project_gets_plain_defaults_and_narrowed_choices() {
        let p = project(&[]);
        let r = resolve(&recipe(), Platform::Linux, Some(p.path()), &BTreeMap::new());
        assert_eq!(view(&r, "target").value, Value::Text("linux".into()));
        assert_eq!(view(&r, "shorebird").value, Value::Bool(false));
        assert_eq!(view(&r, "flutter").value, Value::Text("machine".into()));
        // Not a Windows build: the installer question is hidden and passed on empty.
        assert!(view(&r, "package").hidden);
        assert_eq!(r.scope["package"], Value::None);
        assert!(!r.env().iter().any(|(k, _)| k == "YONDER_OPT_PACKAGE"));
    }

    #[test]
    fn given_values_are_checked() {
        let p = project(&[]);
        let given = BTreeMap::from([
            ("target".into(), "macos".into()),
            ("shorebird".into(), "maybe".into()),
            ("version".into(), "1.2".into()),
            ("nope".into(), "x".into()),
        ]);
        let r = resolve(&recipe(), Platform::Windows, Some(p.path()), &given);
        let ids: Vec<&str> = r.problems.iter().map(|(id, _)| id.as_str()).collect();
        assert_eq!(ids, ["nope", "target", "shorebird", "version"]);
    }

    #[test]
    fn env_and_saved_choices() {
        let p = project(&["windows/"]);
        let given = BTreeMap::from([
            ("defines".into(), "API=https://x\n\nMODE=prod".into()),
            ("version".into(), "1.8.55".into()),
        ]);
        let r = resolve(&recipe(), Platform::Windows, Some(p.path()), &given);
        assert!(r.is_ok(), "{:?}", r.problems);
        let env: BTreeMap<_, _> = r.env().into_iter().collect();
        assert_eq!(env["YONDER_OPT_DEFINES"], "API=https://x\nMODE=prod");
        assert_eq!(env["YONDER_OPT_SHOREBIRD"], "false");
        assert_eq!(r.chosen()["version"], "1.8.55");
    }
}
