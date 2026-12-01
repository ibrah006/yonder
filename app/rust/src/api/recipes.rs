//! Recipes for the app: list them, work out a recipe's options for a project and
//! machine, check and set up the machine, and run it (sending the project first and
//! bringing results back when it ends).

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use anyhow::{anyhow, bail, Context, Result};
use yonder_core::recipe::catalog::{self, Catalog};
use yonder_core::recipe::condition::Value;
use yonder_core::recipe::format::{OptionKind, Platform};
use yonder_core::recipe::options::{resolve, Resolved};
use yonder_core::recipe::plan;
use yonder_core::recipe::session;
use yonder_core::recipe::tool::Scope;
use yonder_core::recipe::uses::{Use, Uses};
use yonder_core::store::PairedMachine;
use yonder_core::workspace::{LocalProject, WorkspaceId};

use super::yonder::{on_runtime_pub, Job, YonderApp};

/// A recipe in the list.
#[derive(Debug, Clone)]
pub struct RecipeSummary {
    pub id: String,
    pub name: String,
    pub summary: String,
    pub category: String,
    /// `windows`, `macos`, `linux`.
    pub platforms: Vec<String>,
    /// Fits the project given.
    pub fits: bool,
    /// built in, yours, this project's.
    pub source: String,
    /// The project saved choices for it.
    pub saved: bool,
    /// Runs in a project's copy (false: on the machine itself, like a model server).
    pub uses_project: bool,
}

/// One option on the form.
#[derive(Debug, Clone)]
pub struct OptionField {
    pub id: String,
    pub label: String,
    pub help: Option<String>,
    /// bool, choice, text, number, list.
    pub kind: String,
    pub choice_values: Vec<String>,
    pub choice_labels: Vec<String>,
    /// As text: `true`/`false`, a choice's value, list items one per line.
    pub value: String,
    pub advanced: bool,
    pub required: bool,
    pub hidden: bool,
    pub problem: Option<String>,
}

/// A recipe's form for one project and machine.
#[derive(Debug, Clone)]
pub struct RecipeForm {
    pub id: String,
    pub name: String,
    pub summary: String,
    pub options: Vec<OptionField>,
    /// Problems not tied to one option.
    pub problems: Vec<String>,
    pub secrets: Vec<String>,
    pub bring_back: Vec<String>,
    pub steps: Vec<String>,
}

/// What a machine has of one tool.
#[derive(Debug, Clone)]
pub struct ToolCheck {
    pub id: String,
    pub name: String,
    pub about: String,
    pub version: Option<String>,
    pub present: bool,
    pub found: String,
    /// Installs for every account (needs the Admin permission).
    pub machine_wide: bool,
}

fn platform_of(os: &str) -> Result<Platform> {
    match os {
        "win" | "windows" => Ok(Platform::Windows),
        "mac" | "macos" => Ok(Platform::Macos),
        "linux" => Ok(Platform::Linux),
        other => bail!("unknown platform {other}"),
    }
}

fn project_root(project: &Option<String>) -> Option<PathBuf> {
    let dir = PathBuf::from(project.as_ref()?.trim());
    let dir = dir.canonicalize().ok()?;
    dir.ancestors().find(|d| d.join(".git").exists()).map(Path::to_path_buf)
}

fn load(project: &Option<String>) -> (Catalog, Option<PathBuf>) {
    let root = project_root(project);
    (Catalog::load(catalog::home().as_deref(), root.as_deref()), root)
}

/// Recipes here, those fitting `project` (a folder on this Mac) first.
#[flutter_rust_bridge::frb(sync)]
pub fn recipe_list(project: Option<String>) -> Vec<RecipeSummary> {
    let (catalog, root) = load(&project);
    let saved = root.as_deref().and_then(|r| Uses::load(r).ok()).unwrap_or_default();
    let mut list: Vec<RecipeSummary> = catalog
        .recipes()
        .map(|r| RecipeSummary {
            id: r.file.id.clone(),
            name: r.file.name.clone(),
            summary: r.file.summary.clone(),
            category: r.file.category.clone().unwrap_or_else(|| "Other".into()),
            platforms: r.file.platforms.keys().map(|p| p.name().to_string()).collect(),
            fits: root.as_deref().is_some_and(|root| r.fits(root)),
            source: r.source.label().to_string(),
            saved: saved.find(&r.file.id).is_some(),
            uses_project: r.file.project,
        })
        .collect();
    list.sort_by(|a, b| (!a.fits, &a.category, &a.name).cmp(&(!b.fits, &b.category, &b.name)));
    list
}

