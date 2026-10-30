//! The `register` commands, run as a program.
#![allow(clippy::unwrap_used)] // clippy.toml exempts only #[test] fns, not their helpers.

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use tempfile::TempDir;

const REGISTER: &str = r#"[[project]]
name = "weforge"
description = "An open-source forge on Radicle."
group = "weforge"
status = "active"
homes = [{ kind = "weforge", url = "https://weforge.build/rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr" },
         { kind = "site", url = "https://weforge.build" }]
"#;

fn make_root(tmp: &Path) -> PathBuf {
    let root = tmp.join("root");
    fs::create_dir_all(root.join("site")).unwrap();
    fs::write(root.join("projects.toml"), REGISTER).unwrap();
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    fs::copy(
        manifest.join("site/index.html.template"),
        root.join("site/index.html.template"),
    )
    .unwrap();
    fs::write(root.join("site/avatar.jpg"), b"\xff\xd8jpeg").unwrap();
    root
}

fn render(root: &Path, out: Option<&Path>, cwd: &Path) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_register"));
    command.arg("render").arg("--root").arg(root);
    if let Some(out) = out {
        command.arg("--out").arg(out);
    }
    command.current_dir(cwd).output().unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

#[test]
fn render_from_other_directory() {
    let tmp = TempDir::new().unwrap();
    let root = make_root(tmp.path());
    let (cwd, out) = (tmp.path().join("elsewhere"), tmp.path().join("out"));
    fs::create_dir(&cwd).unwrap();
    let result = render(&root, Some(&out), &cwd);
    assert!(result.status.success(), "{}", text(&result.stderr));
    let stdout = text(&result.stdout);
    assert!(
        stdout.starts_with("rendered 1 projects to ") && stdout.trim_end().ends_with("out"),
        "{stdout}"
    );
    assert!(out.join("index.html").exists());
}

#[test]
fn out_defaults_to_public_under_root() {
    let tmp = TempDir::new().unwrap();
    let root = make_root(tmp.path());
    let cwd = tmp.path().join("elsewhere");
    fs::create_dir(&cwd).unwrap();
    let result = render(&root, None, &cwd);
    assert!(result.status.success(), "{}", text(&result.stderr));
    assert!(root.join("public/index.html").exists());
}

#[cfg(target_os = "linux")]
#[test]
fn render_reports_a_full_stdout() {
    let tmp = TempDir::new().unwrap();
    let root = make_root(tmp.path());
    let out = tmp.path().join("out");
    let result = Command::new(env!("CARGO_BIN_EXE_register"))
        .arg("render")
        .arg("--root")
        .arg(&root)
        .arg("--out")
        .arg(&out)
        .stdout(Stdio::from(File::create("/dev/full").unwrap()))
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(1));
    let stderr = text(&result.stderr);
    assert!(
        stderr.contains("cannot write to standard output"),
        "{stderr}"
    );
    assert!(!stderr.contains("panicked"), "{stderr}");
}

#[test]
fn reports_template_problems() {
    let tmp = TempDir::new().unwrap();
    let root = make_root(tmp.path());
    let template = root.join("site/index.html.template");
    let text_in = fs::read_to_string(&template).unwrap();
    fs::write(&template, format!("It cost $5.\n{text_in}")).unwrap();
    let result = render(&root, None, tmp.path());
    assert_eq!(result.status.code(), Some(1));
    let stderr = text(&result.stderr);
    assert!(stderr.contains("$$"), "{stderr}");
    assert!(!stderr.contains("panicked"), "{stderr}");
    assert!(!root.join("public").exists());
}

#[test]
fn reports_problems() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().join("root");
    fs::create_dir(&root).unwrap();
    fs::write(root.join("projects.toml"), "[[project]\n").unwrap();
    let result = render(&root, None, tmp.path());
    assert_eq!(result.status.code(), Some(1));
    let stderr = text(&result.stderr);
    assert!(stderr.contains("not valid TOML"), "{stderr}");
    assert!(!stderr.contains("panicked"), "{stderr}");
    assert!(!text(&result.stdout).contains("panicked"));
    assert!(!root.join("public").exists());
}

/// Run `git` in `dir`, apart from the user's and the system's configuration.
fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?}");
}

/// Track every file in `root` in a new git repository there.
fn track(root: &Path) {
    git(root, &["init", "--quiet"]);
    git(root, &["add", "--all"]);
}

/// `register check` on `root`, with git kept from looking above `tmp`.
fn check(root: &Path, tmp: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_register"))
        .arg("check")
        .arg("--root")
        .arg(root)
        .env("GIT_CEILING_DIRECTORIES", tmp)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap()
}

#[test]
fn check_passes() {
    let tmp = TempDir::new().unwrap();
    let root = make_root(tmp.path());
    track(&root);
    let result = check(&root, tmp.path());
    assert_eq!(text(&result.stderr), "");
    assert_eq!(text(&result.stdout), "check passed\n");
    assert_eq!(result.status.code(), Some(0));
}

#[test]
fn check_reports_bad_links() {
    let tmp = TempDir::new().unwrap();
    let root = make_root(tmp.path());
    let template = root.join("site/index.html.template");
    let page = fs::read_to_string(&template).unwrap();
    fs::write(&template, format!("{page}<a href=\"/x\">x</a>\n")).unwrap();
    track(&root);
    let result = check(&root, tmp.path());
    assert_eq!(
        text(&result.stderr),
        "link check failed:\n<a> href \"/x\" has no scheme\n"
    );
    assert_eq!(text(&result.stdout), "");
    assert_eq!(result.status.code(), Some(1));
}

#[test]
fn check_reports_trailing_whitespace() {
    let tmp = TempDir::new().unwrap();
    let root = make_root(tmp.path());
    fs::write(root.join("notes.txt"), "trailing  \n").unwrap();
    track(&root);
    let result = check(&root, tmp.path());
    let stderr = text(&result.stderr);
    assert!(
        stderr.starts_with("git diff --check failed:\nnotes.txt:1: trailing whitespace.\n"),
        "{stderr}"
    );
    assert_eq!(text(&result.stdout), "");
    assert_eq!(result.status.code(), Some(1));
}

#[test]
fn check_outside_a_git_repository() {
    let tmp = TempDir::new().unwrap();
    let root = make_root(tmp.path());
    let result = check(&root, tmp.path());
    assert_eq!(
        text(&result.stderr),
        format!(
            "git diff --check failed:\n{} is not in a git working tree\n",
            root.display()
        )
    );
    assert_eq!(text(&result.stdout), "");
    assert_eq!(result.status.code(), Some(1));
}
