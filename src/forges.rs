//! The forges a repository's own description is read from: Radicle through the
//! `rad` program, GitHub through its public API fetched by the `curl` program.

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt::{self, Write as _};
use std::hash::{Hash, Hasher};
use std::process::Command;

use serde::Deserialize;

use crate::register::is_rid;

/// Where a repository's own description lives.
#[derive(Clone, Debug)]
pub enum Source {
    /// `rad:z…`
    Rad(String),
    /// `owner/name`, compared regardless of case, as GitHub does.
    Github(String),
}

impl Source {
    fn key(&self) -> (bool, String) {
        match self {
            Source::Rad(rid) => (false, rid.clone()),
            Source::Github(name) => (true, name.to_ascii_lowercase()),
        }
    }
}

impl PartialEq for Source {
    fn eq(&self, other: &Self) -> bool {
        self.key() == other.key()
    }
}

impl Eq for Source {}

impl Hash for Source {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.key().hash(state);
    }
}

/// `rad rad:z…` or `github owner/name`.
impl fmt::Display for Source {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Source::Rad(rid) => write!(f, "rad {rid}"),
            Source::Github(name) => write!(f, "github {name}"),
        }
    }
}

/// A GitHub listing: `(full_name, name, description)` for each repository.
pub type Listing = Vec<(String, String, String)>;

/// The forges, each failure a one-line message.
pub trait Forges {
    /// The repository's `(name, description)`.
    ///
    /// # Errors
    ///
    /// Why the repository could not be read.
    fn read(&self, source: &Source) -> Result<(String, String), String>;

    /// Every repository the local Radicle node knows, as `rad:z…`.
    ///
    /// # Errors
    ///
    /// Why the repositories could not be listed.
    fn rad_list(&self) -> Result<Vec<String>, String>;

    /// Every public repository of a GitHub user or organisation.
    ///
    /// # Errors
    ///
    /// Why the repositories could not be listed.
    fn github_list(&self, owner: &str) -> Result<Listing, String>;
}

/// Runs a program with arguments and gives its exit code with its standard
/// output when that is 0, or with its standard error otherwise; `Err` when the
/// program cannot start.
pub type Runner = Box<dyn Fn(&str, &[&str]) -> Result<(i32, String), String>>;

/// The forges themselves, through `rad` and `curl`.
pub struct Live {
    run: Runner,
    github: RefCell<HashMap<String, Result<Listing, String>>>,
}

impl Live {
    /// The forges through the `rad` and `curl` programs on `PATH`.
    #[must_use]
    pub fn new() -> Self {
        Self::with_runner(Box::new(run))
    }

    /// The forges through `run` in place of starting programs.
    #[must_use]
    pub fn with_runner(run: Runner) -> Self {
        Live {
            run,
            github: RefCell::default(),
        }
    }
}

impl Default for Live {
    fn default() -> Self {
        Self::new()
    }
}

impl Live {
    fn fetch_github(&self, owner: &str) -> Result<Listing, String> {
        'kinds: for kind in ["users", "orgs"] {
            let mut repos = Listing::new();
            let mut page = 1;
            loop {
                let url = format!(
                    "https://api.github.com/{kind}/{}/repos?per_page=100&page={page}",
                    path_segment(owner)
                );
                let accept = "Accept: application/vnd.github+json";
                let args = [
                    "-sS",
                    "--max-time",
                    "30",
                    "-H",
                    accept,
                    "-w",
                    "\n%{http_code}",
                    &url,
                ];
                let (code, out) = (self.run)("curl", &args)?;
                if code != 0 {
                    return Err(format!(
                        "cannot read GitHub for {owner}: {}",
                        one_line(&out)
                    ));
                }
                let (body, status) = out.rsplit_once('\n').unwrap_or(("", &out));
                match status.trim() {
                    "200" => {}
                    // No such user: try the organisation. A later page is not that.
                    "404" if page == 1 => continue 'kinds,
                    other => {
                        return Err(format!("GitHub answered {} for {owner}", one_line(other)));
                    }
                }
                let batch: Vec<GithubRepo> = serde_json::from_str(body)
                    .map_err(|err| format!("cannot read GitHub for {owner}: {err}"))?;
                let full = batch.len() == 100;
                repos.extend(batch.into_iter().map(|repo| {
                    let description = repo.description.unwrap_or_default();
                    (repo.full_name, repo.name, description)
                }));
                if !full {
                    return Ok(repos);
                }
                page += 1;
            }
        }
        Err(format!("no GitHub account named {owner}"))
    }
}

