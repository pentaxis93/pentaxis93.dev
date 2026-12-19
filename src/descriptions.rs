//! `register descriptions`: copy each repository's own description into the
//! register, rewriting only description lines, and report what changed, what
//! could not be read, what is kept by hand, names that differ from the
//! repository's, and repositories the register does not list yet.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fmt::{Display, Write as _};
use std::fs;
use std::io::Write as _;
use std::path::Path;

use tempfile::NamedTempFile;
use toml::{Table, Value};

use crate::Problems;
use crate::forges::{Forges, Source};
use crate::register::{Home, Kind, Project, Repository, is_rid, parse};

/// `s` as a one-line TOML basic string.
#[must_use]
pub fn toml_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\0'..='\x1f' | '\x7f' => {
                let _ = write!(out, "\\u{:04X}", u32::from(c));
            }
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

/// `owner/name` from a GitHub repository URL: `https://github.com/` or
/// `https://www.github.com/`, then the owner and the name, with or without a
/// `.git` suffix, a trailing `/` or a deeper path.
#[must_use]
pub fn github_repo(url: &str) -> Option<String> {
    let rest = url
        .strip_prefix("https://github.com/")
        .or_else(|| url.strip_prefix("https://www.github.com/"))?;
    let mut parts = rest.split(['/', '?', '#']);
    let owner = parts.next()?;
    let name = parts.next()?;
    let name = name.strip_suffix(".git").unwrap_or(name);
    let part = |p: &str| !matches!(p, "" | "." | "..");
    (part(owner) && part(name)).then(|| format!("{owner}/{name}"))
}

fn repository_source(repository: &Repository) -> Source {
    match repository {
        Repository::Rad(rid) => Source::Rad(rid.clone()),
        Repository::Github(name) => Source::Github(name.clone()),
    }
}

fn home_source(home: &Home) -> Option<Source> {
    match home.kind {
        Kind::Weforge => home
            .url
            .rsplit('/')
            .next()
            .filter(|rid| is_rid(rid))
            .map(|rid| Source::Rad(rid.to_owned())),
        Kind::Github => github_repo(&home.url).map(Source::Github),
        Kind::Site => None,
    }
}

/// Every repository the project names: its `repository` and its forge homes.
fn identities(project: &Project) -> impl Iterator<Item = Source> + '_ {
    let repository = project.repository.as_ref().map(repository_source);
    repository
        .into_iter()
        .chain(project.homes.iter().filter_map(home_source))
}

/// Where the project's description lives: its `repository`, else a `weforge`
/// home, else a `github` home.
#[must_use]
pub fn source(project: &Project) -> Option<Source> {
    if let Some(repository) = &project.repository {
        return Some(repository_source(repository));
    }
    let homes = || project.homes.iter().filter_map(home_source);
    homes()
        .find(|s| matches!(s, Source::Rad(_)))
        .or_else(|| homes().next())
}

/// A `[[project]]` header, with any comment and spacing.
fn is_project_header(line: &str) -> bool {
    let code = line.split('#').next().unwrap_or_default();
    code.chars()
        .filter(|c| !c.is_whitespace())
        .eq("[[project]]".chars())
}

/// Whether `code` is, as TOML on its own, `description = "<string>"`.
fn is_description(code: &str) -> bool {
    code.parse::<Table>()
        .is_ok_and(|t| t.len() == 1 && t.get("description").is_some_and(Value::is_str))
}

/// `line` with its description replaced by `new`, keeping its indent, any
/// trailing comment and its ending; `None` unless it is a one-line description.
fn rewrite_line(line: &str, new: &str) -> Option<String> {
    let ending = if line.ends_with("\r\n") {
        "\r\n"
    } else if line.ends_with('\n') {
        "\n"
    } else {
        ""
    };
    let body = line.strip_suffix(ending).unwrap_or(line);
    if !is_description(body) {
        return None;
    }
    let indent = &body[..body.len() - body.trim_start().len()];
    // The comment starts at the first `#` before which the line is still the
    // whole description; a `#` inside the string leaves it unterminated.
    let comment = body
        .match_indices('#')
        .map(|(at, _)| &body[..at])
        .find(|code| is_description(code))
        .map_or("", |code| &body[code.trim_end().len()..]);
    Some(format!(
        "{indent}description = {}{comment}{ending}",
        toml_string(new)
    ))
}

