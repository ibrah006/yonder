//! `yonder recipe …` and `yonder run <machine> --recipe`: reusable jobs with their
//! setup. A recipe's options default from the project you're in; `--opt name=value`
//! changes one. The machine is checked for the tools the recipe needs, and `--setup`
//! installs what's missing.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, Result, anyhow, bail};
use clap::Subcommand;
use yonder_core::controller::Controller;
use yonder_core::permissions::Permission;
use yonder_core::recipe::catalog::{self, Catalog, Recipe};
use yonder_core::recipe::condition::Value;
use yonder_core::recipe::format::{OptionKind, Platform};
use yonder_core::recipe::options::{Resolved, resolve};
use yonder_core::recipe::plan::{self, NeededTool, ToolStatus};
use yonder_core::recipe::session;
use yonder_core::recipe::tool::Scope;
use yonder_core::recipe::uses::{Use, Uses};
use yonder_core::store::PairedMachine;

#[derive(Debug, Subcommand)]
pub enum RecipeCmd {
    /// The recipes you can use; ★ marks the ones that fit the project you're in.
    List,
    /// What a recipe does: its platforms, options (with this project's defaults), the
    /// tools it needs and its steps.
    Show {
        recipe: String,
        /// Show options as on this platform: windows, macos or linux (default: windows).
        #[arg(long)]
        platform: Option<String>,
    },
    /// Whether a machine has the tools a recipe needs (only looks; installs nothing).
    Check {
        machine: String,
        /// Default: the one this project saved, or the one that fits it.
        recipe: Option<String>,
        /// An option, as name=value. Repeatable.
        #[arg(long = "opt", value_name = "NAME=VALUE")]
        opts: Vec<String>,
    },
    /// Install what a machine is missing for a recipe. Machine-wide tools need the
    /// Admin permission on the machine.
    Setup {
        machine: String,
        recipe: Option<String>,
        #[arg(long = "opt", value_name = "NAME=VALUE")]
        opts: Vec<String>,
    },
}

pub async fn run(controller: &Controller, what: RecipeCmd) -> Result<ExitCode> {
    match what {
        RecipeCmd::List => list(),
        RecipeCmd::Show { recipe, platform } => show(&recipe, platform.as_deref()),
        RecipeCmd::Check {
            machine,
            recipe,
            opts,
        } => {
            let machine = controller.pick_machine(&machine).await?;
            let ready = Prepared::prepare(recipe.as_deref(), &machine, &opts)?;
            let missing = ready.check(controller, &machine).await?;
            Ok(if missing.is_empty() {
                ExitCode::SUCCESS
            } else {
                eprintln!(
                    "\nInstall them: yonder recipe setup {} {}",
                    machine.name,
                    ready.recipe().file.id
                );
                ExitCode::from(2)
            })
        }
        RecipeCmd::Setup {
            machine,
            recipe,
            opts,
        } => {
            let machine = controller.pick_machine(&machine).await?;
            let ready = Prepared::prepare(recipe.as_deref(), &machine, &opts)?;
            ready.setup(controller, &machine).await?;
            Ok(ExitCode::SUCCESS)
        }
    }
}

/// The project here (the git repository around the current folder), if any.
fn project_root() -> Option<PathBuf> {
    crate::workspace::git_root(&std::env::current_dir().ok()?).ok()
}

fn load_catalog() -> Catalog {
    let catalog = Catalog::load(catalog::home().as_deref(), project_root().as_deref());
    for (place, why) in &catalog.problems {
        eprintln!("[yonder] skipped {place}: {why}");
    }
    catalog
}

fn list() -> Result<ExitCode> {
    let catalog = load_catalog();
    let root = project_root();
    let mut recipes: Vec<&Recipe> = catalog.recipes().collect();
    recipes.sort_by_key(|r| (r.file.category.clone(), r.file.name.clone()));
    if recipes.is_empty() {
        println!("No recipes.");
        return Ok(ExitCode::SUCCESS);
    }
    let mut category = None;
    for r in recipes {
        if category != Some(r.file.category.clone()) {
            category = Some(r.file.category.clone());
            println!("\n{}", r.file.category.as_deref().unwrap_or("Other"));
        }
        let fits = root.as_deref().is_some_and(|root| r.fits(root));
        let platforms: Vec<&str> = r.file.platforms.keys().map(|p| p.name()).collect();
        println!(
            "  {} {:28} {}  [{}{}]",
            if fits { "★" } else { " " },
            r.file.id,
            r.file.summary,
            platforms.join(", "),
            match r.source {
                catalog::Source::BuiltIn => String::new(),
                ref s => format!("; {}", s.label()),
            }
        );
    }
    if root.is_some() {
        println!("\n★ fits this project. Use one: yonder run <machine> --recipe <name>");
    }
    Ok(ExitCode::SUCCESS)
}

