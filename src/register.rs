//! The register: `projects.toml` parsed into typed projects and validated.

use std::collections::HashMap;

use serde::Deserialize;
use serde::de::DeserializeOwned;
use toml::{Table, Value};

use crate::Problems;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Group {
    Weforge,
    Pentaxis93,
    Tesserine,
    Earlier,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Active,
    Attic,
    Retired,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Weforge,
    Github,
    Site,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Home {
    pub kind: Kind,
    pub url: String,
}

/// Where a repository with no public home lives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Repository {
    /// `rad:z…`
    Rad(String),
    /// `owner/name`
    Github(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Project {
    pub name: String,
    pub description: String,
    pub group: Group,
    pub status: Status,
    pub homes: Vec<Home>,
    pub note: Option<String>,
    pub repository: Option<Repository>,
}

impl Group {
    #[must_use]
    pub fn heading(self) -> &'static str {
        match self {
            Group::Weforge => "WeForge",
            Group::Pentaxis93 => "pentaxis93",
            Group::Tesserine => "Tesserine",
            Group::Earlier => "Earlier",
        }
    }

    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Group::Weforge => "weforge",
            Group::Pentaxis93 => "pentaxis93",
            Group::Tesserine => "tesserine",
            Group::Earlier => "earlier",
        }
    }
}

impl Status {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Active => "active",
            Status::Attic => "attic",
            Status::Retired => "retired",
        }
    }
}

impl Kind {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Weforge => "weforge",
            Kind::Github => "github",
            Kind::Site => "site",
        }
    }
}

/// The fields of a `[[project]]`; the first five are required.
const FIELDS: [&str; 7] = [
    "name",
    "description",
    "group",
    "status",
    "homes",
    "note",
    "repository",
];
const REQUIRED: usize = 5;

/// `rad:z` then one or more base58 characters.
#[must_use]
pub fn is_rid(s: &str) -> bool {
    s.strip_prefix("rad:z").is_some_and(|id| {
        let base58 =
            |c| matches!(c, '1'..='9' | 'A'..='H' | 'J'..='N' | 'P'..='Z' | 'a'..='k' | 'm'..='z');
        !id.is_empty() && id.chars().all(base58)
    })
}

fn is_text(s: &str) -> bool {
    !s.trim().is_empty()
}

fn url_problem(home: &Home) -> Option<&'static str> {
    let url = &home.url;
    let Some(rest) = url.strip_prefix("https://") else {
        return Some("must start with https://");
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if host.is_empty() || url.contains(char::is_whitespace) {
        Some("is not a valid link (no host, or whitespace)")
    } else if home.kind == Kind::Weforge
        && !url
            .strip_prefix("https://weforge.build/nodes/seed.weforge.build/")
            .is_some_and(is_rid)
    {
        Some(
            "is not an Explorer repository page (https://weforge.build/nodes/seed.weforge.build/rad:<rid>)",
        )
    } else {
        None
    }
}

fn parse_repository(s: &str) -> Option<Repository> {
    if is_rid(s) {
        return Some(Repository::Rad(s.to_owned()));
    }
    let path = s.strip_prefix("github:")?;
    let (owner, name) = path.split_once('/')?;
    let part = |p: &str| {
        !matches!(p, "" | "." | "..") && !p.contains('/') && !p.contains(char::is_whitespace)
    };
    (part(owner) && part(name)).then(|| Repository::Github(path.to_owned()))
}

/// The field `key` of `raw` as a `T`; `None`, with the problem in `found`, if
/// it has the wrong type or value, and `None` if it is absent.
fn field<T: DeserializeOwned>(raw: &Table, key: &str, found: &mut Vec<String>) -> Option<T> {
    let value = raw.get(key)?.clone();
    value
        .try_into()
        .map_err(|e: toml::de::Error| found.push(format!("{key}: {}", e.message())))
        .ok()
}

