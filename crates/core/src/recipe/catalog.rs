//! Where recipes and tools come from: built into Yonder, the person's own folder
//! (`~/.yonder/recipes`, `~/.yonder/tools`), and the project's (`.yonder/recipes`,
//! `.yonder/tools`). The same id in several places: the project's wins, then the
//! person's, then the built-in one.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use include_dir::{Dir, include_dir};

use super::format::RecipeFile;
use super::tool::ToolFile;

static BUILT_IN_RECIPES: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/../../recipes");
static BUILT_IN_TOOLS: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/../../tools");

/// The person's own recipes and tools: `~/.yonder/recipes`, `~/.yonder/tools`.
pub fn home() -> Option<PathBuf> {
    directories::BaseDirs::new().map(|b| b.home_dir().join(".yonder"))
}

/// Largest file a recipe or tool folder may hold: scripts, not payloads.
const MAX_FILE_BYTES: u64 = 256 * 1024;

/// Where a recipe or tool was found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    BuiltIn,
    /// The person's own folder.
    Mine(PathBuf),
    /// The project's `.yonder` folder.
    Project(PathBuf),
}

impl Source {
    pub fn label(&self) -> &'static str {
        match self {
            Source::BuiltIn => "built in",
            Source::Mine(_) => "yours",
            Source::Project(_) => "this project's",
        }
    }
}

/// A recipe with the files of its folder.
#[derive(Debug, Clone)]
pub struct Recipe {
    pub file: RecipeFile,
    pub source: Source,
    files: BTreeMap<String, String>,
}

/// A tool with the files of its folder.
#[derive(Debug, Clone)]
pub struct Tool {
    pub file: ToolFile,
    pub source: Source,
    files: BTreeMap<String, String>,
}

impl Recipe {
    /// A file from the recipe's folder, such as a step's script.
    pub fn script(&self, name: &str) -> Option<&str> {
        self.files.get(name).map(String::as_str)
    }

    /// Why it doesn't fit the project at `root` ("it has no package.json"), or None
    /// when it does or says nothing about projects.
    pub fn misfit(&self, root: &Path) -> Option<String> {
        let fits = &self.file.fits;
        for f in &fits.files {
            let present = match f.strip_suffix('/') {
                Some(dir) => root.join(dir).is_dir(),
                None if f.contains(['*', '?', '[', '{']) => top_level_match(root, f),
                None => root.join(f).is_file(),
            };
            if !present {
                return Some(format!("it has no {f}"));
            }
        }
        for (file, text) in &fits.contains {
            let has =
                std::fs::read_to_string(root.join(file)).is_ok_and(|c| c.contains(text.as_str()));
            if !has {
                return Some(format!("its {file} doesn't mention {text}"));
            }
        }
        None
    }

    /// Whether it fits the project at `root` (so it's worth suggesting).
    pub fn fits(&self, root: &Path) -> bool {
        let fits = &self.file.fits;
        if fits.files.is_empty() && fits.contains.is_empty() {
            return false;
        }
        fits.files.iter().all(|f| match f.strip_suffix('/') {
            Some(dir) => root.join(dir).is_dir(),
            // A pattern (`*.csproj`, `*.{sln,csproj}`) matches a file at the top.
            None if f.contains(['*', '?', '[', '{']) => top_level_match(root, f),
            None => root.join(f).is_file(),
        }) && fits.contains.iter().all(|(file, text)| {
            std::fs::read_to_string(root.join(file))
                .is_ok_and(|content| content.contains(text.as_str()))
        })
    }
}

impl Tool {
    pub fn script(&self, name: &str) -> Option<&str> {
        self.files.get(name).map(String::as_str)
    }
}

/// Every recipe and tool available here, and what couldn't be read.
#[derive(Debug, Default, Clone)]
pub struct Catalog {
    recipes: BTreeMap<String, Recipe>,
    tools: BTreeMap<String, Tool>,
    /// Helpers every built-in tool script starts with (`tools/shared.ps1`, `shared.sh`).
    shared: BTreeMap<String, String>,
    /// Folders that didn't load: (where, why).
    pub problems: Vec<(String, String)>,
}