fn show(name: &str, platform: Option<&str>) -> Result<ExitCode> {
    let catalog = load_catalog();
    let recipe = find(&catalog, name)?;
    let platform = match platform {
        None => *recipe
            .file
            .platforms
            .keys()
            .next()
            .unwrap_or(&Platform::Windows),
        Some(p) => parse_platform(p)?,
    };
    let root = project_root();
    let resolved = resolve(&recipe.file, platform, root.as_deref(), &BTreeMap::new());
    let f = &recipe.file;
    println!("{} ({}, {})", f.name, f.id, recipe.source.label());
    println!("{}\n", f.summary);
    let platforms: Vec<&str> = f.platforms.keys().map(|p| p.name()).collect();
    println!("Runs on: {}", platforms.join(", "));
    println!(
        "\nOptions (on {}{}):",
        platform.name(),
        if root.is_some() {
            ", for this project"
        } else {
            ""
        }
    );
    for o in &resolved.options {
        let value = match (&o.value, o.kind) {
            (Value::None, _) => "–".to_string(),
            (v, _) => v.to_string().replace('\n', ", "),
        };
        let choices = if o.kind == OptionKind::Choice {
            let names: Vec<&str> = o.choices.iter().map(|(v, _)| v.as_str()).collect();
            format!("  ({})", names.join(" | "))
        } else {
            String::new()
        };
        println!(
            "  {:16} {}{}{}{}",
            o.id,
            value,
            choices,
            if o.hidden {
                "  [not used with these choices]"
            } else {
                ""
            },
            if o.advanced { "  [advanced]" } else { "" }
        );
        if o.label != o.id.replace('_', " ") {
            println!("  {:16} {}", "", o.label);
        }
    }
    println!("\nTools it needs:");
    for need in &f.needs {
        let tool = catalog.tool(&need.tool);
        let scope = match tool.map(|t| t.file.scope) {
            Some(Scope::Machine) => " (machine-wide: Admin permission)",
            _ => "",
        };
        let when = need
            .when
            .as_deref()
            .map(|w| format!("  when {w}"))
            .unwrap_or_default();
        println!(
            "  {}{}{}",
            tool.map(|t| t.file.name.as_str()).unwrap_or(&need.tool),
            scope,
            when
        );
    }
    if !f.secrets.is_empty() {
        println!("\nSecrets it uses:");
        for (name, s) in &f.secrets {
            let when = s
                .when
                .as_deref()
                .map(|w| format!("  when {w}"))
                .unwrap_or_default();
            println!("  {name}{when}");
        }
    }
    println!("\nSteps:");
    for step in &f.steps {
        let when = step
            .when
            .as_deref()
            .map(|w| format!("  when {w}"))
            .unwrap_or_default();
        println!("  {}{when}", step.name);
    }
    if !f.results.bring_back.is_empty() {
        println!("\nBrings back: {}", f.results.bring_back.join(", "));
    }
    Ok(ExitCode::SUCCESS)
}

fn parse_platform(text: &str) -> Result<Platform> {
    match text {
        "windows" | "win" => Ok(Platform::Windows),
        "macos" | "mac" => Ok(Platform::Macos),
        "linux" => Ok(Platform::Linux),
        other => bail!("\"{other}\" isn't a platform (windows, macos, linux)"),
    }
}

fn find<'a>(catalog: &'a Catalog, name: &str) -> Result<&'a Recipe> {
    catalog
        .recipe(name)
        .ok_or_else(|| anyhow!("there's no recipe \"{name}\" (yonder recipe list)"))
}

/// `--opt name=value` items; repeating a name makes a list (one item per line).
fn parse_opts(opts: &[String]) -> Result<BTreeMap<String, String>> {
    let mut given: BTreeMap<String, String> = BTreeMap::new();
    for item in opts {
        let (name, value) = item
            .split_once('=')
            .ok_or_else(|| anyhow!("--opt {item}: give it as name=value"))?;
        given
            .entry(name.trim().to_string())
            .and_modify(|v| {
                v.push('\n');
                v.push_str(value);
            })
            .or_insert_with(|| value.to_string());
    }
    Ok(given)
}

