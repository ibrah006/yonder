//! `recipe.toml`: what a recipe says about itself, read and checked.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

use super::condition::Condition;

/// An operating system a recipe can run on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    Windows,
    Macos,
    Linux,
}

impl Platform {
    pub fn name(self) -> &'static str {
        match self {
            Platform::Windows => "windows",
            Platform::Macos => "macos",
            Platform::Linux => "linux",
        }
    }

    pub fn from_os(os: crate::Os) -> Option<Platform> {
        match os {
            crate::Os::Windows => Some(Platform::Windows),
            crate::Os::MacOs => Some(Platform::Macos),
            crate::Os::Linux => Some(Platform::Linux),
        }
    }
}

/// A recipe file, as written.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecipeFile {
    /// `publisher/name`, lowercase.
    pub id: String,
    pub name: String,
    /// The recipe's own version.
    pub version: String,
    pub summary: String,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    /// The oldest Yonder that understands it, e.g. `>=0.2`.
    #[serde(default)]
    pub yonder: Option<String>,
    /// Platforms it runs on, each with named lists options can choose from
    /// (`choices = "platform.targets"`).
    pub platforms: BTreeMap<Platform, BTreeMap<String, Vec<String>>>,
    #[serde(default)]
    pub fits: Fits,
    #[serde(default)]
    pub options: Vec<OptionDef>,
    #[serde(default)]
    pub needs: Vec<Need>,
    #[serde(default)]
    pub secrets: BTreeMap<String, SecretNeed>,
    pub steps: Vec<Step>,
    #[serde(default)]
    pub results: Results,
}

/// Which projects a recipe fits, so it can be suggested.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fits {
    /// Paths that must exist (a trailing `/` means a folder).
    #[serde(default)]
    pub files: Vec<String>,
    /// File → text it must contain.
    #[serde(default)]
    pub contains: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OptionKind {
    Bool,
    Choice,
    Text,
    Number,
    List,
}

/// One option a person chooses when using the recipe.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OptionDef {
    /// Letters, digits and `_`; scripts see it as `YONDER_OPT_<ID>`.
    pub id: String,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub help: Option<String>,
    #[serde(rename = "type")]
    pub kind: OptionKind,
    #[serde(default)]
    pub choices: Option<Choices>,
    #[serde(default)]
    pub default: Option<Default>,
    /// Shown (and passed on) only when this holds.
    #[serde(default)]
    pub show_if: Option<String>,
    /// Folded away under "More options".
    #[serde(default)]
    pub advanced: bool,
    /// A text option that must be filled in.
    #[serde(default)]
    pub required: bool,
    /// A regular expression a text value (or each list item) must match.
    #[serde(default)]
    pub pattern: Option<String>,
}

/// A choice option's choices: a list, or a named list of the machine's platform.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum Choices {
    /// `"platform.targets"`.
    FromPlatform(String),
    List(Vec<Choice>),
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum Choice {
    Plain(String),
    Full(ChoiceDef),
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChoiceDef {
    pub value: String,
    #[serde(default)]
    pub label: Option<String>,
    /// Offered only on these platforms.
    #[serde(default)]
    pub platforms: Option<Vec<Platform>>,
    /// Offered only when the project has a file matching this (glob).
    #[serde(default)]
    pub needs_file: Option<String>,
}

impl Choice {
    pub fn value(&self) -> &str {
        match self {
            Choice::Plain(v) => v,
            Choice::Full(c) => &c.value,
        }
    }

    pub fn label(&self) -> &str {
        match self {
            Choice::Plain(v) => v,
            Choice::Full(c) => c.label.as_deref().unwrap_or(&c.value),
        }
    }
}

/// An option's default: a value, or a rule read from the project's files.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum Default {
    Bool(bool),
    Number(f64),
    Text(String),
    List(Vec<String>),
    Rule(Box<Rule>),
}