/// Choices this project saved for a recipe (empty if none).
#[flutter_rust_bridge::frb(sync)]
pub fn recipe_saved(recipe: String, project: Option<String>) -> HashMap<String, String> {
    project_root(&project)
        .and_then(|r| Uses::load(&r).ok())
        .and_then(|u| u.find(&recipe).map(|u| u.options.clone().into_iter().collect()))
        .unwrap_or_default()
}

fn resolved(
    catalog: &Catalog,
    recipe: &str,
    os: &str,
    root: Option<&Path>,
    given: &HashMap<String, String>,
) -> Result<(String, Platform, Resolved)> {
    let r = catalog.recipe(recipe).ok_or_else(|| anyhow!("no recipe {recipe}"))?;
    let platform = platform_of(os)?;
    if !r.file.platforms.contains_key(&platform) {
        bail!("{} doesn't run on {}", r.file.name, platform.name());
    }
    let given: BTreeMap<String, String> = given.clone().into_iter().collect();
    Ok((r.file.id.clone(), platform, resolve(&r.file, platform, root, &given)))
}

/// The form for `recipe` on a machine of `os`, for `project`, with `given` values.
#[flutter_rust_bridge::frb(sync)]
pub fn recipe_form(
    recipe: String,
    os: String,
    project: Option<String>,
    given: HashMap<String, String>,
) -> Result<RecipeForm> {
    let (catalog, root) = load(&project);
    let (id, _, resolved) = resolved(&catalog, &recipe, &os, root.as_deref(), &given)?;
    let r = catalog.recipe(&id).expect("found");
    let facts = root.as_deref().map(plan::project_facts).unwrap_or_default();
    let options = resolved
        .options
        .iter()
        .map(|o| OptionField {
            id: o.id.clone(),
            label: o.label.clone(),
            help: o.help.clone(),
            kind: match o.kind {
                OptionKind::Bool => "bool",
                OptionKind::Choice => "choice",
                OptionKind::Text => "text",
                OptionKind::Number => "number",
                OptionKind::List => "list",
            }
            .into(),
            choice_values: o.choices.iter().map(|(v, _)| v.clone()).collect(),
            choice_labels: o.choices.iter().map(|(_, l)| l.clone()).collect(),
            value: match &o.value {
                Value::List(items) => items.iter().map(ToString::to_string).collect::<Vec<_>>().join("\n"),
                v => v.to_string(),
            },
            advanced: o.advanced,
            required: o.required,
            hidden: o.hidden,
            problem: resolved.problems.iter().find(|(id, _)| id == &o.id).map(|(_, p)| p.clone()),
        })
        .collect();
    let mut problems: Vec<String> = resolved
        .problems
        .iter()
        .filter(|(id, _)| !r.file.options.iter().any(|o| &o.id == id))
        .map(|(_, p)| p.clone())
        .collect();
    // A project this recipe isn't for (Node build & test on a Flutter app).
    if let (Some(root), true) = (root.as_deref(), r.file.project) {
        if let Some(why) = r.misfit(root) {
            let name = root.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            problems.insert(0, format!("{} isn't for {name}: {why}.", r.file.name));
        }
    }
    Ok(RecipeForm {
        id: r.file.id.clone(),
        name: r.file.name.clone(),
        summary: r.file.summary.clone(),
        options,
        problems,
        secrets: plan::secrets(r, &resolved)
            .unwrap_or_default()
            .into_iter()
            .map(|s| s.name.as_str().to_string())
            .collect(),
        bring_back: plan::bring_back(r, &resolved, &facts),
        steps: r.file.steps.iter().map(|s| s.name.clone()).collect(),
    })
}