/// Replace the description line of each `[[project]]` index in `updates`.
///
/// # Errors
///
/// Why the descriptions cannot be rewritten without changing anything else:
/// a description that is not one line, a missing description line, or a
/// result that would differ in more than the descriptions.
pub fn rewrite(text: &str, updates: &BTreeMap<usize, String>) -> Result<String, String> {
    if updates.is_empty() {
        return Ok(text.to_owned());
    }
    let mut out = String::with_capacity(text.len());
    let mut index: Option<usize> = None;
    let mut done = BTreeSet::new();
    for line in text.split_inclusive('\n') {
        if is_project_header(line) {
            index = Some(index.map_or(0, |i| i + 1));
        } else if let Some((i, new)) = index.and_then(|i| updates.get(&i).map(|new| (i, new)))
            && line.trim_start().starts_with("description")
        {
            let rewritten = rewrite_line(line, new).ok_or_else(|| {
                format!(
                    "project {}: its description is not a one-line string; \
                     write it as description = \"...\"",
                    i + 1
                )
            })?;
            out.push_str(&rewritten);
            done.insert(i);
            continue;
        }
        out.push_str(line);
    }
    if let Some(i) = updates.keys().find(|i| !done.contains(*i)) {
        return Err(format!("project {}: no description line to rewrite", i + 1));
    }
    // The line edits must have changed exactly these descriptions and nothing
    // else, such as a line inside a multi-line string that looks like one.
    let more = || {
        "rewriting the descriptions would change more than the descriptions; \
         is a description or [[project]] line inside a multi-line string?"
            .to_owned()
    };
    let mut expected: Table = text.parse().map_err(|_| more())?;
    let Some(Value::Array(entries)) = expected.get_mut("project") else {
        return Err(more());
    };
    for (i, new) in updates {
        let Some(Value::Table(entry)) = entries.get_mut(*i) else {
            return Err(more());
        };
        entry.insert("description".to_owned(), Value::String(new.clone()));
    }
    match out.parse::<Table>() {
        Ok(result) if result == expected => Ok(out),
        _ => Err(more()),
    }
}

/// The register compared with the repositories.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Reconciled {
    /// The new description of each project index that changes.
    pub updates: BTreeMap<usize, String>,
    /// `(name, old, new)`
    pub changed: Vec<(String, String, String)>,
    /// `(name, reason)`
    pub unreadable: Vec<(String, String)>,
    /// Projects with no repository to read.
    pub by_hand: Vec<String>,
    /// `(name, name in the repository)`
    pub renamed: Vec<(String, String)>,
}

/// Compare each project's description with its repository's.
#[must_use]
pub fn reconcile(projects: &[Project], forges: &dyn Forges) -> Reconciled {
    let mut result = Reconciled::default();
    for (index, project) in projects.iter().enumerate() {
        let Some(source) = source(project) else {
            result.by_hand.push(project.name.clone());
            continue;
        };
        let (name, description) = match forges.read(&source) {
            Ok(read) => read,
            Err(reason) => {
                result.unreadable.push((project.name.clone(), reason));
                continue;
            }
        };
        if !name.is_empty() && name != project.name {
            result.renamed.push((project.name.clone(), name));
        }
        let description = description.trim();
        if description.is_empty() {
            result.unreadable.push((
                project.name.clone(),
                "the repository has no description".to_owned(),
            ));
        } else if description != project.description {
            result.updates.insert(index, description.to_owned());
            result.changed.push((
                project.name.clone(),
                project.description.clone(),
                description.to_owned(),
            ));
        }
    }
    result
}

/// Every repository `rad ls` shows and every repository of the register's
/// GitHub owners, as `(source, name)`; and what could not be listed.
#[must_use]
pub fn discover(projects: &[Project], forges: &dyn Forges) -> (Vec<(Source, String)>, Vec<String>) {
    let mut found = Vec::new();
    let mut failures = Vec::new();
    match forges.rad_list() {
        Ok(rids) => {
            for rid in rids {
                let source = Source::Rad(rid);
                let name = forges
                    .read(&source)
                    .map_or_else(|_| "unreadable".to_owned(), |(name, _)| name);
                found.push((source, name));
            }
        }
        Err(err) => failures.push(format!("Radicle: {err}")),
    }
    let owners: BTreeSet<String> = projects
        .iter()
        .flat_map(identities)
        .filter_map(|source| match source {
            Source::Github(name) => name.split('/').next().map(str::to_ascii_lowercase),
            Source::Rad(_) => None,
        })
        .collect();
    for owner in owners {
        match forges.github_list(&owner) {
            Ok(mut repos) => {
                repos.sort();
                found.extend(
                    repos
                        .into_iter()
                        .map(|(full_name, name, _)| (Source::Github(full_name), name)),
                );
            }
            Err(err) => failures.push(format!("GitHub {owner}: {err}")),
        }
    }
    (found, failures)
}

/// The repositories found that no project in the register names.
#[must_use]
pub fn unlisted(projects: &[Project], found: &[(Source, String)]) -> Vec<(Source, String)> {
    let known: HashSet<Source> = projects.iter().flat_map(identities).collect();
    found
        .iter()
        .filter(|(source, _)| !known.contains(source))
        .cloned()
        .collect()
}

