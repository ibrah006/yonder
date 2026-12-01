//! `yonder run`, `attach`, `logs`, `jobs`: running work and watching it.

use std::io::Write;
use std::process::ExitCode;
use std::time::Duration;

use anyhow::{Result, bail};
use yonder_core::controller::Controller;
use yonder_core::credentials::{GitCredential, GitCredentialRequest};
use yonder_core::jobs::{JobId, JobInfo, JobProgram, JobSpec, JobState};
use yonder_core::secrets::{SecretName, SecretTarget, SecretUse};
use yonder_core::store::{PairedMachine, format_datetime_ms};

#[derive(Debug, clap::Args)]
pub struct RunArgs {
    /// Machine name, the start of its id, or `win` / `mac` / `linux` / `any`.
    pub machine: String,
    /// Start the job and return without showing its output.
    #[arg(short, long)]
    pub detach: bool,
    /// Working folder on the machine.
    #[arg(long)]
    pub cwd: Option<String>,
    /// Environment variable for the job, as NAME=value. Repeatable.
    #[arg(short, long, value_name = "NAME=VALUE")]
    pub env: Vec<String>,
    /// Short name shown in job lists.
    #[arg(long)]
    pub label: Option<String>,
    /// Run the program directly instead of through the machine's shell.
    #[arg(long)]
    pub exec: bool,
    /// Copy the git project you're in to the machine first (only changes are sent) and
    /// run there, in the folder matching this one.
    #[arg(short, long)]
    pub sync: bool,
    /// After the job succeeds, copy files matching this pattern (relative to the project,
    /// such as `build/windows/**`) back here. Implies --sync. Repeatable.
    #[arg(long, value_name = "PATTERN")]
    pub pull: Vec<String>,
    /// Give the job one of your saved secrets (`yonder secret set`) as an environment
    /// variable: NAME, or NAME=VARIABLE. Repeatable.
    #[arg(long, value_name = "NAME[=VAR]")]
    pub secret: Vec<String>,
    /// Give the job a saved secret as a file in its folder: NAME, or NAME=PATH. The file
    /// is deleted when the job ends. Repeatable.
    #[arg(long, value_name = "NAME[=PATH]")]
    pub secret_file: Vec<String>,
    /// Lend the job your git logins while you follow it: when git on the machine needs
    /// one, it's taken from this computer's git (keychain) and nothing is saved there.
    #[arg(long)]
    pub borrow_git: bool,
    /// Run with administrator rights instead of as the build account. Needs the admin
    /// permission, which the machine's owner grants: `yonder-agent allow <device> admin`.
    #[arg(long)]
    pub admin: bool,
    /// Run a recipe instead of a command (`yonder recipe list`): its options default from
    /// the project, the project is sent first, and its results come back. Without a
    /// name: the one this project saved, or the one that fits it.
    #[arg(long, value_name = "NAME", num_args = 0..=1, default_missing_value = "")]
    pub recipe: Option<String>,
    /// A recipe option, as name=value (repeat a name for a list). Repeatable.
    #[arg(long = "opt", value_name = "NAME=VALUE", requires = "recipe")]
    pub opts: Vec<String>,
    /// Install what the machine is missing for the recipe first.
    #[arg(long, requires = "recipe")]
    pub setup: bool,
    /// Save the recipe and these choices in the project's .yonder/use.toml.
    #[arg(long, requires = "recipe")]
    pub save: bool,
    /// The command, after `--`.
    #[arg(last = true, required_unless_present = "recipe", num_args = 1..)]
    pub command: Vec<String>,
}

impl RunArgs {
    pub fn spec(&self) -> Result<JobSpec> {
        let program = if self.exec {
            JobProgram::Exec {
                program: self.command[0].clone(),
                args: self.command[1..].to_vec(),
            }
        } else {
            // Like ssh: the words become one line for the machine's shell.
            JobProgram::Shell(self.command.join(" "))
        };
        let env = self
            .env
            .iter()
            .map(|pair| match pair.split_once('=') {
                Some((name, value)) if !name.is_empty() => {
                    Ok((name.to_string(), value.to_string()))
                }
                _ => bail!("--env needs NAME=value, got \"{pair}\""),
            })
            .collect::<Result<_>>()?;
        let mut secrets = Vec::new();
        for (list, as_file) in [(&self.secret, false), (&self.secret_file, true)] {
            for item in list {
                secrets.push(secret_use(item, as_file)?);
            }
        }
        Ok(JobSpec {
            program,
            cwd: self.cwd.clone(),
            env,
            label: self.label.clone(),
            secrets,
            borrow_git: self.borrow_git,
            git_hosts: if self.borrow_git {
                git_hosts()?
            } else {
                Vec::new()
            },
            admin: self.admin,
        })
    }
}

