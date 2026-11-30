//! `tool.toml`: a tool machines may need (Git, fvm, Flutter, Shorebird, Inno Setup…),
//! with a check and an install per platform. Recipes list the tools they need; setup
//! installs only the ones a machine is missing.
//!
//! Scripts get `YONDER_TOOL_VERSION` when a recipe asks for a version. A check prints
//! what it found and exits 0 when the tool (at that version) is there, 1 when not.
//! An install must be safe to run again.

use serde::Deserialize;

use super::format::{PerPlatform, Platform};

/// Who a tool is installed for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Scope {
    /// The build account that jobs run as: no administrator rights needed.
    User,
    /// Every account, or a system setting: needs the Admin permission.
    Machine,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToolFile {
    /// Lowercase letters, digits and `-`.
    pub id: String,
    pub name: String,
    pub about: String,
    pub scope: Scope,
    /// Whether recipes can ask for a version (Flutter, Node, Python).
    #[serde(default)]
    pub versions: bool,
    /// Tools to install first.
    #[serde(default)]
    pub needs: Vec<String>,
    pub check: PerPlatform,
    pub install: PerPlatform,
}

/// Tool ids: lowercase letters, digits and `-`.
pub fn valid_tool_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 40
        && id.starts_with(|c: char| c.is_ascii_lowercase())
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

impl ToolFile {
    pub fn parse(text: &str) -> Result<ToolFile, String> {
        let tool: ToolFile = toml::from_str(text).map_err(|e| e.message().to_string())?;
        if !valid_tool_id(&tool.id) {
            return Err(format!(
                "tool id \"{}\" should be lowercase letters, digits and -",
                tool.id
            ));
        }
        for id in &tool.needs {
            if !valid_tool_id(id) || id == &tool.id {
                return Err(format!("tool {}: \"{id}\" can't be one it needs", tool.id));
            }
        }
        for file in tool.check.files().into_iter().chain(tool.install.files()) {
            if !crate::workspace::valid_path(file) {
                return Err(format!(
                    "tool {}: \"{file}\" must be a file in the tool's folder",
                    tool.id
                ));
            }
        }
        if tool.platforms().is_empty() {
            return Err(format!(
                "tool {} has no check and install for any platform",
                tool.id
            ));
        }
        Ok(tool)
    }

    /// Platforms with both a check and an install.
    pub fn platforms(&self) -> Vec<Platform> {
        [Platform::Windows, Platform::Macos, Platform::Linux]
            .into_iter()
            .filter(|p| {
                self.check.for_platform(*p).is_some() && self.install.for_platform(*p).is_some()
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = r#"
id = "shorebird"
name = "Shorebird"
about = "Code push for Flutter apps"
scope = "user"
needs = ["git"]
check = { windows = "check.ps1", unix = "check.sh" }
install = { windows = "install.ps1" }
"#;

    #[test]
    fn reads_a_tool() {
        let tool = ToolFile::parse(GOOD).unwrap();
        assert_eq!(tool.scope, Scope::User);
        // Linux has a check but no install: not a platform it supports.
        assert_eq!(tool.platforms(), [Platform::Windows]);
    }

    #[test]
    fn mistakes_are_caught() {
        let broken =
            |from: &str, to: &str| ToolFile::parse(&GOOD.replacen(from, to, 1)).unwrap_err();
        assert!(broken("id = \"shorebird\"", "id = \"Shore bird\"").contains("tool id"));
        assert!(broken("needs = [\"git\"]", "needs = [\"shorebird\"]").contains("can't be"));
        assert!(broken("\"install.ps1\"", "\"../x.ps1\"").contains("tool's folder"));
        assert!(
            broken(
                "check = { windows = \"check.ps1\", unix = \"check.sh\" }",
                "check = { macos = \"c.sh\" }"
            )
            .contains("no check and install")
        );
        assert!(broken("scope = \"user\"", "scope = \"root\"").contains("root"));
    }
}