impl Catalog {
    /// Only what's built into Yonder.
    pub fn built_in() -> Catalog {
        let mut catalog = Catalog {
            shared: embedded_files(&BUILT_IN_TOOLS),
            ..Catalog::default()
        };
        for dir in BUILT_IN_TOOLS.dirs() {
            catalog.add_tool(
                Source::BuiltIn,
                &dir.path().display().to_string(),
                embedded_files(dir),
            );
        }
        for dir in BUILT_IN_RECIPES.dirs() {
            catalog.add_recipe(
                Source::BuiltIn,
                &dir.path().display().to_string(),
                embedded_files(dir),
            );
        }
        catalog.check_needs();
        catalog
    }

    /// Built in, then the person's `home` folder (`~/.yonder`), then the project's
    /// `.yonder` folder, each overriding the one before.
    pub fn load(home: Option<&Path>, project: Option<&Path>) -> Catalog {
        let mut catalog = Catalog::built_in();
        let places = [
            home.map(|h| (h.to_path_buf(), true)),
            project.map(|p| (p.join(".yonder"), false)),
        ];
        for (base, mine) in places.into_iter().flatten() {
            let source = |dir: &Path| {
                if mine {
                    Source::Mine(dir.to_path_buf())
                } else {
                    Source::Project(dir.to_path_buf())
                }
            };
            for dir in subfolders(&base.join("tools")) {
                match disk_files(&dir) {
                    Ok(files) => catalog.add_tool(source(&dir), &dir.display().to_string(), files),
                    Err(e) => catalog.problems.push((dir.display().to_string(), e)),
                }
            }
            for dir in subfolders(&base.join("recipes")) {
                match disk_files(&dir) {
                    Ok(files) => {
                        catalog.add_recipe(source(&dir), &dir.display().to_string(), files)
                    }
                    Err(e) => catalog.problems.push((dir.display().to_string(), e)),
                }
            }
        }
        catalog.check_needs();
        catalog
    }

    fn add_tool(&mut self, source: Source, place: &str, files: BTreeMap<String, String>) {
        let Some(text) = files.get("tool.toml") else {
            return;
        };
        match ToolFile::parse(text) {
            Ok(file) => match missing_files(
                file.check.files().into_iter().chain(file.install.files()),
                &files,
            ) {
                Some(missing) => self
                    .problems
                    .push((place.into(), format!("no file {missing}"))),
                None => {
                    self.tools.insert(
                        file.id.clone(),
                        Tool {
                            file,
                            source,
                            files,
                        },
                    );
                }
            },
            Err(e) => self.problems.push((place.into(), e)),
        }
    }

    fn add_recipe(&mut self, source: Source, place: &str, files: BTreeMap<String, String>) {
        // Folders without a recipe.toml aren't recipes (e.g. shared scripts).
        let Some(text) = files.get("recipe.toml") else {
            return;
        };
        match RecipeFile::parse(text) {
            Ok(file) => {
                let scripts = file
                    .steps
                    .iter()
                    .filter_map(|s| s.script.as_ref())
                    .flat_map(|s| s.files());
                match missing_files(scripts, &files) {
                    Some(missing) => self
                        .problems
                        .push((place.into(), format!("no file {missing}"))),
                    None => {
                        self.recipes.insert(
                            file.id.clone(),
                            Recipe {
                                file,
                                source,
                                files,
                            },
                        );
                    }
                }
            }
            Err(e) => self.problems.push((place.into(), e)),
        }
    }

    /// Recipes and tools that need tools nobody provides are set aside.
    fn check_needs(&mut self) {
        let tools = self.tools.clone();
        let unknown = |id: &str| !tools.contains_key(id);
        let mut dropped = Vec::new();
        for (id, tool) in &self.tools {
            if let Some(need) = tool.file.needs.iter().find(|n| unknown(n)) {
                dropped.push((
                    id.clone(),
                    format!("tool {id} needs \"{need}\", which isn't a tool here"),
                ));
            }
        }
        for (id, why) in dropped {
            self.tools.remove(&id);
            self.problems.push((id, why));
        }
        let mut dropped = Vec::new();
        for (id, recipe) in &self.recipes {
            if let Some(need) = recipe
                .file
                .needs
                .iter()
                .find(|n| !self.tools.contains_key(&n.tool))
            {
                dropped.push((
                    id.clone(),
                    format!("needs the tool \"{}\", which isn't here", need.tool),
                ));
            }
        }
        for (id, why) in dropped {
            self.recipes.remove(&id);
            self.problems.push((id, why));
        }
    }