/// A recipe ready to use on one machine for the project here.
pub struct Prepared {
    catalog: Catalog,
    recipe_id: String,
    pub root: Option<PathBuf>,
    pub platform: Platform,
    pub resolved: Resolved,
    pub facts: BTreeMap<String, String>,
}

impl Prepared {
    /// Picks the recipe (`name`, or the one the project saved, or the one that fits it),
    /// and works out its options: saved ones, then `--opt`s, then project defaults.
    pub fn prepare(
        name: Option<&str>,
        machine: &PairedMachine,
        opts: &[String],
    ) -> Result<Prepared> {
        let catalog = load_catalog();
        let root = project_root();
        let saved = match &root {
            Some(root) => Uses::load(root)?,
            None => Uses::default(),
        };
        let recipe = match name {
            Some(name) => find(&catalog, name)?,
            None => {
                if let Some(u) = saved.uses.first() {
                    find(&catalog, &u.recipe)?
                } else {
                    let fitting = root
                        .as_deref()
                        .map(|r| catalog.fitting(r))
                        .unwrap_or_default();
                    match fitting.as_slice() {
                        [one] => *one,
                        [] => {
                            bail!("no recipe fits the project here; name one (yonder recipe list)")
                        }
                        many => {
                            let ids: Vec<&str> = many.iter().map(|r| r.file.id.as_str()).collect();
                            bail!(
                                "several recipes fit this project; name one: {}",
                                ids.join(", ")
                            )
                        }
                    }
                }
            }
        };
        if let Some(root) = root.as_deref().filter(|_| recipe.file.project)
            && let Some(why) = recipe.misfit(root)
        {
            bail!(
                "{} isn't for the project here ({}): {why}",
                recipe.file.name,
                root.display()
            );
        }
        let platform = Platform::from_os(machine.os).context("unknown machine OS")?;
        if !recipe.file.platforms.contains_key(&platform) {
            let names: Vec<&str> = recipe.file.platforms.keys().map(|p| p.name()).collect();
            bail!(
                "{} runs on {}, and {} is {}",
                recipe.file.name,
                names.join(", "),
                machine.name,
                platform.name()
            );
        }
        let mut given = saved
            .find(&recipe.file.id)
            .map(|u| u.options.clone())
            .unwrap_or_default();
        given.extend(parse_opts(opts)?);
        let resolved = resolve(&recipe.file, platform, root.as_deref(), &given);
        if !resolved.is_ok() {
            let problems: Vec<String> = resolved
                .problems
                .iter()
                .map(|(_, p)| format!("  - {p}"))
                .collect();
            bail!("the options don't work:\n{}", problems.join("\n"));
        }
        let facts = root.as_deref().map(plan::project_facts).unwrap_or_default();
        let recipe_id = recipe.file.id.clone();
        Ok(Prepared {
            catalog,
            recipe_id,
            root,
            platform,
            resolved,
            facts,
        })
    }

    pub fn recipe(&self) -> &Recipe {
        self.catalog
            .recipe(&self.recipe_id)
            .expect("loaded with it")
    }