/// The https remotes of the project here: the only hosts a job may borrow logins for.
fn git_hosts() -> Result<Vec<String>> {
    let here = std::env::current_dir()?;
    let root = crate::workspace::git_root(&here).map_err(|_| {
        anyhow::anyhow!(
            "--borrow-git lends logins for the project's remotes; run it inside the project"
        )
    })?;
    let hosts = yonder_core::credentials::remote_hosts(&root);
    if hosts.is_empty() {
        bail!("--borrow-git: the project has no https remotes to lend logins for");
    }
    Ok(hosts)
}

/// `NAME` or `NAME=TARGET` from --secret / --secret-file.
fn secret_use(item: &str, as_file: bool) -> Result<SecretUse> {
    let (name, target) = item.split_once('=').unwrap_or((item, item));
    let Some(name) = SecretName::parse(name) else {
        bail!("\"{name}\" isn't a secret name (letters, digits, _ - . up to 64)");
    };
    let target = if as_file {
        SecretTarget::File(target.replace('\\', "/"))
    } else {
        SecretTarget::Env(target.to_string())
    };
    if let Err(message) = target.check() {
        bail!(message);
    }
    Ok(SecretUse { name, target })
}

pub async fn run(controller: &Controller, args: RunArgs) -> Result<ExitCode> {
    if let Some(name) = &args.recipe {
        return run_recipe(controller, &args, name).await;
    }
    let mut spec = args.spec()?;
    let machine = controller.pick_machine(&args.machine).await?;
    let synced = if args.sync || !args.pull.is_empty() {
        let synced = crate::workspace::sync_here(controller, &machine).await?;
        if spec.cwd.is_none() {
            spec.cwd = Some(synced.remote_cwd(&machine)?);
        }
        Some(synced)
    } else {
        None
    };
    let job = controller.run(&machine, spec).await?;
    let id = job.meta.id.clone();
    if args.detach {
        if !args.pull.is_empty() {
            eprintln!(
                "[yonder] outputs aren't pulled with --detach; fetch them later with `yonder pull {} <pattern>`",
                machine.name
            );
        }
        println!("{id}");
        eprintln!(
            "Started on {}. Follow it with `yonder attach {} {id}`.",
            machine.name, machine.name
        );
        return Ok(ExitCode::SUCCESS);
    }
    if job.status.state == JobState::Queued {
        eprintln!(
            "[yonder] queued on {}; waiting for a free slot…",
            machine.name
        );
    } else {
        eprintln!("[yonder] running on {} as job {id}", machine.name);
    }
    let code = follow(controller, &machine, &id, 0).await?;
    if let Some(synced) = synced
        && !args.pull.is_empty()
    {
        if code == ExitCode::SUCCESS {
            crate::workspace::pull_into(controller, &machine, &synced.id, &synced.root, &args.pull)
                .await?;
        } else {
            eprintln!(
                "[yonder] not pulling outputs from an unsuccessful job; `yonder pull {} <pattern>` fetches them anyway",
                machine.name
            );
        }
    }
    Ok(code)
}

