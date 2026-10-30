use std::fmt::Display;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand};
use register::Problems;
use register::build::build;
use register::check::check;
use register::descriptions::refresh;
use register::forges::Live;
use register::publish::{Options, publish};
use register::radicle::Rad;

#[derive(Args)]
struct Root {
    /// The repository root.
    #[arg(long, default_value = env!("CARGO_MANIFEST_DIR"))]
    root: PathBuf,
}

#[derive(Parser)]
#[command(about = "Render, check and publish the pentaxis93.dev register and page")]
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
    /// Refresh the descriptions from the repositories.
    Descriptions {
        #[command(flatten)]
        root: Root,
    },
    /// Check the register, the rendered page's links and the working tree's whitespace.
    Check {
        #[command(flatten)]
        root: Root,
    },
    /// Publish canonical main to the pages branch on the seed.
    Publish {
        #[command(flatten)]
        root: Root,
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

fn descriptions(root: &Path) -> ExitCode {
    let (lines, code) = refresh(&root.join("projects.toml"), &Live::new());
    for line in lines {
        if code != 0 {
            warn(line);
        } else if let Err(code) = say(line) {
            return code;
        }
    }
    if code == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn run_check(root: &Path) -> ExitCode {
    match check(root) {
        Ok(()) => say("check passed").err().unwrap_or(ExitCode::SUCCESS),
        Err(Problems(problems)) => {
            for problem in problems {
                warn(problem);
            }
            ExitCode::FAILURE
        }
    }
}

fn run_publish(root: &Path) -> ExitCode {
    match publish(root, &Rad::new(), &Options::live()) {
        Ok(lines) => {
            for line in lines {
                if let Err(code) = say(line) {
                    return code;
                }
            }
            ExitCode::SUCCESS
        }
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
        Command::Descriptions { root } => descriptions(&root.root),
        Command::Check { root } => run_check(&root.root),
        Command::Publish { root } => run_publish(&root.root),
    }
}
