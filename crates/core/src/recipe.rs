//! Recipes: reusable jobs with their setup (see `recipes/README.md`).
//!
//! A recipe is a folder with a `recipe.toml`: the platforms it runs on, options a person
//! chooses when using it, the tools the machine needs, the steps that run and what comes
//! back. Tools are shared building blocks with a check and an install each, so setup
//! runs only when a machine is missing something.

pub mod catalog;
pub mod condition;
pub mod format;
pub mod options;
pub mod plan;
pub mod session;
pub mod tool;
pub mod uses;