impl YonderApp {
    /// What `machine` has of the tools the recipe needs with these choices.
    pub async fn recipe_check(
        &self,
        machine_id: String,
        recipe: String,
        project: Option<String>,
        given: HashMap<String, String>,
    ) -> Result<Vec<ToolCheck>> {
        let (c, m) = (self.controller(), self.machine(&machine_id)?);
        on_runtime_pub(async move {
            let (catalog, root) = load(&project);
            let os = m.os.short_name().to_string();
            let (id, platform, resolved) = resolved(&catalog, &recipe, &os, root.as_deref(), &given)?;
            let r = catalog.recipe(&id).expect("found");
            let facts = root.as_deref().map(plan::project_facts).unwrap_or_default();
            let tools = plan::needed_tools(&catalog, r, &resolved, platform, &facts).map_err(|e| anyhow!(e))?;
            let statuses = session::check(&c, &m, &catalog, &tools, platform).await?;
            Ok(tools
                .iter()
                .zip(statuses)
                .map(|(t, s)| ToolCheck {
                    id: t.tool.file.id.clone(),
                    name: t.tool.file.name.clone(),
                    about: t.tool.file.about.clone(),
                    version: t.version.clone(),
                    present: s.present,
                    found: s.found,
                    machine_wide: t.tool.file.scope == Scope::Machine,
                })
                .collect())
        })
        .await
    }

    /// Installs what's missing: machine-wide tools as administrator (needs the Admin
    /// permission), then the build account's. Waits; returns the setup output.
    pub async fn recipe_setup(
        &self,
        machine_id: String,
        recipe: String,
        project: Option<String>,
        given: HashMap<String, String>,
        missing: Vec<String>,
    ) -> Result<String> {
        let (c, m) = (self.controller(), self.machine(&machine_id)?);
        on_runtime_pub(async move {
            let (catalog, root) = load(&project);
            let os = m.os.short_name().to_string();
            let (id, platform, resolved) = resolved(&catalog, &recipe, &os, root.as_deref(), &given)?;
            let r = catalog.recipe(&id).expect("found");
            let facts = root.as_deref().map(plan::project_facts).unwrap_or_default();
            let tools = plan::needed_tools(&catalog, r, &resolved, platform, &facts).map_err(|e| anyhow!(e))?;
            let todo: Vec<_> = tools.into_iter().filter(|t| missing.contains(&t.tool.file.id)).collect();
            let (admin, user) = plan::setup_jobs(&catalog, &todo, platform);
            // The machine decides whether this device may run administrator jobs (the
            // permissions saved here date from pairing) and says how to allow it.
            let mut log = String::new();
            for spec in [admin, user].into_iter().flatten() {
                let label = spec.label.clone().unwrap_or_default();
                let (job, out) = session::run_and_collect(&c, &m, spec).await?;
                log.push_str(&out);
                if job.status.exit_code != Some(0) {
                    bail!("{label} didn't finish:\n{}", tail(&log, 30));
                }
            }
            Ok(log)
        })
        .await
    }

