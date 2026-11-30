//! `yonder setup`, `yonder prep` and `yonder doctor`: shortcuts for a recipe's
//! readiness (`yonder recipe setup` / `check`), with the recipe this project saved or
//! the one that fits it.

use std::process::ExitCode;

use anyhow::Result;
use yonder_core::controller::Controller;

use crate::recipe::Prepared;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Install what's missing (machine-wide tools need the Admin permission).
    Setup,
    /// Only report what's missing.
    Doctor,
    /// The same as Setup; kept for the command people know.
    Prep,
}

pub async fn run(
    controller: &Controller,
    machine: &str,
    recipe: Option<&str>,
    mode: Mode,
) -> Result<ExitCode> {
    let machine = controller.pick_machine(machine).await?;
    let prepared = Prepared::prepare(recipe, &machine, &[])?;
    if mode == Mode::Doctor {
        let missing = prepared.check(controller, &machine).await?;
        if missing.is_empty() {
            eprintln!("\n{} has everything {} needs.", machine.name, prepared.recipe().file.name);
            return Ok(ExitCode::SUCCESS);
        }
        eprintln!("\nInstall them: yonder setup {}", machine.name);
        return Ok(ExitCode::from(2));
    }
    prepared.setup(controller, &machine).await?;
    Ok(ExitCode::SUCCESS)
}