/// One `[[project]]` table checked field by field: every problem, or the project.
fn project(raw: &Table) -> Result<Project, Vec<String>> {
    let mut found: Vec<String> = raw
        .keys()
        .filter(|key| !FIELDS.contains(&key.as_str()))
        .map(|key| format!("unknown field `{key}`"))
        .collect();
    for key in &FIELDS[..REQUIRED] {
        if !raw.contains_key(*key) {
            found.push(format!("missing field `{key}`"));
        }
    }
    let name: Option<String> = field(raw, "name", &mut found);
    let description: Option<String> = field(raw, "description", &mut found);
    let group: Option<Group> = field(raw, "group", &mut found);
    let status: Option<Status> = field(raw, "status", &mut found);
    let listed: Option<Vec<Value>> = field(raw, "homes", &mut found);
    let note: Option<String> = field(raw, "note", &mut found);
    let repository: Option<String> = field(raw, "repository", &mut found);

    let texts = [
        ("name", name.as_ref()),
        ("description", description.as_ref()),
        ("note", note.as_ref()),
    ];
    for (key, text) in texts {
        if text.is_some_and(|t| !is_text(t)) {
            found.push(format!("{key} must not be empty"));
        }
    }
    let mut homes = Vec::new();
    for (number, value) in (1..).zip(listed.iter().flatten()) {
        match value.clone().try_into::<Home>() {
            Ok(home) => {
                if let Some(problem) = url_problem(&home) {
                    found.push(format!("home {number}: url \"{}\" {problem}", home.url));
                }
                homes.push(home);
            }
            Err(e) => found.push(format!("home {number}: {}", e.message())),
        }
    }
    if listed.as_ref().is_some_and(Vec::is_empty) && !raw.contains_key("note") {
        found.push("no homes and no note saying why".to_owned());
    }
    let parsed = repository.as_deref().map(parse_repository);
    if parsed == Some(None) {
        found.push("repository must be rad:<id> or github:<owner>/<name>".to_owned());
    }
    if repository.is_some()
        && homes
            .iter()
            .any(|h| matches!(h.kind, Kind::Weforge | Kind::Github))
    {
        found.push("repository is only for an entry with no weforge or github home".to_owned());
    }
    let repository = parsed.flatten();
    match (name, description, group, status) {
        (Some(name), Some(description), Some(group), Some(status))
            if found.is_empty() && listed.is_some() =>
        {
            Ok(Project {
                name,
                description,
                group,
                status,
                homes,
                note,
                repository,
            })
        }
        _ => Err(found),
    }
}

/// How a problem names its entry: by name and group when they can be told, else `unnamed`.
fn label(raw: &Table) -> String {
    let name = raw
        .get("name")
        .and_then(Value::as_str)
        .filter(|n| is_text(n));
    let group = raw
        .get("group")
        .and_then(Value::as_str)
        .filter(|g| Value::String((*g).to_owned()).try_into::<Group>().is_ok());
    match (name, group) {
        (Some(name), Some(group)) => format!("\"{name}\", group {group}"),
        (Some(name), None) => format!("\"{name}\""),
        _ => "unnamed".to_owned(),
    }
}

/// A TOML syntax error in `text` on one line: where it is and what is wrong.
fn syntax_problem(text: &str, err: &toml::de::Error) -> String {
    let message = err
        .message()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let Some(before) = err.span().and_then(|span| text.get(..span.start)) else {
        return format!("projects.toml is not valid TOML: {message}");
    };
    let line = before.matches('\n').count() + 1;
    let column = before
        .rsplit('\n')
        .next()
        .unwrap_or_default()
        .chars()
        .count()
        + 1;
    format!("projects.toml is not valid TOML at line {line}, column {column}: {message}")
}