    /// All recipes, by id.
    pub fn recipes(&self) -> impl Iterator<Item = &Recipe> {
        self.recipes.values()
    }

    pub fn tools(&self) -> impl Iterator<Item = &Tool> {
        self.tools.values()
    }

    /// A recipe by id (`yonder/flutter-release`) or, when only one has it, by name
    /// (`flutter-release`).
    pub fn recipe(&self, id: &str) -> Option<&Recipe> {
        if let Some(r) = self.recipes.get(id) {
            return Some(r);
        }
        let mut by_name = self
            .recipes
            .values()
            .filter(|r| r.file.id.split_once('/').is_some_and(|(_, n)| n == id));
        match (by_name.next(), by_name.next()) {
            (Some(r), None) => Some(r),
            _ => None,
        }
    }

    pub fn tool(&self, id: &str) -> Option<&Tool> {
        self.tools.get(id)
    }

    /// The helpers tool scripts start with on `platform` (PowerShell on Windows).
    pub fn shared_helpers(&self, platform: super::format::Platform) -> &str {
        let name = if platform == super::format::Platform::Windows {
            "shared.ps1"
        } else {
            "shared.sh"
        };
        self.shared.get(name).map(String::as_str).unwrap_or("")
    }

    /// Recipes that fit the project at `root`.
    pub fn fitting(&self, root: &Path) -> Vec<&Recipe> {
        self.recipes.values().filter(|r| r.fits(root)).collect()
    }
}

/// Whether a file directly in `root` matches the glob `pattern`.
fn top_level_match(root: &Path, pattern: &str) -> bool {
    let Ok(glob) = globset::Glob::new(pattern) else {
        return false;
    };
    let matcher = glob.compile_matcher();
    std::fs::read_dir(root).is_ok_and(|entries| {
        entries
            .flatten()
            .any(|e| e.path().is_file() && matcher.is_match(e.file_name()))
    })
}

fn missing_files<'a>(
    mut wanted: impl Iterator<Item = &'a str>,
    files: &BTreeMap<String, String>,
) -> Option<String> {
    wanted.find(|f| !files.contains_key(*f)).map(str::to_string)
}

fn embedded_files(dir: &Dir<'_>) -> BTreeMap<String, String> {
    dir.files()
        .filter_map(|f| {
            let name = f.path().file_name()?.to_str()?.to_string();
            Some((name, f.contents_utf8()?.to_string()))
        })
        .collect()
}

fn subfolders(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut dirs: Vec<PathBuf> = entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.path())
        .collect();
    dirs.sort();
    dirs
}

/// The text files directly in `dir` (scripts and the toml); links and big files are
/// refused, since a recipe's files run on machines.
fn disk_files(dir: &Path) -> Result<BTreeMap<String, String>, String> {
    let mut files = BTreeMap::new();
    let entries = std::fs::read_dir(dir).map_err(|e| e.to_string())?;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let meta = std::fs::symlink_metadata(entry.path()).map_err(|e| e.to_string())?;
        if meta.file_type().is_symlink() {
            return Err(format!("{name} is a link; recipes hold plain files"));
        }
        if !meta.is_file() {
            continue;
        }
        if meta.len() > MAX_FILE_BYTES {
            return Err(format!(
                "{name} is larger than {} KB",
                MAX_FILE_BYTES / 1024
            ));
        }
        let text =
            std::fs::read_to_string(entry.path()).map_err(|_| format!("{name} isn't text"))?;
        files.insert(name, text);
    }
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOOL: &str = r#"
id = "hello"
name = "Hello"
about = "Says hello"
scope = "user"
check = { windows = "check.ps1" }
install = { windows = "install.ps1" }
"#;

    const RECIPE: &str = r#"