    fn tools(&self) -> Result<Vec<NeededTool<'_>>> {
        plan::needed_tools(
            &self.catalog,
            self.recipe(),
            &self.resolved,
            self.platform,
            &self.facts,
        )
        .map_err(|e| anyhow!(e))
    }

    /// Checks the machine and prints a line per tool; returns the missing ones' ids.
    pub async fn check(
        &self,
        controller: &Controller,
        machine: &PairedMachine,
    ) -> Result<Vec<String>> {
        let tools = self.tools()?;
        if tools.is_empty() {
            return Ok(Vec::new());
        }
        eprintln!(
            "[yonder] checking {} for {}…",
            machine.name,
            self.recipe().file.name
        );
        let statuses =
            session::check(controller, machine, &self.catalog, &tools, self.platform).await?;
        print_statuses(&tools, &statuses);
        Ok(statuses
            .into_iter()
            .filter(|s| !s.present)
            .map(|s| s.id)
            .collect())
    }

    /// Installs what's missing: machine-wide tools as administrator, then the build
    /// account's, then checks again.
    pub async fn setup(&self, controller: &Controller, machine: &PairedMachine) -> Result<()> {
        let missing = self.check(controller, machine).await?;
        if missing.is_empty() {
            eprintln!(
                "\n{} has everything {} needs.",
                machine.name,
                self.recipe().file.name
            );
            return Ok(());
        }
        let tools = self.tools()?;
        let todo: Vec<NeededTool<'_>> = tools
            .into_iter()
            .filter(|t| missing.contains(&t.tool.file.id))
            .collect();
        let (admin, user) = plan::setup_jobs(&self.catalog, &todo, self.platform);
        if admin.is_some() && !machine.permissions.contains(Permission::Admin) {
            let names: Vec<&str> = todo
                .iter()
                .filter(|t| t.tool.file.scope == Scope::Machine)
                .map(|t| t.tool.file.name.as_str())
                .collect();
            bail!(
                "installing {} needs administrator rights, and this device doesn't have the Admin permission on {}.\n\
                 On the machine, as administrator: yonder-agent allow \"{}\" admin\n\
                 Or install them there yourself, then run this again.",
                names.join(", "),
                machine.name,
                controller.name()
            );
        }
        for job in [admin, user].into_iter().flatten() {
            let label = job.label.clone().unwrap_or_default();
            eprintln!("\n[yonder] {label} on {}…", machine.name);
            let started = controller.run(machine, job).await?;
            let code = crate::jobs::follow(controller, machine, &started.meta.id, 0).await?;
            if code != ExitCode::SUCCESS {
                bail!("{label} didn't finish (output above)");
            }
        }
        eprintln!();
        let still = self.check(controller, machine).await?;
        if !still.is_empty() {
            bail!("still missing after setup: {}", still.join(", "));
        }
        eprintln!(
            "\n{} is ready for {}.",
            machine.name,
            self.recipe().file.name
        );
        Ok(())
    }

    /// Fails with what to do when a secret the recipe needs isn't saved on the machine.
    pub async fn check_secrets(
        &self,
        controller: &Controller,
        machine: &PairedMachine,
    ) -> Result<()> {
        let uses = plan::secrets(self.recipe(), &self.resolved).map_err(|e| anyhow!(e))?;
        if uses.is_empty() {
            return Ok(());
        }
        let saved = controller.secrets(machine).await?;
        for u in uses {
            if !saved.iter().any(|s| s.name == u.name) {
                let about = self
                    .recipe()
                    .file
                    .secrets
                    .get(u.name.as_str())
                    .and_then(|s| s.about.clone())
                    .map(|a| format!("\n{a}"))
                    .unwrap_or_default();
                bail!(
                    "{} needs the secret {} on {}.{about}\nSave it: yonder secret set {} {}",
                    self.recipe().file.name,
                    u.name,
                    machine.name,
                    machine.name,
                    u.name
                );
            }
        }
        Ok(())
    }

    /// The job that runs the recipe in `cwd` (the project's copy).
    pub fn run_job(&self, cwd: Option<String>) -> Result<yonder_core::jobs::JobSpec> {
        let tools = self.tools()?;
        plan::run_job(self.recipe(), &self.resolved, &tools, self.platform, cwd)
            .map_err(|e| anyhow!(e))
    }

    pub fn bring_back(&self) -> Vec<String> {
        plan::bring_back(self.recipe(), &self.resolved, &self.facts)
    }

    /// Saves these choices in the project's `.yonder/use.toml`.
    pub fn save(&self, machine: &PairedMachine) -> Result<()> {
        let root = self.root.as_deref().context("not in a project")?;
        Uses::save(
            root,
            Use {
                recipe: self.recipe_id.clone(),
                machine: Some(machine.name.clone()),
                options: self.resolved.chosen(),
            },
        )?;
        eprintln!(
            "[yonder] saved these choices in {} (commit it to share them)",
            yonder_core::recipe::uses::path(root).display()
        );
        Ok(())
    }
}

fn print_statuses(tools: &[NeededTool<'_>], statuses: &[ToolStatus]) {
    for (tool, status) in tools.iter().zip(statuses) {
        let name = match &tool.version {
            Some(v) => format!("{} {v}", tool.tool.file.name),
            None => tool.tool.file.name.clone(),
        };
        if status.present {
            eprintln!("  ✓ {name:32} {}", status.found);
        } else {
            let how = match tool.tool.file.scope {
                Scope::Machine => "missing (installs machine-wide: Admin permission)",
                Scope::User => "missing (installs for the build account)",
            };
            eprintln!("  ✗ {name:32} {how}");
            if !status.found.is_empty() {
                eprintln!("    {:32} {}", "", status.found);
            }
        }
    }
}
