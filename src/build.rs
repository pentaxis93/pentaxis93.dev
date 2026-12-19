//! Build: read the register and the site files, render, and write the output directory.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::Problems;
use crate::page::render_page;
use crate::register::parse;

/// The files `register render` writes, and the only ones it leaves in the output directory.
pub const OUTPUT_FILES: [&str; 3] = ["index.html", "avatar.jpg", "projects.toml"];

fn problem(text: String) -> Problems {
    Problems(vec![text])
}

fn read(path: &Path) -> Result<Vec<u8>, Problems> {
    fs::read(path).map_err(|err| {
        problem(if err.kind() == io::ErrorKind::NotFound {
            format!(
                "{} does not exist; restore it and render again",
                path.display()
            )
        } else {
            format!("{} cannot be read: {err}", path.display())
        })
    })
}

fn utf8<'a>(bytes: &'a [u8], name: &str) -> Result<&'a str, Problems> {
    std::str::from_utf8(bytes).map_err(|_| problem(format!("{name} is not valid UTF-8")))
}

/// Refuse an output directory that holds anything but this program's own files.
fn check_output(out: &Path) -> Result<(), Problems> {
    let metadata = match fs::symlink_metadata(out) {
        Ok(metadata) => metadata,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(err) => return Err(problem(format!("{} cannot be read: {err}", out.display()))),
    };
    if metadata.is_symlink() {
        return Err(problem(format!(
            "{} is a symlink; point --out at a directory, or remove the link",
            out.display()
        )));
    }
    if !metadata.is_dir() {
        return Err(problem(format!(
            "{} is not a directory; remove it or choose another --out",
            out.display()
        )));
    }
    let unreadable = |err: io::Error| problem(format!("{} cannot be read: {err}", out.display()));
    let mut entries = fs::read_dir(out)
        .map_err(unreadable)?
        .map(|entry| entry.map(|e| e.path()))
        .collect::<Result<Vec<PathBuf>, _>>()
        .map_err(unreadable)?;
    entries.sort();
    let mut problems = Vec::new();
    for path in entries {
        let name = path.file_name().unwrap_or_default();
        if !OUTPUT_FILES.iter().any(|file| name == *file) {
            problems.push(format!(
                "{} was not written by register render; remove it and render again",
                path.display()
            ));
        } else if !fs::symlink_metadata(&path).is_ok_and(|m| m.is_file()) {
            problems.push(format!(
                "{} is not a regular file; remove it and render again",
                path.display()
            ));
        }
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(Problems(problems))
    }
}

fn write(path: &Path, contents: &[u8]) -> Result<(), Problems> {
    fs::write(path, contents)
        .map_err(|err| problem(format!("{} cannot be written: {err}", path.display())))
}