/// A default worked out from the project (on this computer; no recipe code runs).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    /// The project has this path (glob).
    #[serde(default)]
    pub if_file: Option<String>,
    /// The project's file contains the text: `{ file = "pubspec.yaml", text = "flutter:" }`.
    #[serde(default)]
    pub if_contains: Option<Contains>,
    /// The value when the test holds (default: true); without a test, the value itself.
    #[serde(default)]
    pub then: Option<toml::Value>,
    /// The first rule or value that applies.
    #[serde(default)]
    pub first_of: Option<Vec<Default>>,
    /// A detector Yonder has built in, such as `flutter-target`.
    #[serde(default)]
    pub detect: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Contains {
    pub file: String,
    pub text: String,
}

/// A tool the machine needs.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Need {
    pub tool: String,
    /// A version, or `{option_id}` / `{project.flutter_version}`.
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default, rename = "if")]
    pub when: Option<String>,
}

/// A saved secret a recipe uses.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SecretNeed {
    #[serde(default, rename = "if")]
    pub when: Option<String>,
    /// Where to get it, for people who haven't saved it yet.
    #[serde(default)]
    pub about: Option<String>,
    /// Hand it to the job as a file at this path (relative to the project) instead of
    /// an environment variable named like the secret.
    #[serde(default)]
    pub file: Option<String>,
}

/// One step of the job.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub name: String,
    /// A command line for the machine's shell.
    #[serde(default)]
    pub run: Option<String>,
    /// A script in the recipe's folder, per platform.
    #[serde(default)]
    pub script: Option<PerPlatform>,
    #[serde(default, rename = "if")]
    pub when: Option<String>,
}

/// A file per platform: one for all, or `{ windows = "a.ps1", unix = "a.sh" }`.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum PerPlatform {
    All(String),
    Each {
        #[serde(default)]
        windows: Option<String>,
        #[serde(default)]
        unix: Option<String>,
        #[serde(default)]
        macos: Option<String>,
        #[serde(default)]
        linux: Option<String>,
    },
}

impl PerPlatform {
    /// The file for `platform`, if there is one.
    pub fn for_platform(&self, platform: Platform) -> Option<&str> {
        match self {
            PerPlatform::All(f) => Some(f),
            PerPlatform::Each {
                windows,
                unix,
                macos,
                linux,
            } => match platform {
                Platform::Windows => windows.as_deref(),
                Platform::Macos => macos.as_deref().or(unix.as_deref()),
                Platform::Linux => linux.as_deref().or(unix.as_deref()),
            },
        }
    }

    pub fn files(&self) -> Vec<&str> {
        match self {
            PerPlatform::All(f) => vec![f],
            PerPlatform::Each {
                windows,
                unix,
                macos,
                linux,
            } => [windows, unix, macos, linux]
                .into_iter()
                .flatten()
                .map(String::as_str)
                .collect(),
        }
    }
}

/// What comes back to the person's computer when the job ends.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Results {
    /// Globs in the project's copy; `{version}` and `{option_id}` are filled in.
    #[serde(default)]
    pub bring_back: Vec<String>,
}