    /// Sends the project, runs the recipe, and (in the background) brings its results
    /// back into the project when it succeeds. With `save`, keeps the choices in the
    /// project's .yonder/use.toml.
    pub async fn recipe_run(
        &self,
        machine_id: String,
        recipe: String,
        project: Option<String>,
        given: HashMap<String, String>,
        save: bool,
    ) -> Result<Job> {
        let (c, m) = (self.controller(), self.machine(&machine_id)?);
        on_runtime_pub(async move {
            let (catalog, root) = load(&project);
            let os = m.os.short_name().to_string();
            let (id, platform, resolved) = resolved(&catalog, &recipe, &os, root.as_deref(), &given)?;
            if !resolved.is_ok() {
                let p: Vec<&str> = resolved.problems.iter().map(|(_, p)| p.as_str()).collect();
                bail!("{}", p.join("; "));
            }
            let r = catalog.recipe(&id).expect("found");
            let facts = root.as_deref().map(plan::project_facts).unwrap_or_default();
            let tools = plan::needed_tools(&catalog, r, &resolved, platform, &facts).map_err(|e| anyhow!(e))?;

            let uses = plan::secrets(r, &resolved).map_err(|e| anyhow!(e))?;
            if !uses.is_empty() {
                let saved = c.secrets(&m).await?;
                if let Some(u) = uses.iter().find(|u| !saved.iter().any(|s| s.name == u.name)) {
                    let about = r.file.secrets.get(u.name.as_str()).and_then(|s| s.about.clone()).unwrap_or_default();
                    bail!("{} needs the secret {} on {}. {about} Save it under Footprint ▸ Secrets, or: yonder secret set {} {}", r.file.name, u.name, m.name, m.name, u.name);
                }
            }

            let mut synced = None;
            let cwd = match root.as_ref().filter(|_| r.file.project) {
                Some(root) => {
                    let chosen = PathBuf::from(project.clone().unwrap_or_default()).canonicalize().unwrap_or(root.clone());
                    let local = {
                        let root = root.clone();
                        tokio::task::spawn_blocking(move || LocalProject::scan(&root)).await.context("reading the project stopped")??
                    };
                    let ws = WorkspaceId::for_project(&local.root, &c.id());
                    // A slow machine can outlast a request; what arrived is kept, so
                    // trying again carries on.
                    let mut attempt = 0u64;
                    let result = loop {
                        match c.sync(&m, &ws, &local, |_, _| {}).await {
                            Ok(r) => break r,
                            Err(e) if attempt < 4 => {
                                attempt += 1;
                                let _ = e;
                                tokio::time::sleep(std::time::Duration::from_secs(3 * attempt)).await;
                            }
                            Err(e) => return Err(e.into()),
                        }
                    };
                    let sep = if platform == Platform::Windows { "\\" } else { "/" };
                    let mut cwd = result.path.clone();
                    for part in chosen.strip_prefix(root).unwrap_or(Path::new("")).components() {
                        cwd.push_str(sep);
                        cwd.push_str(&part.as_os_str().to_string_lossy());
                    }
                    synced = Some((ws, root.clone()));
                    Some(cwd)
                }
                None => None,
            };
            let spec = plan::run_job(r, &resolved, &tools, platform, cwd).map_err(|e| anyhow!(e))?;
            let info = c.run(&m, spec).await?;
            if let (true, Some(root)) = (save, &root) {
                Uses::save(root, Use { recipe: id.clone(), machine: Some(m.name.clone()), options: resolved.chosen() })?;
            }

            // Results come back when the job succeeds.
            let results = plan::bring_back(r, &resolved, &facts);
            if let (Some((ws, root)), false) = (synced, results.is_empty()) {
                let (c, m, job_id) = (c.clone(), m.clone(), info.meta.id.clone());
                tokio::spawn(async move {
                    if let Ok((job, _)) = wait(&c, &m, &job_id).await {
                        if job.status.exit_code == Some(0) {
                            // Big results can outlast a connection: try again (files
                            // already here are skipped).
                            for attempt in 1..=5u64 {
                                if c.pull(&m, &ws, &results, &root).await.is_ok() {
                                    break;
                                }
                                tokio::time::sleep(std::time::Duration::from_secs(3 * attempt)).await;
                            }
                        }
                    }
                });
            }
            Ok(super::yonder::job_pub(info))
        })
        .await
    }

    /// Recipes a job left results for are pulled by recipe_run; this pulls again by hand.
    pub fn recipe_home(&self) -> Option<String> {
        catalog::home().map(|p| p.display().to_string())
    }
}

/// Waits for a job to finish (following its log, discarding it).
async fn wait(
    c: &yonder_core::controller::Controller,
    m: &PairedMachine,
    id: &yonder_core::jobs::JobId,
) -> Result<(yonder_core::jobs::JobInfo, ())> {
    for _ in 0..20 {
        match c.logs(m, id, u64::MAX / 2, true, |_, _| {}).await {
            Ok(job) => return Ok((job, ())),
            Err(yonder_core::Error::Remote(e)) => return Err(anyhow!(e.to_string())),
            Err(_) => tokio::time::sleep(std::time::Duration::from_secs(5)).await,
        }
    }
    bail!("lost the job")
}

fn tail(text: &str, lines: usize) -> String {
    let all: Vec<&str> = text.lines().collect();
    all[all.len().saturating_sub(lines)..].join("\n")
}
