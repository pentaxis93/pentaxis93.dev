//! The register tooling for pentaxis93.dev: parse and validate `projects.toml`,
//! render the page from it, refresh its descriptions from the repositories,
//! check the repository, and publish the page.

pub mod build;
pub mod check;
pub mod descriptions;
pub mod forges;
pub mod git;
pub mod page;
pub mod publish;
pub mod radicle;
pub mod register;

/// Everything wrong with one input, one line each.
#[derive(Debug, thiserror::Error)]
#[error("{}", .0.join("\n"))]
pub struct Problems(pub Vec<String>);