/// The report, one line each.
#[must_use]
pub fn report(
    result: &Reconciled,
    missing: &[(Source, String)],
    failures: &[String],
) -> Vec<String> {
    let mut lines = vec![format!("{} descriptions changed", result.changed.len())];
    lines.extend(
        result.changed.iter().map(|(name, old, new)| {
            format!("  {name}: {} -> {}", toml_string(old), toml_string(new))
        }),
    );
    if !result.unreadable.is_empty() {
        lines.push("could not read the description of:".to_owned());
        lines.extend(
            result
                .unreadable
                .iter()
                .map(|(name, reason)| format!("  {name}: {reason}")),
        );
    }
    if !result.by_hand.is_empty() {
        lines.push(format!(
            "kept by hand, with no repository to read: {}",
            result.by_hand.join(", ")
        ));
    }
    if !result.renamed.is_empty() {
        lines.push("named differently in the repository:".to_owned());
        lines.extend(
            result
                .renamed
                .iter()
                .map(|(name, repo)| format!("  {name} is \"{repo}\" in its repository")),
        );
    }
    if !missing.is_empty() {
        lines.push("repositories not in the register:".to_owned());
        lines.extend(
            missing
                .iter()
                .map(|(source, name)| format!("  {source} ({name})")),
        );
    }
    if !failures.is_empty() {
        lines.push("could not list every repository, so some may be missing above:".to_owned());
        lines.extend(failures.iter().map(|failure| format!("  {failure}")));
    }
    lines
}

/// Bring the register at `path` up to date from the forges; the report and an
/// exit code. Everything is read and checked before the file is written, so a
/// problem leaves it as it was.
#[must_use]
pub fn refresh(path: &Path, forges: &dyn Forges) -> (Vec<String>, i32) {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(err) => return (vec![format!("{} cannot be read: {err}", path.display())], 1),
    };
    let Ok(text) = String::from_utf8(bytes) else {
        return (vec![format!("{} is not valid UTF-8", path.display())], 1);
    };
    let projects = match parse(&text) {
        Ok(projects) => projects,
        Err(Problems(problems)) => return (problems, 1),
    };
    let result = reconcile(&projects, forges);
    let new_text = match rewrite(&text, &result.updates) {
        Ok(new_text) => new_text,
        Err(problem) => return (vec![problem], 1),
    };
    let (found, failures) = discover(&projects, forges);
    let lines = report(&result, &unlisted(&projects, &found), &failures);
    if new_text != text
        && let Err(problem) = replace(path, &text, &new_text)
    {
        return (vec![problem], 1);
    }
    (lines, 0)
}