/// `yonder run <machine> --recipe`: check (and with --setup, set up) the machine, send
/// the project, run the recipe's steps, and bring its results back.
async fn run_recipe(controller: &Controller, args: &RunArgs, name: &str) -> Result<ExitCode> {
    if !args.command.is_empty() {
        bail!("give either a recipe or a command, not both");
    }
    let machine = controller.pick_machine(&args.machine).await?;
    let name = (!name.is_empty()).then_some(name);
    let prepared = crate::recipe::Prepared::prepare(name, &machine, &args.opts)?;
    let recipe_name = prepared.recipe().file.name.clone();
    if args.setup {
        prepared.setup(controller, &machine).await?;
    } else {
        let missing = prepared.check(controller, &machine).await?;
        if !missing.is_empty() {
            bail!(
                "{} isn't ready for {recipe_name}. Set it up: add --setup, or yonder recipe setup {} {}",
                machine.name,
                machine.name,
                prepared.recipe().file.id
            );
        }
    }
    prepared.check_secrets(controller, &machine).await?;
    let synced = if prepared.root.is_some() {
        // A slow machine (an antivirus scanning big files) can outlast a request;
        // what arrived is kept, so trying again carries on.
        let mut tries = 0;
        loop {
            match crate::workspace::sync_here(controller, &machine).await {
                Ok(synced) => break Some(synced),
                Err(e) if tries < 4 => {
                    tries += 1;
                    eprintln!("[yonder] sending the project stopped ({e}); trying again…");
                    tokio::time::sleep(std::time::Duration::from_secs(3 * tries)).await;
                }
                Err(e) => return Err(e),
            }
        }
    } else {
        None
    };
    let cwd = match (&args.cwd, &synced) {
        (Some(cwd), _) => Some(cwd.clone()),
        (None, Some(s)) => Some(s.remote_cwd(&machine)?),
        (None, None) => None,
    };
    let mut spec = prepared.run_job(cwd)?;
    if let Some(label) = &args.label {
        spec.label = Some(label.clone());
    }
    let job = controller.run(&machine, spec).await?;
    eprintln!(
        "[yonder] {recipe_name} on {} as job {}",
        machine.name, job.meta.id
    );
    if args.save {
        prepared.save(&machine)?;
    }
    if args.detach {
        println!("{}", job.meta.id);
        return Ok(ExitCode::SUCCESS);
    }
    let code = follow(controller, &machine, &job.meta.id, 0).await?;
    let results = prepared.bring_back();
    if let Some(synced) = synced
        && !results.is_empty()
    {
        if code == ExitCode::SUCCESS {
            // Big results can outlast a connection; files already here are skipped,
            // so trying again carries on.
            let mut tries = 0;
            loop {
                match crate::workspace::pull_into(
                    controller,
                    &machine,
                    &synced.id,
                    &synced.root,
                    &results,
                )
                .await
                {
                    Ok(()) => break,
                    Err(e) if tries < 4 => {
                        tries += 1;
                        eprintln!("[yonder] bringing results back stopped ({e}); trying again…");
                        tokio::time::sleep(std::time::Duration::from_secs(3 * tries)).await;
                    }
                    Err(e) => return Err(e),
                }
            }
        } else {
            eprintln!("[yonder] the recipe failed; its results weren't brought back");
        }
    }
    Ok(code)
}

/// Streams a job's output to stdout until it finishes, reconnecting after network drops.
/// Ctrl-C detaches and leaves the job running.
pub async fn follow(
    controller: &Controller,
    machine: &PairedMachine,
    id: &JobId,
    from: u64,
) -> Result<ExitCode> {
    let mut offset = from;
    let mut backoff = Duration::from_secs(1);
    let mut warned = false;
    loop {
        // Borrowed-git requests from the job, answered alongside the log.
        let (requests, mut asked) = tokio::sync::mpsc::unbounded_channel();
        let lend = async {
            while let Some(request) = asked.recv().await {
                lend_git(controller, machine, id, request).await;
            }
            std::future::pending::<()>().await
        };
        let on_request = |request| {
            let _ = requests.send(request);
        };
        let attempt = controller.logs_lending(
            machine,
            id,
            offset,
            true,
            |chunk_offset, data| {
                // Skip anything already printed (a resend after reconnecting).
                let skip = offset.saturating_sub(chunk_offset) as usize;
                if skip < data.len() {
                    let mut out = std::io::stdout().lock();
                    let _ = out.write_all(&data[skip..]);
                    let _ = out.flush();
                    offset = chunk_offset + data.len() as u64;
                }
            },
            on_request,
        );
        let result = tokio::select! {
            result = attempt => result,
            _ = lend => unreachable!("lending never ends by itself"),
            _ = tokio::signal::ctrl_c() => {
                eprintln!();
                eprintln!("[yonder] detached; job {id} keeps running on {}.", machine.name);
                eprintln!("[yonder] reattach: yonder attach {} {id}", machine.name);
                eprintln!("[yonder] stop it:  yonder cancel {} {id}", machine.name);
                return Ok(ExitCode::from(130));
            }
        };
        match result {
            Ok(job) => return Ok(finish_message(machine, &job)),
            Err(yonder_core::Error::Remote(err)) => bail!(err.to_string()),
            Err(err) => {
                if !warned {
                    eprintln!(
                        "\n[yonder] connection lost ({err}); reconnecting… (Ctrl-C to stop watching)"
                    );
                    warned = true;
                }
                tokio::select! {
                    _ = tokio::time::sleep(backoff) => {}
                    _ = tokio::signal::ctrl_c() => {
                        eprintln!("[yonder] job {id} keeps running; reattach with `yonder attach {} {id}`.", machine.name);
                        return Ok(ExitCode::from(130));
                    }
                }
                backoff = (backoff * 2).min(Duration::from_secs(15));
            }
        }
    }
}

