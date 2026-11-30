//! `.yonder/use.toml` in a project: the recipes it uses and the choices made, so the
//! next run is one click (or `yonder run win --recipe`) and the team shares them.
//!
//! ```toml
//! [[use]]
//! recipe = "yonder/flutter-release"
//! machine = "DELLAC"
//! options = { target = "windows", shorebird = "true" }
//! ```

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Uses {
    #[serde(default, rename = "use")]
    pub uses: Vec<Use>,
}

/// One saved use of a recipe.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Use {
    pub recipe: String,
    /// The machine it ran on, by name (optional: any fitting machine).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine: Option<String>,
    #[serde(default)]
    pub options: BTreeMap<String, String>,
}

pub fn path(project: &Path) -> PathBuf {
    project.join(".yonder").join("use.toml")
}

impl Uses {
    /// The project's saved uses (none if it has no `.yonder/use.toml`).
    pub fn load(project: &Path) -> Result<Uses> {
        let file = path(project);
        match std::fs::read_to_string(&file) {
            Ok(text) => toml::from_str(&text).map_err(|e| Error::CorruptFile {
                path: file,
                message: e.message().to_string(),
            }),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Uses::default()),
            Err(e) => Err(Error::io(&file, e)),
        }
    }

    /// The saved use of `recipe` (by id or name), if any.
    pub fn find(&self, recipe: &str) -> Option<&Use> {
        self.uses.iter().find(|u| {
            u.recipe == recipe || u.recipe.split_once('/').is_some_and(|(_, n)| n == recipe)
        })
    }

    /// Saves `entry`, replacing the earlier use of the same recipe.
    pub fn save(project: &Path, entry: Use) -> Result<()> {
        let mut uses = Uses::load(project)?;
        match uses.uses.iter_mut().find(|u| u.recipe == entry.recipe) {
            Some(existing) => *existing = entry,
            None => uses.uses.push(entry),
        }
        let file = path(project);
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir).map_err(|e| Error::io(dir, e))?;
        }
        let text = format!(
            "# Recipes this project uses and the choices made (Yonder). Commit it to share them.\n{}",
            toml::to_string(&uses).expect("uses are always serializable")
        );
        std::fs::write(&file, text).map_err(|e| Error::io(&file, e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_replaces_and_finds() {
        let p = tempfile::tempdir().unwrap();
        assert!(Uses::load(p.path()).unwrap().uses.is_empty());
        let entry = |target: &str| Use {
            recipe: "yonder/flutter-release".into(),
            machine: Some("DELLAC".into()),
            options: BTreeMap::from([("target".into(), target.into())]),
        };
        Uses::save(p.path(), entry("web")).unwrap();
        Uses::save(p.path(), entry("windows")).unwrap();
        let uses = Uses::load(p.path()).unwrap();
        assert_eq!(uses.uses.len(), 1);
        assert_eq!(
            uses.find("flutter-release").unwrap().options["target"],
            "windows"
        );
        let text = std::fs::read_to_string(path(p.path())).unwrap();
        assert!(text.starts_with("# Recipes"), "{text}");
    }
}