/// Parse and validate the register, reporting every problem.
///
/// # Errors
///
/// Returns every problem found in `text`, one line each.
pub fn parse(text: &str) -> Result<Vec<Project>, Problems> {
    let table: Table = text
        .parse()
        .map_err(|e| Problems(vec![syntax_problem(text, &e)]))?;
    let mut problems: Vec<String> = table
        .keys()
        .filter(|key| *key != "project")
        .map(|key| format!("unknown top-level key \"{key}\""))
        .collect();
    let entries = match table.get("project") {
        None => &[][..],
        Some(Value::Array(entries)) => entries,
        Some(_) => {
            problems.push("project must be an array of [[project]] tables".to_owned());
            return Err(Problems(problems));
        }
    };
    if entries.is_empty() {
        problems.push("projects.toml has no [[project]] entries".to_owned());
        return Err(Problems(problems));
    }
    let mut projects = Vec::new();
    let mut first_at = HashMap::new();
    for (number, value) in (1..).zip(entries) {
        let Value::Table(raw) = value else {
            problems.push(format!("project {number}: not a table"));
            continue;
        };
        let mut found = match project(raw) {
            Ok(project) => {
                projects.push(project);
                Vec::new()
            }
            Err(found) => found,
        };
        if let (Some(Value::String(group)), Some(Value::String(name))) =
            (raw.get("group"), raw.get("name"))
        {
            let first = *first_at.entry((group, name)).or_insert(number);
            if first != number {
                found.push(format!(
                    "duplicate name in group {group}, first at project {first}"
                ));
            }
        }
        if !found.is_empty() {
            let label = label(raw);
            problems.extend(
                found
                    .into_iter()
                    .map(|p| format!("project {number} ({label}): {p}")),
            );
        }
    }
    if problems.is_empty() {
        Ok(projects)
    } else {
        Err(Problems(problems))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RID: &str = "rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr";
    const GITHUB_HOME: &str = r#"[{ kind = "github", url = "https://github.com/pentaxis93/x" }]"#;

    fn valid() -> String {
        format!(
            r#"
[[project]]
name = "weforge"
description = "An open-source forge on Radicle."
group = "weforge"
status = "active"
homes = [{{ kind = "weforge", url = "https://weforge.build/nodes/seed.weforge.build/{RID}" }},
         {{ kind = "site", url = "https://weforge.build" }}]
"#
        )
    }

    fn entry(name: &str, group: &str, status: &str, homes: &str, extra: &str) -> String {
        format!(
            "[[project]]\nname = \"{name}\"\ndescription = \"A line.\"\ngroup = \"{group}\"\n\
             status = \"{status}\"\nhomes = {homes}\n{extra}"
        )
    }

    fn simple() -> String {
        entry("x", "earlier", "active", GITHUB_HOME, "")
    }

    fn with_homes(homes: &str) -> String {
        entry("x", "earlier", "active", homes, "")
    }

    fn with_extra(extra: &str) -> String {
        entry("x", "earlier", "active", GITHUB_HOME, extra)
    }

    fn problems(text: &str) -> Vec<String> {
        match parse(text) {
            Ok(projects) => panic!("parse accepted an invalid register: {projects:?}"),
            Err(Problems(problems)) => problems,
        }
    }

    #[track_caller]
    fn assert_problem(text: &str, fragments: &[&str]) {
        let found = problems(text);
        assert!(
            found
                .iter()
                .any(|p| fragments.iter().all(|f| p.contains(f))),
            "no problem contains {fragments:?}: {found:#?}"
        );
    }

    #[test]
    fn valid_entry_parses() {
        let projects = parse(&valid()).unwrap();
        assert_eq!(
            projects,
            [Project {
                name: "weforge".into(),
                description: "An open-source forge on Radicle.".into(),
                group: Group::Weforge,
                status: Status::Active,
                homes: vec![
                    Home {
                        kind: Kind::Weforge,
                        url: format!("https://weforge.build/nodes/seed.weforge.build/{RID}")
                    },
                    Home {
                        kind: Kind::Site,
                        url: "https://weforge.build".into()
                    },
                ],
                note: None,
                repository: None,
            }]
        );
    }

    #[test]
    fn file_order_is_kept() {
        let text = ["c", "a", "b"]
            .map(|name| entry(name, "earlier", "active", GITHUB_HOME, ""))
            .concat();
        let names: Vec<_> = parse(&text).unwrap().into_iter().map(|p| p.name).collect();
        assert_eq!(names, ["c", "a", "b"]);
    }

    #[test]
    fn note_is_kept() {
        let projects = parse(&with_extra("note = \"fork\"\n")).unwrap();
        assert_eq!(projects[0].note.as_deref(), Some("fork"));
    }

    #[test]
    fn vocabulary_strings() {
        assert_eq!(Group::Weforge.heading(), "WeForge");
        assert_eq!(Group::Earlier.heading(), "Earlier");
        assert_eq!(Status::Attic.as_str(), "attic");
        assert_eq!(Kind::Github.as_str(), "github");
        assert!(Group::Weforge < Group::Earlier && Status::Active < Status::Retired);
    }

    #[test]
    fn unknown_field() {
        assert_problem(
            &format!("{}stars = 3\n", valid()),
            &[
                "project 1 (\"weforge\", group weforge)",
                "unknown field",
                "`stars`",
            ],
        );
    }

    #[test]
    fn missing_field() {
        for field in ["name", "description", "group", "status", "homes"] {
            let valid = valid();
            let kept: Vec<_> = valid
                .lines()
                .filter(|l| !(l.starts_with(field) || field == "homes" && l.starts_with(' ')))
                .collect();
            let text = kept.join("\n");
            assert_problem(&text, &["missing field", &format!("`{field}`")]);
        }
    }

    #[test]
    fn unknown_group_status_and_kind() {
        assert_problem(
            &entry("x", "misc", "active", GITHUB_HOME, ""),
            &["unknown variant", "`misc`"],
        );
        assert_problem(
            &entry("x", "earlier", "dormant", GITHUB_HOME, ""),
            &["unknown variant", "`dormant`"],
        );
        let homes = r#"[{ kind = "gitlab", url = "https://gitlab.com/x" }]"#;
        assert_problem(&with_homes(homes), &["unknown variant", "`gitlab`"]);
    }

    #[test]
    fn url_must_be_https() {
        for url in ["http://weforge.build", "weforge.build"] {
            let homes = format!(r#"[{{ kind = "site", url = "{url}" }}]"#);
            assert_problem(&with_homes(&homes), &["must start with https://"]);
        }
    }

    #[test]
    fn url_needs_host_and_no_whitespace() {
        for url in ["https://", "https:///path", "https://a b"] {
            let homes = format!(r#"[{{ kind = "site", url = "{url}" }}]"#);
            assert_problem(
                &with_homes(&homes),
                &[&format!("\"{url}\""), "not a valid link"],
            );
        }
    }

    #[test]
    fn empty_register() {
        for text in ["", "# only a comment\n"] {
            assert_problem(text, &["no [[project]] entries"]);
        }
    }

    #[test]
    fn weforge_home_must_be_explorer_page() {
        for url in [
            "https://seed.weforge.build/zyT4.git",
            "https://weforge.build/rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr",
        ] {
            let homes = format!(r#"[{{ kind = "weforge", url = "{url}" }}]"#);
            let text = entry("x", "weforge", "active", &homes, "");
            assert_problem(&text, &["not an Explorer repository page"]);
        }
    }

    #[test]
    fn repository_kinds_parse() {
        let rad = "rad:z4UfkCMB1pmskpWMQUutj8yr7aLF3";
        let text = entry(
            "x",
            "earlier",
            "active",
            "[]",
            &format!("note = \"private\"\nrepository = \"{rad}\"\n"),
        );
        assert_eq!(
            parse(&text).unwrap()[0].repository,
            Some(Repository::Rad(rad.into()))
        );
        let text = entry(
            "x",
            "earlier",
            "active",
            "[]",
            "note = \"private\"\nrepository = \"github:pentaxis93/skills-supply\"\n",
        );
        assert_eq!(
            parse(&text).unwrap()[0].repository,
            Some(Repository::Github("pentaxis93/skills-supply".into()))
        );
        assert_eq!(parse(&simple()).unwrap()[0].repository, None);
    }

    #[test]
    fn repository_format() {
        for repository in [
            "z4Uf",
            "rad:z4Uf0",
            "github:onlyowner",
            "gitlab:a/b",
            "github:./x",
            "github:../x",
            "github:a/..",
        ] {
            let text = entry(
                "x",
                "earlier",
                "active",
                "[]",
                &format!("note = \"n\"\nrepository = \"{repository}\"\n"),
            );
            assert_problem(&text, &["repository must be"]);
        }
    }

    #[test]
    fn repository_with_a_forge_home() {
        let text = with_extra("repository = \"github:pentaxis93/x\"\n");
        assert_problem(
            &text,
            &["repository is only for an entry with no weforge or github home"],
        );
    }

    #[test]
    fn no_homes_needs_note() {
        assert_problem(&with_homes("[]"), &["no homes and no note"]);
        let text = entry(
            "x",
            "earlier",
            "active",
            "[]",
            "note = \"private on WeForge\"\n",
        );
        let projects = parse(&text).unwrap();
        assert!(projects[0].homes.is_empty());
        assert_eq!(projects[0].note.as_deref(), Some("private on WeForge"));
    }

    #[test]
    fn duplicate_name_in_group() {
        let commons = |group| entry("commons", group, "active", GITHUB_HOME, "");
        assert_problem(
            &(commons("earlier") + &commons("earlier")),
            &[
                "project 2",
                "duplicate name in group earlier, first at project 1",
            ],
        );
        assert_eq!(
            parse(&(commons("earlier") + &commons("tesserine")))
                .unwrap()
                .len(),
            2
        );
    }

    #[test]
    fn duplicate_reported_beside_other_problems() {
        let commons = |extra| entry("commons", "earlier", "active", GITHUB_HOME, extra);
        let text = commons("") + &commons("stars = 1\n");
        assert_problem(
            &text,
            &[
                "project 2",
                "duplicate name in group earlier, first at project 1",
            ],
        );
        assert_problem(&text, &["project 2", "unknown field", "`stars`"]);
    }

    #[test]
    fn wrong_types() {
        let cases = [
            (simple().replace("name = \"x\"", "name = 5"), "invalid type"),
            (with_homes("\"x\""), "invalid type"),
            (with_homes(r#"[{ kind = "github" }]"#), "missing field"),
            (
                with_homes(r#"[{ kind = "github", url = "https://github.com/a", label = "x" }]"#),
                "unknown field",
            ),
            (with_extra("note = 3\n"), "invalid type"),
        ];
        for (text, fragment) in cases {
            assert_problem(&text, &[fragment]);
        }
    }

    #[test]
    fn every_problem_in_an_entry() {
        let homes = r#"[{ kind = "site", url = "https://x.example" },
                        { kind = "gitlab", url = "https://gitlab.com/x" }]"#;
        let found = problems(&entry("x", "misc", "active", homes, "stars = 1\n"));
        let expected = [
            "unknown field `stars`",
            "group: unknown variant `misc`",
            "home 2: unknown variant `gitlab`",
        ];
        assert_eq!(found.len(), expected.len(), "{found:#?}");
        for (problem, fragment) in found.iter().zip(expected) {
            assert!(problem.starts_with("project 1 (\"x\"): "), "{problem}");
            assert!(problem.contains(fragment), "{problem}");
        }
    }

    #[test]
    fn blank_text_is_empty() {
        assert_problem(
            &entry("  ", "earlier", "active", GITHUB_HOME, ""),
            &["name must not be empty"],
        );
        assert_problem(&with_extra("note = \"\"\n"), &["note must not be empty"]);
    }

    #[test]
    fn label_names_entry_with_bad_group() {
        let found = problems(&entry("mint", "misc", "active", GITHUB_HOME, ""));
        assert!(found[0].starts_with("project 1 (\"mint\"):"), "{found:?}");
    }

    #[test]
    fn label_is_unnamed_without_a_usable_name() {
        let text = simple().replace("name = \"x\"", "name = 5");
        let found = problems(&text);
        assert!(found[0].starts_with("project 1 (unnamed):"), "{found:?}");
    }

    #[test]
    fn every_problem_reported() {
        let text = entry("a", "misc", "active", GITHUB_HOME, "")
            + &entry("b", "earlier", "dormant", GITHUB_HOME, "");
        let found = problems(&text);
        assert!(found.len() >= 2);
        assert!(found.iter().any(|p| p.contains("project 1")));
        assert!(found.iter().any(|p| p.contains("project 2")));
    }

    #[test]
    fn invalid_toml() {
        assert_eq!(
            problems("[[project]]\nname = \"x\"\n[[project]\n"),
            ["projects.toml is not valid TOML at line 3, column 11: \
              unclosed array table, expected `]`"]
        );
        assert_eq!(
            problems("[[project]]\nname = \"a\"\nname = \"b\"\n"),
            ["projects.toml is not valid TOML at line 3, column 1: duplicate key"]
        );
    }

    #[test]
    fn unknown_top_level_key() {
        assert_problem(
            &format!("title = \"x\"\n{}", valid()),
            &["unknown top-level key \"title\""],
        );
    }

    #[test]
    fn project_must_be_an_array_of_tables() {
        assert_problem(
            "project = 5\n",
            &["project must be an array of [[project]] tables"],
        );
        assert_problem("project = [5]\n", &["project 1: not a table"]);
    }

    #[test]
    fn rids_are_base58() {
        assert!(is_rid("rad:z4UfkCMB1pmskpWMQUutj8yr7aLF3"));
        for bad in [
            "z4Uf",
            "rad:",
            "rad:z",
            "rad:z4Uf0",
            "rad:z4UfO",
            "rad:z4UfI",
            "rad:z4Ufl",
            "rad:z4U f",
        ] {
            assert!(!is_rid(bad), "{bad}");
        }
    }
}