id = "me/greet"
name = "Greet"
version = "1.0.0"
summary = "Greets"
[platforms]
windows = {}
[fits]
files = ["greet.txt"]
[[needs]]
tool = "hello"
[[steps]]
name = "Greet"
script = "greet.ps1"
"#;

    fn write(dir: &Path, files: &[(&str, &str)]) {
        std::fs::create_dir_all(dir).unwrap();
        for (name, text) in files {
            std::fs::write(dir.join(name), text).unwrap();
        }
    }

    #[test]
    fn loads_mine_and_the_projects_with_the_project_winning() {
        let home = tempfile::tempdir().unwrap();
        let project = tempfile::tempdir().unwrap();
        write(
            &home.path().join("tools/hello"),
            &[("tool.toml", TOOL), ("check.ps1", ""), ("install.ps1", "")],
        );
        write(
            &home.path().join("recipes/greet"),
            &[("recipe.toml", RECIPE), ("greet.ps1", "mine")],
        );
        let catalog = Catalog::load(Some(home.path()), Some(project.path()));
        assert!(catalog.problems.is_empty(), "{:?}", catalog.problems);
        assert_eq!(
            catalog.recipe("greet").unwrap().script("greet.ps1"),
            Some("mine")
        );

        write(
            &project.path().join(".yonder/recipes/greet"),
            &[("recipe.toml", RECIPE), ("greet.ps1", "project's")],
        );
        let catalog = Catalog::load(Some(home.path()), Some(project.path()));
        let recipe = catalog.recipe("me/greet").unwrap();
        assert_eq!(recipe.script("greet.ps1"), Some("project's"));
        assert!(matches!(recipe.source, Source::Project(_)));

        assert!(catalog.fitting(project.path()).is_empty());
        std::fs::write(project.path().join("greet.txt"), "").unwrap();
        assert_eq!(catalog.fitting(project.path()).len(), 1);
    }

    #[test]
    fn broken_folders_are_reported_not_loaded() {
        let home = tempfile::tempdir().unwrap();
        // Needs a tool nobody has, and a script that isn't there.
        write(
            &home.path().join("recipes/greet"),
            &[("recipe.toml", RECIPE)],
        );
        write(
            &home.path().join("recipes/nonsense"),
            &[("recipe.toml", "id = 1")],
        );
        write(
            &home.path().join("recipes/notes"),
            &[("README.md", "not a recipe")],
        );
        let catalog = Catalog::load(Some(home.path()), None);
        assert!(catalog.recipe("greet").is_none());
        assert_eq!(catalog.problems.len(), 2, "{:?}", catalog.problems);
    }

    #[cfg(unix)]
    #[test]
    fn links_are_refused() {
        let home = tempfile::tempdir().unwrap();
        let dir = home.path().join("recipes/greet");
        write(&dir, &[("recipe.toml", RECIPE)]);
        std::os::unix::fs::symlink("/etc/hosts", dir.join("greet.ps1")).unwrap();
        let catalog = Catalog::load(Some(home.path()), None);
        assert!(catalog.problems.iter().any(|(_, why)| why.contains("link")));
    }

    #[test]
    fn built_in_recipes_and_tools_all_load() {
        let catalog = Catalog::built_in();
        assert!(catalog.problems.is_empty(), "{:?}", catalog.problems);
        // Every built-in folder with a recipe.toml or tool.toml loaded.
        let recipes = BUILT_IN_RECIPES
            .dirs()
            .filter(|d| d.get_file(d.path().join("recipe.toml")).is_some())
            .count();
        assert_eq!(catalog.recipes().count(), recipes);
        let tools = BUILT_IN_TOOLS
            .dirs()
            .filter(|d| d.get_file(d.path().join("tool.toml")).is_some())
            .count();
        assert_eq!(catalog.tools().count(), tools);
        for tool in [
            "git",
            "fvm",
            "flutter",
            "shorebird",
            "visual-studio-cpp",
            "inno-setup",
        ] {
            assert!(catalog.tool(tool).is_some(), "{tool}");
        }
        assert!(
            catalog
                .shared_helpers(super::super::format::Platform::Windows)
                .contains("function Found")
        );
    }
}