impl Forges for Live {
    fn read(&self, source: &Source) -> Result<(String, String), String> {
        match source {
            Source::Rad(rid) => {
                let (code, out) = (self.run)("rad", &["inspect", rid, "--payload"])?;
                if code != 0 {
                    let message = one_line(&out);
                    return Err(if message.is_empty() {
                        format!("rad inspect {rid} failed")
                    } else {
                        message
                    });
                }
                let payload: serde_json::Value = serde_json::from_str(&out)
                    .map_err(|_| format!("rad inspect {rid} did not print a payload"))?;
                let project = payload
                    .get("xyz.radicle.project")
                    .filter(|project| project.is_object())
                    .ok_or_else(|| format!("rad inspect {rid} printed no project payload"))?;
                let text = |key: &str| project[key].as_str().unwrap_or_default().to_owned();
                Ok((text("name"), text("description")))
            }
            Source::Github(name) => {
                let owner = name.split('/').next().unwrap_or_default();
                self.github_list(owner)?
                    .into_iter()
                    .find(|(full_name, _, _)| full_name.eq_ignore_ascii_case(name))
                    .map(|(_, name, description)| (name, description))
                    .ok_or_else(|| format!("GitHub has no public repository {name}"))
            }
        }
    }

    fn rad_list(&self) -> Result<Vec<String>, String> {
        let (code, out) = (self.run)("rad", &["ls"])?;
        if code != 0 {
            return Err(format!("rad ls failed: {}", one_line(&out)));
        }
        let mut rids: Vec<String> = Vec::new();
        for after in out.split("rad:z").skip(1) {
            let id: String = after
                .chars()
                .take_while(char::is_ascii_alphanumeric)
                .collect();
            let rid = format!("rad:z{id}");
            if is_rid(&rid) && !rids.contains(&rid) {
                rids.push(rid);
            }
        }
        Ok(rids)
    }

    /// Asked of GitHub once per owner, whatever the answer.
    fn github_list(&self, owner: &str) -> Result<Listing, String> {
        let key = owner.to_ascii_lowercase();
        let cached = self
            .github
            .try_borrow()
            .ok()
            .and_then(|c| c.get(&key).cloned());
        if let Some(listing) = cached {
            return listing;
        }
        let listing = self.fetch_github(owner);
        if let Ok(mut cache) = self.github.try_borrow_mut() {
            cache.insert(key, listing.clone());
        }
        listing
    }
}

#[derive(Deserialize)]
struct GithubRepo {
    full_name: String,
    name: String,
    description: Option<String>,
}

/// Start `program`; see [`Runner`].
///
/// # Errors
///
/// Why the program cannot start.
pub fn run(program: &str, args: &[&str]) -> Result<(i32, String), String> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|err| format!("cannot run {program}: {err}"))?;
    let stream = if output.status.success() {
        output.stdout
    } else {
        output.stderr
    };
    let code = output.status.code().unwrap_or(-1);
    Ok((code, String::from_utf8_lossy(&stream).into_owned()))
}

/// `s` as one URL path segment: every byte but an ASCII letter, a digit, `-`,
/// `.`, `_` or `~` percent-encoded. curl resolves `.` and `..` as path steps
/// even when encoded, so the register refuses them as an owner or a name.
fn path_segment(s: &str) -> String {
    let mut segment = String::with_capacity(s.len());
    for byte in s.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            segment.push(char::from(byte));
        } else {
            let _ = write!(segment, "%{byte:02X}");
        }
    }
    segment
}

/// A program's message on one line.
pub(crate) fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The command lines a scripted runner was given.
#[cfg(test)]
pub(crate) type Calls = std::rc::Rc<RefCell<Vec<String>>>;
/// A scripted program's exit code and output, or why it cannot start.
#[cfg(test)]
pub(crate) type Answer<'a> = Result<(i32, &'a str), &'a str>;
#[cfg(test)]
pub(crate) type Script<'a> = [(&'a str, Answer<'a>)];