/// Option ids, secret names and tool names: letters, digits, `_` and `-`.
fn plain_id(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= 64
        && text.starts_with(|c: char| c.is_ascii_alphabetic())
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// `publisher/name`: lowercase letters, digits and `-`.
pub fn valid_recipe_id(id: &str) -> bool {
    let part = |p: &str| {
        !p.is_empty()
            && p.len() <= 40
            && p.starts_with(|c: char| c.is_ascii_lowercase())
            && p.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    };
    matches!(id.split_once('/'), Some((publisher, name)) if part(publisher) && part(name))
}

impl RecipeFile {
    /// Reads and checks a `recipe.toml`.
    pub fn parse(text: &str) -> Result<RecipeFile, String> {
        let recipe: RecipeFile = toml::from_str(text).map_err(|e| e.message().to_string())?;
        recipe.check()?;
        Ok(recipe)
    }

    fn check(&self) -> Result<(), String> {
        if !valid_recipe_id(&self.id) {
            return Err(format!(
                "id \"{}\" should be publisher/name in lowercase letters, digits and -",
                self.id
            ));
        }
        if self.name.trim().is_empty() || self.summary.trim().is_empty() {
            return Err("a recipe needs a name and a summary".into());
        }
        if self.platforms.is_empty() {
            return Err("list the platforms it runs on under [platforms]".into());
        }
        if self.steps.is_empty() {
            return Err("a recipe needs at least one step".into());
        }

        let mut ids = BTreeSet::new();
        for option in &self.options {
            if !plain_id(&option.id) || option.id.contains('-') {
                return Err(format!(
                    "option id \"{}\" should be letters, digits and _",
                    option.id
                ));
            }
            if option.id == "platform" || !ids.insert(option.id.as_str()) {
                return Err(format!(
                    "option id \"{}\" is used twice or reserved",
                    option.id
                ));
            }
            match (option.kind, &option.choices) {
                (OptionKind::Choice, None) => {
                    return Err(format!(
                        "option \"{}\" is a choice without choices",
                        option.id
                    ));
                }
                (OptionKind::Choice, Some(Choices::FromPlatform(list))) => {
                    let name = list.strip_prefix("platform.").ok_or_else(|| {
                        format!(
                            "option \"{}\": choices should be a list or \"platform.<list>\"",
                            option.id
                        )
                    })?;
                    for (platform, lists) in &self.platforms {
                        if !lists.contains_key(name) {
                            return Err(format!(
                                "option \"{}\" chooses from platform.{name}, which {} doesn't list",
                                option.id,
                                platform.name()
                            ));
                        }
                    }
                }
                (OptionKind::Choice, Some(Choices::List(list))) if list.is_empty() => {
                    return Err(format!("option \"{}\" has no choices", option.id));
                }
                (OptionKind::Choice, _) => {}
                (_, Some(_)) => {
                    return Err(format!(
                        "option \"{}\" has choices but isn't a choice",
                        option.id
                    ));
                }
                _ => {}
            }
            if let Some(pattern) = &option.pattern {
                regex_lite_check(pattern)
                    .map_err(|e| format!("option \"{}\": pattern {e}", option.id))?;
            }
        }

        // Conditions only read option ids and `platform`.
        let known = |c: &str, what: &str| -> Result<(), String> {
            let condition = Condition::parse(c).map_err(|e| format!("{what}: {e}"))?;
            for name in condition.names() {
                if name != "platform" && !ids.contains(name.as_str()) {
                    return Err(format!("{what}: `{name}` isn't an option"));
                }
            }
            Ok(())
        };
        for option in &self.options {
            if let Some(c) = &option.show_if {
                known(c, &format!("option \"{}\" show_if", option.id))?;
            }
        }
        for need in &self.needs {
            if !plain_id(&need.tool) {
                return Err(format!("\"{}\" isn't a tool name", need.tool));
            }
            if let Some(c) = &need.when {
                known(c, &format!("needs {}", need.tool))?;
            }
        }
        for (name, secret) in &self.secrets {
            if crate::secrets::SecretName::parse(name).is_none() {
                return Err(format!("\"{name}\" isn't a secret name"));
            }
            if let Some(c) = &secret.when {
                known(c, &format!("secret {name}"))?;
            }
            if let Some(path) = &secret.file
                && !crate::workspace::valid_path(path)
            {
                return Err(format!(
                    "secret {name}: \"{path}\" must be a plain path in the project"
                ));
            }
        }
        for step in &self.steps {
            match (&step.run, &step.script) {
                (Some(_), None) | (None, Some(_)) => {}
                _ => {
                    return Err(format!("step \"{}\" needs either run or script", step.name));
                }
            }
            if let Some(script) = &step.script {
                for file in script.files() {
                    if !crate::workspace::valid_path(file) {
                        return Err(format!(
                            "step \"{}\": \"{file}\" must be a file in the recipe",
                            step.name
                        ));
                    }
                }
                for platform in self.platforms.keys() {
                    if step.when.is_none() && script.for_platform(*platform).is_none() {
                        return Err(format!(
                            "step \"{}\" has no script for {}, which the recipe supports",
                            step.name,
                            platform.name()
                        ));
                    }
                }
            }
            if let Some(c) = &step.when {
                known(c, &format!("step \"{}\"", step.name))?;
            }
        }
        for glob in &self.results.bring_back {
            globset::Glob::new(glob).map_err(|e| format!("bring_back \"{glob}\": {e}"))?;
        }
        Ok(())
    }
}

/// Patterns are checked by the agent-independent rules: balanced brackets, no
/// lookaround (kept simple so every Yonder version reads them the same).
fn regex_lite_check(pattern: &str) -> Result<(), String> {
    let mut depth = 0i32;
    for c in pattern.chars() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            _ => {}
        }
        if depth < 0 {
            return Err(format!("`{pattern}` has an unmatched bracket"));
        }
    }
    if depth != 0 {
        return Err(format!("`{pattern}` has an unmatched bracket"));
    }
    if pattern.contains("(?=") || pattern.contains("(?!") || pattern.contains("(?<") {
        return Err(format!(
            "`{pattern}` uses lookaround, which isn't supported"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = r#"
id = "yonder/flutter-release"
name = "Flutter release"
version = "1.0.0"
summary = "Build a release."

[platforms]
windows = { targets = ["windows", "apk"] }
linux = { targets = ["linux", "apk"] }

[fits]
files = ["pubspec.yaml"]

[[options]]
id = "target"
type = "choice"
choices = "platform.targets"

[[options]]
id = "shorebird"
type = "bool"
default = { if_file = "shorebird.yaml" }

[[options]]
id = "package"
type = "choice"
choices = ["folder", { value = "inno", label = "Installer", platforms = ["windows"] }]
show_if = "target == 'windows'"

[[needs]]
tool = "shorebird"
if = "shorebird"

[secrets]
SHOREBIRD_TOKEN = { if = "shorebird" }

[[steps]]
name = "Packages"
run = "flutter pub get"

[[steps]]
name = "Build"
script = { windows = "build.ps1", unix = "build.sh" }

[results]
bring_back = ["dist/**"]
"#;

    #[test]
    fn a_good_recipe_reads() {
        let r = RecipeFile::parse(GOOD).unwrap();
        assert_eq!(r.options.len(), 3);
        assert_eq!(
            r.steps[1]
                .script
                .as_ref()
                .unwrap()
                .for_platform(Platform::Linux),
            Some("build.sh")
        );
        assert!(matches!(r.options[1].default, Some(Default::Rule(_))));
    }

    fn broken(from: &str, to: &str) -> String {
        assert!(GOOD.contains(from), "{from}");
        RecipeFile::parse(&GOOD.replacen(from, to, 1)).unwrap_err()
    }

    #[test]
    fn mistakes_are_caught() {
        assert!(broken("yonder/flutter-release", "Flutter").contains("publisher/name"));
        assert!(
            broken(
                "if = \"shorebird\"\n\n[secrets]",
                "if = \"shorbird\"\n\n[secrets]"
            )
            .contains("isn't an option")
        );
        assert!(
            broken(
                "choices = \"platform.targets\"",
                "choices = \"platform.nope\""
            )
            .contains("platform.nope")
        );
        assert!(broken("id = \"shorebird\"", "id = \"target\"").contains("twice"));
        assert!(broken("run = \"flutter pub get\"", "").contains("either run or script"));
        assert!(broken("unix = \"build.sh\"", "unix = \"../x.sh\"").contains("file in the recipe"));
        assert!(
            broken(
                "windows = \"build.ps1\", unix = \"build.sh\"",
                "windows = \"build.ps1\""
            )
            .contains("no script for linux")
        );
        assert!(
            broken(
                "summary = \"Build a release.\"",
                "summary = \"x\"\nsurprise = 1"
            )
            .contains("surprise")
        );
        assert!(broken("SHOREBIRD_TOKEN", "\"bad name!\"").contains("secret"));
    }

    #[test]
    fn recipe_ids() {
        assert!(valid_recipe_id("yonder/flutter-release"));
        assert!(!valid_recipe_id("flutter-release"));
        assert!(!valid_recipe_id("Yonder/x"));
        assert!(!valid_recipe_id("a/b/c"));
    }
}