/// Answers a job's git request with this computer's own login, if it has one.
async fn lend_git(
    controller: &Controller,
    machine: &PairedMachine,
    job: &JobId,
    request: GitCredentialRequest,
) {
    let what = request.describe();
    // The machine checks the job's remotes; this checks the request is safe to pass on.
    let credential = match request.lendable(std::slice::from_ref(
        request.host.as_ref().unwrap_or(&String::new()),
    )) {
        Ok(()) => git_fill(&request).await,
        Err(why) => {
            eprintln!("\n[yonder] declining a git request for {what}: {why}");
            None
        }
    };
    match &credential {
        None if request.protocol.as_deref() != Some("https") => {}
        Some(c) => eprintln!(
            "\n[yonder] lending your git login ({}) for {what}",
            c.username
        ),
        None => eprintln!("\n[yonder] no saved git login for {what} here; declining"),
    }
    if let Err(err) = controller
        .answer_git_credential(machine, job, request.id, credential)
        .await
    {
        eprintln!("[yonder] couldn't answer the git request: {err}");
    }
}

/// `git credential fill` without prompting: the keychain or whatever helper git uses here.
async fn git_fill(request: &GitCredentialRequest) -> Option<GitCredential> {
    use tokio::io::AsyncWriteExt;
    let mut child = tokio::process::Command::new("git")
        .args(["credential", "fill"])
        .env("GIT_TERMINAL_PROMPT", "0")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .ok()?;
    let mut stdin = child.stdin.take()?;
    stdin
        .write_all(request.to_git_input().as_bytes())
        .await
        .ok()?;
    drop(stdin);
    let output = child.wait_with_output().await.ok()?;
    if !output.status.success() {
        return None;
    }
    GitCredential::from_git_output(&String::from_utf8_lossy(&output.stdout))
}

fn finish_message(machine: &PairedMachine, job: &JobInfo) -> ExitCode {
    let status = &job.status;
    let took = match (status.started_at_ms, status.finished_at_ms) {
        (Some(start), Some(end)) => format!(" in {}", human_duration(end.saturating_sub(start))),
        _ => String::new(),
    };
    let detail = status
        .message
        .as_deref()
        .map(|m| format!(": {m}"))
        .unwrap_or_default();
    match status.state {
        JobState::Succeeded => {
            eprintln!("[yonder] succeeded on {}{took}", machine.name);
            ExitCode::SUCCESS
        }
        JobState::Failed => {
            let code = status.exit_code.unwrap_or(1);
            eprintln!(
                "[yonder] failed on {} with exit code {code}{took}{detail}",
                machine.name
            );
            ExitCode::from(u8::try_from(code).ok().filter(|c| *c != 0).unwrap_or(1))
        }
        JobState::Cancelled => {
            eprintln!("[yonder] cancelled{took}");
            ExitCode::from(130)
        }
        other => {
            eprintln!("[yonder] job ended as {other}{detail}");
            ExitCode::FAILURE
        }
    }
}

fn human_duration(ms: u64) -> String {
    let secs = ms / 1000;
    match secs {
        0..=59 => format!("{}.{}s", secs, (ms % 1000) / 100),
        60..=3599 => format!("{}m {:02}s", secs / 60, secs % 60),
        _ => format!("{}h {:02}m", secs / 3600, (secs % 3600) / 60),
    }
}

/// Turns what the user typed into a job id: nothing or `last` means the newest job;
/// otherwise a full id or its start.
pub async fn resolve(
    controller: &Controller,
    machine: &PairedMachine,
    query: Option<&str>,
) -> Result<JobId> {
    if let Some(q) = query
        && let Some(id) = JobId::parse(q)
    {
        return Ok(id);
    }
    let jobs = controller.jobs(machine).await?;
    match query.map(str::trim) {
        None | Some("last") | Some("") => match jobs.first() {
            Some(job) => Ok(job.meta.id.clone()),
            None => bail!("{} has no jobs yet", machine.name),
        },
        Some(prefix) => {
            let prefix = prefix.to_lowercase();
            let matches: Vec<_> = jobs
                .iter()
                .filter(|j| j.meta.id.as_str().starts_with(&prefix))
                .collect();
            match matches.as_slice() {
                [one] => Ok(one.meta.id.clone()),
                [] => bail!("no job on {} starts with \"{prefix}\"", machine.name),
                _ => bail!("several jobs start with \"{prefix}\"; type more of the id"),
            }
        }
    }
}