/// Put `new_text` in place of `old_text` at `path`, whole or not at all: refuse
/// if the file is no longer `old_text`, and write a sibling of the file that is
/// renamed over it.
fn replace(path: &Path, old_text: &str, new_text: &str) -> Result<(), String> {
    let cannot = |err: &dyn Display| format!("{} cannot be written: {err}", path.display());
    match fs::read(path) {
        Ok(now) if now == old_text.as_bytes() => {}
        Ok(_) => {
            return Err(format!(
                "{} changed while the descriptions were being read; run register descriptions again",
                path.display()
            ));
        }
        Err(err) => return Err(format!("{} cannot be read: {err}", path.display())),
    }
    // A symlinked register keeps its link: the file it points at is replaced.
    let target = fs::canonicalize(path).map_err(|e| cannot(&e))?;
    let permissions = fs::metadata(&target).map_err(|e| cannot(&e))?.permissions();
    let parent = target.parent().unwrap_or(Path::new("/"));
    let mut file = NamedTempFile::new_in(parent).map_err(|e| cannot(&e))?;
    file.write_all(new_text.as_bytes())
        .map_err(|e| cannot(&e))?;
    file.as_file()
        .set_permissions(permissions)
        .map_err(|e| cannot(&e))?;
    file.persist(&target).map_err(|e| cannot(&e.error))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::collections::HashMap;
    use std::fs;
    use std::path::PathBuf;
    use std::rc::Rc;

    use tempfile::TempDir;
    use toml::Table;

    use super::*;
    use crate::forges::{Listing, Live};
    use crate::register::{Group, Home, Kind, Repository, Status};

    const REGISTER: &str = r#"# The register.

# WeForge

[[project]]
name = "weforge"
description = "WeForge client and seed services"
group = "weforge"
status = "active"
homes = [{ kind = "weforge", url = "https://weforge.build/nodes/seed.weforge.build/rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr" }]

[[project]]
name = "weforge-infra"
description = "Old words"
group = "weforge"
status = "active"
homes = []
repository = "rad:z4UfkCMB1pmskpWMQUutj8yr7aLF3"
note = "private on WeForge"
"#;

    const WEFORGE: &str = "rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr";
    const INFRA: &str = "rad:z4UfkCMB1pmskpWMQUutj8yr7aLF3";

    /// A fake read: `(name, description)` or why it fails.
    type Read<'a> = Result<(&'a str, &'a str), &'a str>;

    /// Forges answering from maps; what is not in them cannot be read.
    struct Fake {
        reads: HashMap<Source, Result<(String, String), String>>,
        rad: Result<Vec<String>, String>,
        github: HashMap<String, Result<Listing, String>>,
        /// A file whose contents each listing records, to see when it is written.
        watch: Option<PathBuf>,
        /// A file and the text it is given when a listing is read, as a hand edit would.
        edit: Option<(PathBuf, String)>,
        seen: RefCell<Vec<String>>,
    }

    fn fake() -> Fake {
        Fake {
            reads: HashMap::new(),
            rad: Ok(Vec::new()),
            github: HashMap::new(),
            watch: None,
            edit: None,
            seen: RefCell::default(),
        }
    }

    impl Fake {
        fn reads(mut self, reads: &[(Source, Read)]) -> Self {
            for (source, answer) in reads {
                let answer = answer
                    .map(|(name, description)| (name.to_owned(), description.to_owned()))
                    .map_err(str::to_owned);
                self.reads.insert(source.clone(), answer);
            }
            self
        }
    }

    impl Forges for Fake {
        fn read(&self, source: &Source) -> Result<(String, String), String> {
            self.reads
                .get(source)
                .cloned()
                .unwrap_or_else(|| Err(format!("{source} is not in the fake")))
        }

        fn rad_list(&self) -> Result<Vec<String>, String> {
            if let Some(path) = &self.watch {
                self.seen
                    .borrow_mut()
                    .push(fs::read_to_string(path).unwrap());
            }
            if let Some((path, text)) = &self.edit {
                fs::write(path, text).unwrap();
            }
            self.rad.clone()
        }

        fn github_list(&self, owner: &str) -> Result<Listing, String> {
            self.github.get(owner).cloned().unwrap_or(Ok(Vec::new()))
        }
    }

    fn rad(rid: &str) -> Source {
        Source::Rad(rid.into())
    }

    fn github(name: &str) -> Source {
        Source::Github(name.into())
    }

    fn project(
        name: &str,
        homes: &[(Kind, &str)],
        repository: Option<Repository>,
        description: &str,
    ) -> Project {
        Project {
            name: name.into(),
            description: description.into(),
            group: Group::Earlier,
            status: Status::Active,
            homes: homes
                .iter()
                .map(|(kind, url)| Home {
                    kind: *kind,
                    url: (*url).into(),
                })
                .collect(),
            note: Some("a note".into()),
            repository,
        }
    }

    fn with_rid(name: &str, rid: &str, description: &str) -> Project {
        project(name, &[], Some(Repository::Rad(rid.into())), description)
    }

    fn updates(pairs: &[(usize, &str)]) -> BTreeMap<usize, String> {
        pairs.iter().map(|(i, d)| (*i, (*d).to_owned())).collect()
    }

    fn descriptions_of(text: &str) -> Vec<String> {
        crate::register::parse(text)
            .unwrap()
            .into_iter()
            .map(|p| p.description)
            .collect()
    }

    // toml_string

    #[test]
    fn toml_string_round_trip() {
        for value in [
            "plain",
            "say \"hi\"",
            "back\\slash",
            "tab\there",
            "line\nbreak",
            "café — ok",
            "bell\x07",
            "del\x7f",
            "nul\0cr\r",
        ] {
            let quoted = toml_string(value);
            assert!(!quoted.contains('\n'), "{quoted}");
            let table: Table = format!("key = {quoted}\n").parse().unwrap();
            assert_eq!(table["key"].as_str(), Some(value));
        }
        assert_eq!(toml_string("bell\x07"), "\"bell\\u0007\"");
    }

    // source

    #[test]
    fn source_repository() {
        let rid = Some(Repository::Rad("rad:z4Uf".into()));
        assert_eq!(source(&project("x", &[], rid, "d")), Some(rad("rad:z4Uf")));
        let repo = Some(Repository::Github("o/x".into()));
        assert_eq!(source(&project("x", &[], repo, "d")), Some(github("o/x")));
    }

    #[test]
    fn source_weforge_home() {
        let homes = [(
            Kind::Weforge,
            "https://weforge.build/nodes/seed.weforge.build/rad:zyT4",
        )];
        assert_eq!(
            source(&project("x", &homes, None, "d")),
            Some(rad("rad:zyT4"))
        );
    }

    #[test]
    fn source_github_home() {
        let homes = [(Kind::Github, "https://github.com/tesserine/runa")];
        assert_eq!(
            source(&project("x", &homes, None, "d")),
            Some(github("tesserine/runa"))
        );
    }

    #[test]
    fn source_radicle_before_github() {
        let homes = [
            (Kind::Github, "https://github.com/pentaxis93/aiandi"),
            (
                Kind::Weforge,
                "https://weforge.build/nodes/seed.weforge.build/rad:z3Eb",
            ),
        ];
        assert_eq!(
            source(&project("x", &homes, None, "d")),
            Some(rad("rad:z3Eb"))
        );
    }

    #[test]
    fn source_site_only_has_none() {
        let homes = [(Kind::Site, "https://pentaxis93.dev")];
        assert_eq!(source(&project("x", &homes, None, "d")), None);
    }

    #[test]
    fn github_repo_forms() {
        for url in [
            "https://github.com/pentaxis93/mint",
            "https://www.github.com/pentaxis93/mint",
            "https://github.com/pentaxis93/mint/",
            "https://github.com/pentaxis93/mint.git",
            "https://github.com/pentaxis93/mint/tree/main",
        ] {
            assert_eq!(
                github_repo(url).as_deref(),
                Some("pentaxis93/mint"),
                "{url}"
            );
        }
        for url in [
            "https://gitlab.com/a/b",
            "https://github.com/pentaxis93",
            "https://github.com/pentaxis93/",
            "https://github.com/../x",
            "https://github.com/./x",
            "https://github.com/pentaxis93/..",
        ] {
            assert_eq!(github_repo(url), None, "{url}");
        }
    }

    // rewrite

    #[test]
    fn rewrite_replaces_only_that_description() {
        let new = rewrite(REGISTER, &updates(&[(1, "WeForge \"infra\"")])).unwrap();
        let (old_lines, new_lines): (Vec<_>, Vec<_>) =
            (REGISTER.lines().collect(), new.lines().collect());
        assert_eq!(old_lines.len(), new_lines.len());
        let changed: Vec<_> = (0..old_lines.len())
            .filter(|&i| old_lines[i] != new_lines[i])
            .collect();
        assert_eq!(changed.len(), 1);
        assert_eq!(
            new_lines[changed[0]],
            r#"description = "WeForge \"infra\"""#
        );
        assert_eq!(
            descriptions_of(&new),
            ["WeForge client and seed services", "WeForge \"infra\""]
        );
    }

    #[test]
    fn rewrite_no_updates_is_identity() {
        assert_eq!(rewrite(REGISTER, &BTreeMap::new()).unwrap(), REGISTER);
    }

    #[test]
    fn rewrite_refuses_to_touch_a_multiline_string() {
        let text = REGISTER.replace(
            "note = \"private on WeForge\"",
            "note = \"\"\"\ndescription = \"inside a note\"\n\"\"\"",
        );
        let err = rewrite(&text, &updates(&[(1, "New")])).unwrap_err();
        assert!(
            err.contains("would change more than the descriptions"),
            "{err}"
        );
    }

    #[test]
    fn rewrite_multiline_note_refused() {
        // The note comes before the description line it imitates.
        let text = REGISTER.replace(
            "name = \"weforge\"\n",
            "name = \"weforge\"\nnote = \"\"\"\n  description = \"x\"\n\"\"\"\n",
        );
        let err = rewrite(&text, &updates(&[(0, "New")])).unwrap_err();
        assert!(
            err.starts_with("rewriting the descriptions would change more than the descriptions"),
            "{err}"
        );
    }

    #[test]
    fn rewrite_refuses_multiline_description() {
        let text = REGISTER.replace(
            "description = \"Old words\"",
            "description = \"\"\"Old\nwords\"\"\"",
        );
        let err = rewrite(&text, &updates(&[(1, "New")])).unwrap_err();
        assert_eq!(
            err,
            "project 2: its description is not a one-line string; write it as description = \"...\""
        );
    }

    #[test]
    fn rewrite_missing_description_line() {
        let text = REGISTER.replace("description = \"Old words\"\n", "");
        let err = rewrite(&text, &updates(&[(1, "New")])).unwrap_err();
        assert!(err.starts_with("project 2: "), "{err}");
    }

    #[test]
    fn rewrite_commented_header() {
        let text = REGISTER.replace("[[project]]", "[[project]]  # note");
        let new = rewrite(&text, &updates(&[(1, "New")])).unwrap();
        assert_eq!(new, text.replace("\"Old words\"", "\"New\""));
    }

    #[test]
    fn rewrite_crlf() {
        let text = REGISTER.replace('\n', "\r\n");
        let new = rewrite(&text, &updates(&[(1, "New")])).unwrap();
        assert_eq!(new, text.replace("\"Old words\"", "\"New\""));
        assert_eq!(new.matches('\n').count(), new.matches("\r\n").count());
    }

    #[test]
    fn rewrite_keeps_indent_and_trailing_comment() {
        let text = REGISTER.replace(
            "description = \"Old words\"",
            "  description = 'Old # words'  # from the repository",
        );
        let new = rewrite(&text, &updates(&[(1, "New")])).unwrap();
        assert_eq!(new, text.replace("'Old # words'", "\"New\""));
    }

    // reconcile, unlisted, report

    #[test]
    fn reconcile_changed_unchanged_and_by_hand() {
        let projects = [
            with_rid("a", "rad:za", "Same"),
            with_rid("b", "rad:zb", "Old"),
            project("c", &[(Kind::Site, "https://c.example")], None, "d"),
        ];
        let forges = fake().reads(&[
            (rad("rad:za"), Ok(("a", "Same"))),
            (rad("rad:zb"), Ok(("b", "New"))),
        ]);
        let result = reconcile(&projects, &forges);
        assert_eq!(result.updates, updates(&[(1, "New")]));
        assert_eq!(result.changed, [("b".into(), "Old".into(), "New".into())]);
        assert_eq!(result.by_hand, ["c"]);
        assert!(result.unreadable.is_empty() && result.renamed.is_empty());
    }

    #[test]
    fn reconcile_unreadable_and_empty() {
        let projects = [
            with_rid("a", "rad:za", "Old"),
            with_rid("b", "rad:zb", "Old"),
            with_rid("c", "rad:zc", "Old"),
        ];
        let forges = fake().reads(&[
            (rad("rad:za"), Err("not in storage")),
            (rad("rad:zb"), Ok(("b", ""))),
            (rad("rad:zc"), Ok(("c", " \n "))),
        ]);
        let result = reconcile(&projects, &forges);
        assert!(result.updates.is_empty());
        let none = "the repository has no description".to_owned();
        assert_eq!(
            result.unreadable,
            [
                ("a".into(), "not in storage".into()),
                ("b".into(), none.clone()),
                ("c".into(), none)
            ]
        );
    }

    #[test]
    fn reconcile_trims() {
        let projects = [
            with_rid("a", "rad:za", "Old"),
            with_rid("b", "rad:zb", "Same"),
        ];
        let forges = fake().reads(&[
            (rad("rad:za"), Ok(("a", "  New  "))),
            (rad("rad:zb"), Ok(("b", "Same\n"))),
        ]);
        let result = reconcile(&projects, &forges);
        assert_eq!(result.updates, updates(&[(0, "New")]));
        assert_eq!(result.changed, [("a".into(), "Old".into(), "New".into())]);
    }

    #[test]
    fn reconcile_name_differs() {
        let projects = [with_rid("weforge-docket", "rad:zd", "Loop")];
        let forges = fake().reads(&[(rad("rad:zd"), Ok(("docket", "Loop")))]);
        assert_eq!(
            reconcile(&projects, &forges).renamed,
            [("weforge-docket".into(), "docket".into())]
        );
    }

    #[test]
    fn unlisted_repositories() {
        let projects = [
            with_rid("a", "rad:za", "d"),
            project("b", &[(Kind::Github, "https://github.com/o/b")], None, "d"),
        ];
        let found = [
            (rad("rad:za"), "a".to_owned()),
            (rad("rad:zn"), "new-one".to_owned()),
            (github("o/b"), "b".to_owned()),
            (github("o/c"), "c".to_owned()),
        ];
        assert_eq!(
            unlisted(&projects, &found),
            [
                (rad("rad:zn"), "new-one".to_owned()),
                (github("o/c"), "c".to_owned())
            ]
        );
    }

    #[test]
    fn unlisted_by_any_home_and_case() {
        let homes = [
            (
                Kind::Weforge,
                "https://weforge.build/nodes/seed.weforge.build/rad:zw",
            ),
            (Kind::Github, "https://github.com/Pentaxis93/X"),
        ];
        let projects = [
            project("x", &homes, None, "d"),
            project("y", &[], Some(Repository::Github("o/Y".into())), "d"),
        ];
        let found = [
            (rad("rad:zw"), "x".to_owned()),
            (github("pentaxis93/x"), "x".to_owned()),
            (github("O/y"), "y".to_owned()),
            (github("pentaxis93/z"), "z".to_owned()),
        ];
        assert_eq!(
            unlisted(&projects, &found),
            [(github("pentaxis93/z"), "z".to_owned())]
        );
    }

    #[test]
    fn report_keeps_a_changed_description_on_one_line() {
        let result = Reconciled {
            changed: vec![("b".into(), "Old".into(), "two\nlines, \"quoted\"".into())],
            ..Reconciled::default()
        };
        assert_eq!(
            report(&result, &[], &[])[1],
            "  b: \"Old\" -> \"two\\nlines, \\\"quoted\\\"\""
        );
    }

    #[test]
    fn report_names_everything() {
        let result = Reconciled {
            updates: updates(&[(0, "New")]),
            changed: vec![("b".into(), "Old".into(), "New".into())],
            unreadable: vec![("a".into(), "not in storage".into())],
            by_hand: vec!["c".into(), "d".into()],
            renamed: vec![("weforge-docket".into(), "docket".into())],
        };
        let lines = report(
            &result,
            &[(github("o/c"), "c".into()), (rad("rad:zn"), "n".into())],
            &["GitHub o: rate limited".into()],
        );
        assert_eq!(
            lines,
            [
                "1 descriptions changed",
                "  b: \"Old\" -> \"New\"",
                "could not read the description of:",
                "  a: not in storage",
                "kept by hand, with no repository to read: c, d",
                "named differently in the repository:",
                "  weforge-docket is \"docket\" in its repository",
                "repositories not in the register:",
                "  github o/c (c)",
                "  rad rad:zn (n)",
                "could not list every repository, so some may be missing above:",
                "  GitHub o: rate limited",
            ]
        );
        assert_eq!(
            report(&Reconciled::default(), &[], &[]),
            ["0 descriptions changed"]
        );
    }

    // discover

    #[test]
    fn discover_lists_radicle_and_each_owner() {
        let projects = [
            project("b", &[(Kind::Github, "https://github.com/O/b")], None, "d"),
            project("c", &[], Some(Repository::Github("o/c".into())), "d"),
            project("p", &[], Some(Repository::Github("p/x".into())), "d"),
        ];
        let mut forges = fake().reads(&[(rad("rad:za"), Ok(("a", "A")))]);
        forges.rad = Ok(vec!["rad:za".into(), "rad:zb".into()]);
        let listing = |names: &[(&str, &str)]| -> Result<Listing, String> {
            Ok(names
                .iter()
                .map(|(full, name)| ((*full).into(), (*name).into(), String::new()))
                .collect())
        };
        forges
            .github
            .insert("o".into(), listing(&[("o/c", "c"), ("o/b", "b")]));
        forges.github.insert("p".into(), Err("rate limited".into()));
        let (found, failures) = discover(&projects, &forges);
        assert_eq!(
            found,
            [
                (rad("rad:za"), "a".to_owned()),
                (rad("rad:zb"), "unreadable".to_owned()),
                (github("o/b"), "b".to_owned()),
                (github("o/c"), "c".to_owned()),
            ]
        );
        assert_eq!(failures, ["GitHub p: rate limited"]);
    }

    #[test]
    fn discovery_failures_are_reported() {
        let mut forges = fake();
        forges.rad = Err("cannot run rad: No such file or directory".into());
        forges.github.insert("o".into(), Err("rate limited".into()));
        let projects = [project(
            "b",
            &[(Kind::Github, "https://github.com/o/b")],
            None,
            "d",
        )];
        let (found, failures) = discover(&projects, &forges);
        assert!(found.is_empty());
        assert_eq!(
            failures,
            [
                "Radicle: cannot run rad: No such file or directory",
                "GitHub o: rate limited"
            ]
        );
        let text = report(&Reconciled::default(), &[], &failures).join("\n");
        assert!(text.contains("could not list"), "{text}");
        assert!(text.contains("rate limited"), "{text}");
    }

    #[test]
    fn github_listed_once_per_owner() {
        let calls = Rc::new(Cell::new(0));
        let counted = Rc::clone(&calls);
        let body = r#"[{"full_name": "o/a", "name": "a", "description": "A"},
                       {"full_name": "o/b", "name": "b", "description": "B"}]
200"#;
        let live = Live::with_runner(Box::new(move |program, _| {
            if program == "curl" {
                counted.set(counted.get() + 1);
                Ok((0, body.to_owned()))
            } else {
                Ok((0, String::new()))
            }
        }));
        let projects = [
            project(
                "a",
                &[(Kind::Github, "https://github.com/o/a")],
                None,
                "Old",
            ),
            project("b", &[], Some(Repository::Github("O/b".into())), "B"),
        ];
        let result = reconcile(&projects, &live);
        assert_eq!(result.updates, updates(&[(0, "A")]));
        assert!(result.unreadable.is_empty(), "{:?}", result.unreadable);
        let (found, failures) = discover(&projects, &live);
        assert_eq!(found.len(), 2);
        assert!(failures.is_empty(), "{failures:?}");
        assert_eq!(calls.get(), 1);
    }

    // refresh

    fn register_file(text: &str) -> (TempDir, PathBuf) {
        let tmp = TempDir::new().unwrap();
        let path = tmp.path().join("projects.toml");
        fs::write(&path, text).unwrap();
        (tmp, path)
    }

    fn infra_renewed() -> Fake {
        fake().reads(&[
            (rad(INFRA), Ok(("weforge-infra", "New"))),
            (
                rad(WEFORGE),
                Ok(("weforge", "WeForge client and seed services")),
            ),
        ])
    }

    #[test]
    fn refresh_rewrite_problem_is_reported_and_nothing_written() {
        // A one-line description, even a literal string, is rewritten; a multi-line one is refused.
        let text = REGISTER.replace(
            "description = \"Old words\"",
            "description = \"\"\"Old\nwords\"\"\"",
        );
        let (_tmp, path) = register_file(&text);
        let (lines, code) = refresh(&path, &infra_renewed());
        assert_eq!(code, 1);
        assert!(lines.join("\n").contains("project 2"), "{lines:?}");
        assert_eq!(fs::read_to_string(&path).unwrap(), text);
    }

    #[test]
    fn refresh_multiline_note_leaves_the_file() {
        let text = REGISTER.replace(
            "note = \"private on WeForge\"",
            "note = \"\"\"\ndescription = \"inside a note\"\n\"\"\"",
        );
        let (_tmp, path) = register_file(&text);
        let (lines, code) = refresh(&path, &infra_renewed());
        assert_eq!(code, 1, "{lines:?}");
        assert_eq!(fs::read_to_string(&path).unwrap(), text);
    }

    #[test]
    fn refresh_parse_problem_is_reported_and_nothing_written() {
        let text = REGISTER.replace("repository = ", "stars = 1\nrepository = ");
        let (_tmp, path) = register_file(&text);
        let (lines, code) = refresh(&path, &infra_renewed());
        assert_eq!(code, 1);
        assert!(lines.join("\n").contains("`stars`"), "{lines:?}");
        assert_eq!(fs::read_to_string(&path).unwrap(), text);
    }

    #[test]
    fn refresh_writes_after_discovery() {
        let (_tmp, path) = register_file(REGISTER);
        let mut forges = infra_renewed();
        forges.watch = Some(path.clone());
        let (lines, code) = refresh(&path, &forges);
        assert_eq!(code, 0, "{lines:?}");
        assert_eq!(*forges.seen.borrow(), [REGISTER]);
        assert_eq!(
            lines[..2],
            [
                "1 descriptions changed",
                "  weforge-infra: \"Old words\" -> \"New\""
            ]
        );
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            REGISTER.replace("\"Old words\"", "\"New\"")
        );
    }

    #[test]
    fn refresh_refuses_a_register_changed_while_reading() {
        let (_tmp, path) = register_file(REGISTER);
        let edited = REGISTER.replace("# The register.", "# The register, edited.");
        let mut forges = infra_renewed();
        forges.edit = Some((path.clone(), edited.clone()));
        let (lines, code) = refresh(&path, &forges);
        assert_eq!(code, 1, "{lines:?}");
        assert_eq!(
            lines,
            [format!(
                "{} changed while the descriptions were being read; run register descriptions again",
                path.display()
            )]
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), edited);
    }

    #[cfg(unix)]
    #[test]
    fn refresh_keeps_the_permissions_of_the_register() {
        use std::os::unix::fs::PermissionsExt;

        let (_tmp, path) = register_file(REGISTER);
        fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
        let (lines, code) = refresh(&path, &infra_renewed());
        assert_eq!(code, 0, "{lines:?}");
        assert!(fs::read_to_string(&path).unwrap().contains("\"New\""));
        let mode = fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o640);
    }

    #[cfg(unix)]
    #[test]
    fn refresh_writes_through_a_symlinked_register() {
        let (tmp, target) = register_file(REGISTER);
        let link = tmp.path().join("link.toml");
        std::os::unix::fs::symlink(&target, &link).unwrap();
        let (lines, code) = refresh(&link, &infra_renewed());
        assert_eq!(code, 0, "{lines:?}");
        assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
        assert_eq!(
            fs::read_to_string(&target).unwrap(),
            REGISTER.replace("\"Old words\"", "\"New\"")
        );
    }

    #[test]
    fn refresh_forge_failures_are_report_lines() {
        let (_tmp, path) = register_file(REGISTER);
        let mut forges = fake();
        forges.rad = Err("cannot run rad: gone".into());
        let (lines, code) = refresh(&path, &forges);
        assert_eq!(code, 0, "{lines:?}");
        assert_eq!(lines[0], "0 descriptions changed");
        assert!(
            lines.contains(&"  Radicle: cannot run rad: gone".to_owned()),
            "{lines:?}"
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), REGISTER);
    }

    #[test]
    fn refresh_one_failing_read_still_refreshes_the_rest() {
        let (_tmp, path) = register_file(REGISTER);
        let forges = fake().reads(&[
            (rad(INFRA), Ok(("weforge-infra", "New"))),
            (rad(WEFORGE), Err("cannot run rad: gone")),
        ]);
        let (lines, code) = refresh(&path, &forges);
        assert_eq!(code, 0, "{lines:?}");
        assert!(
            lines.contains(&"  weforge: cannot run rad: gone".to_owned()),
            "{lines:?}"
        );
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            REGISTER.replace("\"Old words\"", "\"New\"")
        );
    }

    #[test]
    fn refresh_unreadable_file() {
        let tmp = TempDir::new().unwrap();
        let (lines, code) = refresh(&tmp.path().join("projects.toml"), &fake());
        assert_eq!(code, 1);
        assert!(lines[0].contains("projects.toml"), "{lines:?}");
        let path = tmp.path().join("projects.toml");
        fs::write(&path, b"\xff\xfe").unwrap();
        let (lines, code) = refresh(&path, &fake());
        assert_eq!(
            (lines, code),
            (vec![format!("{} is not valid UTF-8", path.display())], 1)
        );
    }
}