/// Render `root`'s register and page into `out`; return the number of projects shown.
///
/// # Errors
///
/// Every problem with the inputs or the output directory; nothing is written then.
pub fn build(root: &Path, out: &Path) -> Result<usize, Problems> {
    let register = read(&root.join("projects.toml"))?;
    let projects = parse(utf8(&register, "projects.toml")?)?;
    let template = read(&root.join("site/index.html.template"))?;
    let template = utf8(&template, "site/index.html.template")?;
    let avatar = read(&root.join("site/avatar.jpg"))?;
    let page = render_page(template, &projects)?;

    // Rebuilt from components, which drops a trailing separator: `link/` would
    // otherwise be followed to the link's target instead of being seen as a symlink.
    let out: PathBuf = std::path::absolute(out)
        .map_err(|err| problem(format!("{} cannot be resolved: {err}", out.display())))?
        .components()
        .collect();
    check_output(&out)?;
    fs::create_dir_all(&out)
        .map_err(|err| problem(format!("{} cannot be created: {err}", out.display())))?;
    write(&out.join("index.html"), page.as_bytes())?;
    write(&out.join("avatar.jpg"), &avatar)?;
    write(&out.join("projects.toml"), &register)?;
    Ok(projects.iter().filter(|p| !p.homes.is_empty()).count())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::TempDir;

    use super::*;

    const REGISTER: &str = r#"[[project]]
name = "weforge"
description = "An open-source forge on Radicle."
group = "weforge"
status = "active"
homes = [{ kind = "weforge", url = "https://weforge.build/nodes/seed.weforge.build/rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr" },
         { kind = "site", url = "https://weforge.build" }]

[[project]]
name = "weforge-infra"
description = "Infrastructure."
group = "weforge"
status = "active"
homes = []
note = "private on WeForge"
"#;

    struct Fixture {
        _tmp: TempDir,
        base: PathBuf,
        root: PathBuf,
        out: PathBuf,
    }

    fn fixture() -> Fixture {
        let tmp = TempDir::new().unwrap();
        let base = tmp.path().to_path_buf();
        let root = base.join("root");
        fs::create_dir_all(root.join("site")).unwrap();
        fs::write(root.join("projects.toml"), REGISTER).unwrap();
        fs::copy(
            concat!(env!("CARGO_MANIFEST_DIR"), "/site/index.html.template"),
            root.join("site/index.html.template"),
        )
        .unwrap();
        fs::write(root.join("site/avatar.jpg"), b"\xff\xd8jpeg").unwrap();
        let out = base.join("out");
        Fixture {
            _tmp: tmp,
            base,
            root,
            out,
        }
    }

    fn names(dir: &Path) -> Vec<String> {
        let mut names: Vec<_> = fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    fn problems(result: Result<usize, Problems>) -> Vec<String> {
        result.unwrap_err().0
    }

    #[test]
    fn outputs() {
        let f = fixture();
        assert_eq!(build(&f.root, &f.out).unwrap(), 1);
        let mut expected = OUTPUT_FILES.map(String::from).to_vec();
        expected.sort();
        assert_eq!(names(&f.out), expected);
        for (name, source) in [
            ("avatar.jpg", "site/avatar.jpg"),
            ("projects.toml", "projects.toml"),
        ] {
            assert_eq!(
                fs::read(f.out.join(name)).unwrap(),
                fs::read(f.root.join(source)).unwrap(),
                "{name}"
            );
        }
        let page = fs::read_to_string(f.out.join("index.html")).unwrap();
        assert!(page.contains("id=\"group-weforge\""));
    }

    #[test]
    fn deterministic() {
        let f = fixture();
        let other = f.base.join("other");
        build(&f.root, &f.out).unwrap();
        build(&f.root, &other).unwrap();
        assert_eq!(
            fs::read(f.out.join("index.html")).unwrap(),
            fs::read(other.join("index.html")).unwrap()
        );
    }

    #[test]
    fn rebuild_over_previous_output() {
        let f = fixture();
        build(&f.root, &f.out).unwrap();
        assert_eq!(build(&f.root, &f.out).unwrap(), 1);
    }

    #[test]
    fn relative_out_is_made_absolute() {
        let f = fixture();
        let cwd = std::env::current_dir().unwrap();
        let tmp = TempDir::new_in(&cwd).unwrap();
        let relative = tmp.path().strip_prefix(&cwd).unwrap().join("out");
        assert!(relative.is_relative());
        assert_eq!(build(&f.root, &relative).unwrap(), 1);
        assert!(tmp.path().join("out/index.html").is_file());
    }

    #[test]
    fn invalid_register_writes_nothing() {
        let f = fixture();
        let register = f.root.join("projects.toml");
        fs::write(&register, "[[project]\n").unwrap();
        let found = problems(build(&f.root, &f.out));
        assert!(found[0].contains("not valid TOML"), "{found:?}");
        assert!(!f.out.exists());

        fs::write(&register, REGISTER).unwrap();
        build(&f.root, &f.out).unwrap();
        let before: Vec<_> = names(&f.out)
            .into_iter()
            .map(|n| fs::read(f.out.join(&n)).unwrap())
            .collect();
        fs::write(&register, "[[project]\n").unwrap();
        assert!(build(&f.root, &f.out).is_err());
        let after: Vec<_> = names(&f.out)
            .into_iter()
            .map(|n| fs::read(f.out.join(&n)).unwrap())
            .collect();
        assert_eq!(after, before);
    }

    #[test]
    fn stray_file_refused() {
        let f = fixture();
        fs::create_dir(&f.out).unwrap();
        fs::write(f.out.join("favicon.ico"), b"icon").unwrap();
        let found = problems(build(&f.root, &f.out));
        assert_eq!(
            found,
            [format!(
                "{} was not written by register render; remove it and render again",
                f.out.join("favicon.ico").display()
            )]
        );
        assert!(f.out.join("favicon.ico").exists());
        assert!(!f.out.join("index.html").exists());
    }

    #[test]
    fn out_symlink_refused() {
        let f = fixture();
        let target = f.base.join("target");
        fs::create_dir(&target).unwrap();
        std::os::unix::fs::symlink(&target, &f.out).unwrap();
        let found = problems(build(&f.root, &f.out));
        assert_eq!(found.len(), 1);
        assert!(found[0].contains(&f.out.display().to_string()), "{found:?}");
        assert!(found[0].contains("symlink"), "{found:?}");
        assert!(names(&target).is_empty());
    }

    #[test]
    fn out_symlink_with_trailing_slash_refused() {
        let f = fixture();
        let target = f.base.join("target");
        fs::create_dir(&target).unwrap();
        std::os::unix::fs::symlink(&target, &f.out).unwrap();
        let found = problems(build(&f.root, Path::new(&format!("{}/", f.out.display()))));
        assert_eq!(found.len(), 1);
        assert!(found[0].contains("symlink"), "{found:?}");
        assert!(names(&target).is_empty());
    }

    #[test]
    fn out_file_with_trailing_slash_refused() {
        let f = fixture();
        fs::write(&f.out, b"not a directory").unwrap();
        let found = problems(build(&f.root, Path::new(&format!("{}/", f.out.display()))));
        assert_eq!(found.len(), 1);
        assert!(found[0].contains("is not a directory"), "{found:?}");
        assert_eq!(fs::read(&f.out).unwrap(), b"not a directory");
    }

    #[test]
    fn out_file_refused() {
        let f = fixture();
        fs::write(&f.out, b"not a directory").unwrap();
        let found = problems(build(&f.root, &f.out));
        assert_eq!(found.len(), 1);
        assert!(found[0].contains("is not a directory"), "{found:?}");
        assert_eq!(fs::read(&f.out).unwrap(), b"not a directory");
    }

    #[test]
    fn output_name_as_directory_refused() {
        let f = fixture();
        fs::create_dir_all(f.out.join("index.html")).unwrap();
        let found = problems(build(&f.root, &f.out));
        assert_eq!(
            found,
            [format!(
                "{} is not a regular file; remove it and render again",
                f.out.join("index.html").display()
            )]
        );
        assert!(f.out.join("index.html").is_dir());
        assert!(!f.out.join("avatar.jpg").exists());
    }

    #[test]
    fn output_name_as_symlink_refused() {
        let f = fixture();
        fs::create_dir(&f.out).unwrap();
        std::os::unix::fs::symlink(f.root.join("projects.toml"), f.out.join("projects.toml"))
            .unwrap();
        let found = problems(build(&f.root, &f.out));
        assert!(found[0].contains("is not a regular file"), "{found:?}");
    }

    #[test]
    fn non_utf8_register() {
        let f = fixture();
        fs::write(f.root.join("projects.toml"), b"\xff\xfe").unwrap();
        assert_eq!(
            problems(build(&f.root, &f.out)),
            ["projects.toml is not valid UTF-8"]
        );
        assert!(!f.out.exists());
    }

    #[test]
    fn non_utf8_template() {
        let f = fixture();
        fs::write(f.root.join("site/index.html.template"), b"\xff\xfe").unwrap();
        assert_eq!(
            problems(build(&f.root, &f.out)),
            ["site/index.html.template is not valid UTF-8"]
        );
        assert!(!f.out.exists());
    }

    #[test]
    fn template_problem_writes_nothing() {
        let f = fixture();
        fs::write(f.root.join("site/index.html.template"), "It cost $5.").unwrap();
        let found = problems(build(&f.root, &f.out));
        assert!(found[0].contains("invalid placeholder"), "{found:?}");
        assert!(!f.out.exists());
    }

    #[test]
    fn missing_input_names_the_path() {
        for missing in [
            "projects.toml",
            "site/index.html.template",
            "site/avatar.jpg",
        ] {
            let f = fixture();
            let path = f.root.join(missing);
            fs::remove_file(&path).unwrap();
            let found = problems(build(&f.root, &f.out));
            assert_eq!(found.len(), 1, "{missing}");
            assert!(found[0].contains(&path.display().to_string()), "{found:?}");
            assert!(!f.out.exists(), "{missing}");
        }
    }
}
