//! Running a recipe's plans on a machine: the readiness check (whose log is read back),
//! with reconnecting while the job runs.

use std::time::Duration;

use super::catalog::Catalog;
use super::format::Platform;
use super::plan::{NeededTool, ToolStatus, check_job, read_check};
use crate::controller::Controller;
use crate::error::{Error, Result};
use crate::jobs::{JobInfo, JobSpec};
use crate::store::PairedMachine;

/// Runs `spec` and waits for it, returning the job and its whole output. Reconnects
/// (without losing output) if the connection drops a few times.
pub async fn run_and_collect(
    controller: &Controller,
    machine: &PairedMachine,
    spec: JobSpec,
) -> Result<(JobInfo, String)> {
    let job = controller.run(machine, spec).await?;
    let id = job.meta.id.clone();
    let mut output: Vec<u8> = Vec::new();
    let mut tries = 0;
    loop {
        let from = output.len() as u64;
        let result = controller
            .logs(machine, &id, from, true, |offset, data| {
                let skip = (output.len() as u64).saturating_sub(offset) as usize;
                if skip < data.len() {
                    output.extend_from_slice(&data[skip..]);
                }
            })
            .await;
        match result {
            Ok(job) => return Ok((job, String::from_utf8_lossy(&output).into_owned())),
            Err(Error::Remote(e)) => return Err(Error::Remote(e)),
            Err(e) if tries >= 5 => return Err(e),
            Err(_) => {
                tries += 1;
                tokio::time::sleep(Duration::from_secs(tries)).await;
            }
        }
    }
}

/// What the machine has of each needed tool.
pub async fn check(
    controller: &Controller,
    machine: &PairedMachine,
    catalog: &Catalog,
    tools: &[NeededTool<'_>],
    platform: Platform,
) -> Result<Vec<ToolStatus>> {
    if tools.is_empty() {
        return Ok(Vec::new());
    }
    let (_, log) =
        run_and_collect(controller, machine, check_job(catalog, tools, platform)).await?;
    let statuses = read_check(&log);
    // A tool whose check didn't report (the job stopped early) counts as missing.
    Ok(tools
        .iter()
        .map(|t| {
            statuses
                .iter()
                .find(|s| s.id == t.tool.file.id)
                .cloned()
                .unwrap_or(ToolStatus {
                    id: t.tool.file.id.clone(),
                    present: false,
                    found: "the check didn't finish".into(),
                })
        })
        .collect())
}