/// A runner that answers from `script`: the first entry whose pattern the
/// command line contains gives the exit code and output.
#[cfg(test)]
pub(crate) fn script(script: &Script) -> (Runner, Calls) {
    let calls = Calls::default();
    let seen = std::rc::Rc::clone(&calls);
    let script: Vec<_> = script
        .iter()
        .map(|(pattern, answer)| {
            let answer = answer
                .map(|(code, out)| (code, out.to_owned()))
                .map_err(str::to_owned);
            ((*pattern).to_owned(), answer)
        })
        .collect();
    let run: Runner = Box::new(move |program, args| {
        let line = format!("{program} {}", args.join(" "));
        seen.borrow_mut().push(line.clone());
        script
            .iter()
            .find(|(pattern, _)| line.contains(pattern.as_str()))
            .map_or_else(|| Err(format!("unscripted: {line}")), |(_, a)| a.clone())
    });
    (run, calls)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    /// A `Live` whose programs answer from `script`.
    fn scripted(script: &Script) -> (Live, Calls) {
        let (run, calls) = super::script(script);
        (Live::with_runner(run), calls)
    }

    fn repos(owner: &str, names: impl IntoIterator<Item = String>) -> String {
        let repos: Vec<String> = names
            .into_iter()
            .map(|n| {
                format!(
                    r#"{{"full_name": "{owner}/{n}", "name": "{n}", "description": "{n} words"}}"#
                )
            })
            .collect();
        format!("[{}]", repos.join(", "))
    }

    #[test]
    fn github_sources_compare_regardless_of_case() {
        let upper = Source::Github("Pentaxis93/X".into());
        let lower = Source::Github("pentaxis93/x".into());
        assert_eq!(upper, lower);
        assert!(HashSet::from([upper]).contains(&lower));
        assert_ne!(Source::Rad("rad:zA".into()), Source::Rad("rad:za".into()));
        assert_ne!(Source::Rad("o/x".into()), Source::Github("o/x".into()));
    }

    #[test]
    fn source_display() {
        assert_eq!(Source::Rad("rad:za".into()).to_string(), "rad rad:za");
        assert_eq!(Source::Github("o/c".into()).to_string(), "github o/c");
    }

    #[test]
    fn rad_read_takes_the_project_payload() {
        let payload = r#"{"xyz.radicle.project": {"name": "weforge", "description": "A forge", "defaultBranch": "main"}}"#;
        let (live, calls) = scripted(&[("rad inspect", Ok((0, payload)))]);
        let read = live.read(&Source::Rad("rad:zyT4".into()));
        assert_eq!(read, Ok(("weforge".into(), "A forge".into())));
        assert_eq!(*calls.borrow(), ["rad inspect rad:zyT4 --payload"]);
    }

    #[test]
    fn rad_read_without_a_project_payload_is_an_error() {
        let (live, _) = scripted(&[("rad inspect", Ok((0, "{}")))]);
        let read = live.read(&Source::Rad("rad:zyT4".into()));
        assert_eq!(
            read,
            Err("rad inspect rad:zyT4 printed no project payload".into())
        );
    }

    #[test]
    fn rad_read_failures() {
        let cases: [(Answer, &str); 4] = [
            (
                Ok((1, "✗ Error: repository rad:zyT4\nnot found\n")),
                "✗ Error: repository rad:zyT4 not found",
            ),
            (Ok((1, "")), "rad inspect rad:zyT4 failed"),
            (
                Ok((0, "not json")),
                "rad inspect rad:zyT4 did not print a payload",
            ),
            (
                Err("cannot run rad: No such file or directory (os error 2)"),
                "cannot run rad: No such file",
            ),
        ];
        for (answer, expected) in cases {
            let (live, _) = scripted(&[("rad inspect", answer)]);
            let err = live.read(&Source::Rad("rad:zyT4".into())).unwrap_err();
            assert!(err.starts_with(expected), "{err}");
            assert!(!err.contains('\n'), "{err}");
        }
    }

    #[test]
    fn rad_list_collects_every_rid_once() {
        let listing = "╭───╮\n│ weforge  rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr  public │\n\
                       │ infra    rad:z4UfkCMB1pmskpWMQUutj8yr7aLF3 private│\n\
                       │ again    rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr │\n│ not rad:z0 │\n";
        let (live, calls) = scripted(&[("rad ls", Ok((0, listing)))]);
        assert_eq!(
            live.rad_list(),
            Ok(vec![
                "rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr".to_owned(),
                "rad:z4UfkCMB1pmskpWMQUutj8yr7aLF3".to_owned()
            ])
        );
        assert_eq!(*calls.borrow(), ["rad ls"]);
    }

    #[test]
    fn rad_list_failures() {
        let (live, _) = scripted(&[("rad ls", Ok((2, "no profile\n")))]);
        assert_eq!(live.rad_list(), Err("rad ls failed: no profile".into()));
        let (live, _) = scripted(&[("rad ls", Err("cannot run rad: gone"))]);
        assert_eq!(live.rad_list(), Err("cannot run rad: gone".into()));
    }

    #[test]
    fn github_list_asks_curl_for_the_user() {
        let body = format!("{}\n200", repos("o", ["a".to_owned()]));
        let (live, calls) = scripted(&[("users/o/repos", Ok((0, &body)))]);
        assert_eq!(
            live.github_list("o"),
            Ok(vec![("o/a".into(), "a".into(), "a words".into())])
        );
        assert_eq!(
            *calls.borrow(),
            [
                "curl -sS --max-time 30 -H Accept: application/vnd.github+json -w \n%{http_code} \
              https://api.github.com/users/o/repos?per_page=100&page=1"
            ]
        );
    }

    #[test]
    fn github_owner_is_one_path_segment() {
        let (live, calls) = scripted(&[("curl", Ok((0, "[]\n200")))]);
        assert_eq!(live.github_list("a b/[c]?é"), Ok(Vec::new()));
        let call = &calls.borrow()[0];
        assert!(
            call.ends_with("/users/a%20b%2F%5Bc%5D%3F%C3%A9/repos?per_page=100&page=1"),
            "{call}"
        );
    }

    #[test]
    fn github_list_pages_and_falls_back_to_orgs() {
        let first = format!("{}\n200", repos("o", (0..100).map(|i| format!("r{i}"))));
        let second = format!("{}\n200", repos("o", ["last".to_owned()]));
        let (live, calls) = scripted(&[
            ("users/o/", Ok((0, "{\"message\": \"Not Found\"}\n404"))),
            ("orgs/o/repos?per_page=100&page=1", Ok((0, &first))),
            ("orgs/o/repos?per_page=100&page=2", Ok((0, &second))),
        ]);
        let listing = live.github_list("o").unwrap();
        assert_eq!(listing.len(), 101);
        assert_eq!(listing[100].0, "o/last");
        assert_eq!(calls.borrow().len(), 3);
    }

    #[test]
    fn github_404_on_a_later_page_is_an_error() {
        let first = format!("{}\n200", repos("o", (0..100).map(|i| format!("r{i}"))));
        let (live, calls) = scripted(&[
            ("users/o/repos?per_page=100&page=1", Ok((0, &first))),
            ("users/o/repos?per_page=100&page=2", Ok((0, "{}\n404"))),
        ]);
        assert_eq!(
            live.github_list("o"),
            Err("GitHub answered 404 for o".into())
        );
        assert_eq!(calls.borrow().len(), 2, "{:?}", calls.borrow());
    }

    #[test]
    fn github_list_failures() {
        let cases: [(&Script, &str); 5] = [
            (
                &[(
                    "curl",
                    Ok((0, "{\"message\": \"API rate limit exceeded\"}\n403")),
                )],
                "GitHub answered 403 for o",
            ),
            (&[("curl", Ok((0, "{}\n404")))], "no GitHub account named o"),
            (
                &[(
                    "curl",
                    Ok((6, "curl: (6) Could not resolve host: api.github.com\n")),
                )],
                "cannot read GitHub for o: curl: (6) Could not resolve host: api.github.com",
            ),
            (
                &[("curl", Ok((0, "[{\"name\": 3}]\n200")))],
                "cannot read GitHub for o: ",
            ),
            (
                &[("curl", Err("cannot run curl: gone"))],
                "cannot run curl: gone",
            ),
        ];
        for (script, expected) in cases {
            let (live, _) = scripted(script);
            let err = live.github_list("o").unwrap_err();
            assert!(err.starts_with(expected), "{err}");
            assert!(!err.contains('\n'), "{err}");
        }
    }

    #[test]
    fn github_null_description_is_empty() {
        let body = "[{\"full_name\": \"o/a\", \"name\": \"a\", \"description\": null}]\n200";
        let (live, _) = scripted(&[("curl", Ok((0, body)))]);
        assert_eq!(
            live.read(&Source::Github("o/a".into())),
            Ok(("a".into(), String::new()))
        );
    }

    #[test]
    fn github_read_looks_in_the_owners_list() {
        let body = format!("{}\n200", repos("pentaxis93", ["Mint".to_owned()]));
        let (live, calls) = scripted(&[("curl", Ok((0, &body)))]);
        assert_eq!(
            live.read(&Source::Github("Pentaxis93/mint".into())),
            Ok(("Mint".into(), "Mint words".into()))
        );
        let err = live
            .read(&Source::Github("pentaxis93/gone".into()))
            .unwrap_err();
        assert!(err.contains("pentaxis93/gone"), "{err}");
        assert_eq!(calls.borrow().len(), 1);
    }

    #[test]
    fn github_failure_is_cached_too() {
        let (live, calls) = scripted(&[("curl", Ok((0, "{}\n403")))]);
        assert!(live.github_list("o").is_err());
        assert!(live.read(&Source::Github("O/a".into())).is_err());
        assert_eq!(calls.borrow().len(), 1);
    }

    #[test]
    fn a_program_that_cannot_start() {
        let live = Live::new();
        let err = (live.run)("register-test-no-such-program", &[]).unwrap_err();
        assert!(
            err.starts_with("cannot run register-test-no-such-program: "),
            "{err}"
        );
    }
}
