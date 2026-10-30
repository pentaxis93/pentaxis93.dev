//! The register tooling for pentaxis93.dev: parse and validate `projects.toml`
//! and render the page from it.

pub mod build;
pub mod page;
pub mod register;

/// Everything wrong with one input, one line each.
#[derive(Debug, thiserror::Error)]
#[error("{}", .0.join("\n"))]
pub struct Problems(pub Vec<String>);