pub async fn print_logs(
    controller: &Controller,
    machine: &PairedMachine,
    id: &JobId,
) -> Result<()> {
    let job = controller
        .logs(machine, id, 0, false, |_, data| {
            let mut out = std::io::stdout().lock();
            let _ = out.write_all(data);
            let _ = out.flush();
        })
        .await?;
    if !job.status.state.is_finished() {
        eprintln!(
            "[yonder] still {}; `yonder attach {} {id}` to follow",
            job.status.state, machine.name
        );
    }
    Ok(())
}

pub async fn list(controller: &Controller, machine: &PairedMachine) -> Result<()> {
    let jobs = controller.jobs(machine).await?;
    if jobs.is_empty() {
        println!("No jobs on {} yet.", machine.name);
        return Ok(());
    }
    println!(
        "{:16}  {:9}  {:16}  {:9}  COMMAND",
        "ID", "STATE", "STARTED", "TOOK"
    );
    for job in jobs {
        let s = &job.status;
        let started = s
            .started_at_ms
            .map(format_datetime_ms)
            .unwrap_or_else(|| "-".into());
        let took = match (s.started_at_ms, s.finished_at_ms) {
            (Some(a), Some(b)) => human_duration(b.saturating_sub(a)),
            _ => "-".into(),
        };
        let state = match (s.state, s.exit_code) {
            (JobState::Failed, Some(code)) => format!("failed {code}"),
            (state, _) => state.to_string(),
        };
        let what = job
            .meta
            .spec
            .label
            .clone()
            .unwrap_or_else(|| job.meta.spec.summary());
        println!(
            "{:16}  {:9}  {:16}  {:9}  {}",
            job.meta.id.as_str(),
            state,
            started,
            took,
            what.chars().take(70).collect::<String>()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(command: &[&str]) -> RunArgs {
        RunArgs {
            machine: "win".into(),
            detach: false,
            cwd: None,
            env: vec![],
            label: None,
            exec: false,
            sync: false,
            pull: vec![],
            secret: vec![],
            secret_file: vec![],
            borrow_git: false,
            admin: false,
            command: command.iter().map(|s| s.to_string()).collect(),
        }
    }

    #[test]
    fn secret_flags_name_their_targets() {
        let mut a = args(&["x"]);
        a.secret = vec!["TOKEN".into(), "TOKEN=SHOREBIRD_TOKEN".into()];
        a.secret_file = vec!["dsa_priv.pem".into(), "key=keys\\k.pem".into()];
        let spec = a.spec().unwrap();
        let targets: Vec<_> = spec.secrets.iter().map(|s| s.target.clone()).collect();
        assert_eq!(
            targets,
            [
                SecretTarget::Env("TOKEN".into()),
                SecretTarget::Env("SHOREBIRD_TOKEN".into()),
                SecretTarget::File("dsa_priv.pem".into()),
                SecretTarget::File("keys/k.pem".into()),
            ]
        );
        let mut bad = args(&["x"]);
        bad.secret_file = vec!["k=../outside".into()];
        assert!(bad.spec().is_err());
    }

    #[test]
    fn words_become_one_shell_line() {
        let spec = args(&["flutter", "build", "windows"]).spec().unwrap();
        assert_eq!(
            spec.program,
            JobProgram::Shell("flutter build windows".into())
        );
    }

    #[test]
    fn exec_keeps_arguments_apart() {
        let mut a = args(&["git", "commit", "-m", "two words"]);
        a.exec = true;
        let JobProgram::Exec { program, args } = a.spec().unwrap().program else {
            panic!("expected exec")
        };
        assert_eq!(program, "git");
        assert_eq!(args, ["commit", "-m", "two words"]);
    }

    #[test]
    fn env_needs_name_and_value() {
        let mut a = args(&["x"]);
        a.env = vec!["TOKEN=abc=def".into()];
        assert_eq!(a.spec().unwrap().env, [("TOKEN".into(), "abc=def".into())]);
        a.env = vec!["novalue".into()];
        assert!(a.spec().is_err());
        a.env = vec!["=x".into()];
        assert!(a.spec().is_err());
    }

    #[test]
    fn durations_read_naturally() {
        assert_eq!(human_duration(1_500), "1.5s");
        assert_eq!(human_duration(125_000), "2m 05s");
        assert_eq!(human_duration(3_720_000), "1h 02m");
    }
}
