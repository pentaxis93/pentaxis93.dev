use std::fmt::Display;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand};
use register::Problems;
use register::build::build;

#[derive(Args)]
struct Root {
    /// The repository root.
    #[arg(long, default_value = env!("CARGO_MANIFEST_DIR"))]
    root: PathBuf,
}

#[derive(Parser)]
#[command(about = "Render the pentaxis93.dev register into its page")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Render the page into a directory.
    Render {
        #[command(flatten)]
        root: Root,
        /// The output directory.
        #[arg(long)]
        out: Option<PathBuf>,
    },
}

/// One line on standard error; if that cannot be written there is nowhere to say so.
fn warn(line: impl Display) {
    let _ = writeln!(io::stderr().lock(), "{line}");
}

/// One line on standard output, or the exit code for not being able to write it.
fn say(line: impl Display) -> Result<(), ExitCode> {
    writeln!(io::stdout().lock(), "{line}").map_err(|err| {
        warn(format!("cannot write to standard output: {err}"));
        ExitCode::FAILURE
    })
}

fn render(root: &Path, out: Option<PathBuf>) -> ExitCode {
    let out = out.unwrap_or_else(|| root.join("public"));
    let out = std::path::absolute(&out).unwrap_or(out);
    match build(root, &out) {
        Ok(count) => say(format!("rendered {count} projects to {}", out.display()))
            .err()
            .unwrap_or(ExitCode::SUCCESS),
        Err(Problems(problems)) => {
            for problem in problems {
                warn(problem);
            }
            ExitCode::FAILURE
        }
    }
}

fn main() -> ExitCode {
    match Cli::parse().command {
        Command::Render { root, out } => render(&root.root, out),
    }
}
