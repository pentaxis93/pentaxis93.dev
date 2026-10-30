//! `register check`: render into a temporary directory, scan the page's links,
//! and check the working tree's whitespace.

use std::fs;
use std::path::Path;
use std::process::Command;

use tempfile::TempDir;

use crate::Problems;
use crate::build::build;

/// The empty tree: `git diff --check` against it checks every tracked file.
const EMPTY_TREE: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

/// The end of the name or bare value at `bytes[i..]`: the first of `stops`,
/// whitespace or `>`.
fn token_end(bytes: &[u8], mut i: usize, stops: &[u8]) -> usize {
    while i < bytes.len()
        && !bytes[i].is_ascii_whitespace()
        && bytes[i] != b'>'
        && !stops.contains(&bytes[i])
    {
        i += 1;
    }
    i
}

fn skip_whitespace(bytes: &[u8], mut i: usize) -> usize {
    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    i
}

/// The attributes of the tag whose name ends at `start`, as `(name, value)`,
/// and the position after the tag.
fn attributes(page: &str, start: usize) -> (Vec<(&str, Option<&str>)>, usize) {
    let bytes = page.as_bytes();
    let mut found = Vec::new();
    let mut i = start;
    loop {
        while i < bytes.len() && (bytes[i].is_ascii_whitespace() || bytes[i] == b'/') {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] == b'>' {
            return (found, i + 1);
        }
        let name_end = token_end(bytes, i + 1, b"/=");
        let name = &page[i..name_end];
        i = skip_whitespace(bytes, name_end);
        if bytes.get(i) != Some(&b'=') {
            found.push((name, None));
            continue;
        }
        i = skip_whitespace(bytes, i + 1);
        let (value, next) = if let Some(&quote @ (b'"' | b'\'')) = bytes.get(i) {
            let end = bytes[i + 1..]
                .iter()
                .position(|&b| b == quote)
                .map_or(bytes.len(), |n| i + 1 + n);
            (&page[i + 1..end], end + 1)
        } else {
            let end = token_end(bytes, i, b"");
            (&page[i..end], end)
        };
        found.push((name, Some(value)));
        i = next;
    }
}

/// The `href` of each `<a>` tag in `page`, `None` where it has none.
fn anchor_hrefs(page: &str) -> Vec<Option<&str>> {
    let bytes = page.as_bytes();
    let mut hrefs = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let is_anchor = bytes[i] == b'<'
            && bytes
                .get(i + 1)
                .is_some_and(|b| b.eq_ignore_ascii_case(&b'a'))
            && bytes
                .get(i + 2)
                .is_some_and(|&b| b.is_ascii_whitespace() || b == b'/' || b == b'>');
        if !is_anchor {
            i += 1;
            continue;
        }
        let (found, end) = attributes(page, i + 2);
        let href = found
            .into_iter()
            .find(|(name, _)| name.eq_ignore_ascii_case("href"))
            .and_then(|(_, value)| value);
        hrefs.push(href);
        i = end;
    }
    hrefs
}

/// Whether `url` starts with a scheme: a letter, then letters, digits, `+`,
/// `.` or `-`, then `:`.
fn has_scheme(url: &str) -> bool {
    let Some((scheme, _)) = url.split_once(':') else {
        return false;
    };
    let mut chars = scheme.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '.' | '-'))
}

/// One message per `<a>` whose `href` is missing, empty or has no scheme.
/// `<link>` and other elements are not scanned.
#[must_use]
pub fn bad_links(page: &str) -> Vec<String> {
    let mut problems = Vec::new();
    for href in anchor_hrefs(page) {
        match href {
            None => problems.push("<a> with missing href".to_owned()),
            Some(href) if href.trim().is_empty() => {
                problems.push(format!("<a> with empty href \"{href}\""));
            }
            Some(href) if !has_scheme(href.trim()) => {
                problems.push(format!("<a> href \"{href}\" has no scheme"));
            }
            Some(_) => {}
        }
    }
    problems
}

fn failed(label: &str, details: impl IntoIterator<Item = String>) -> Problems {
    Problems(
        std::iter::once(format!("{label} failed:"))
            .chain(details)
            .collect(),
    )
}

/// Render `root` into a temporary directory and scan the page's links.
fn check_page(root: &Path) -> Result<(), Problems> {
    let tmp = TempDir::new().map_err(|err| {
        Problems(vec![format!(
            "a temporary directory cannot be created: {err}"
        )])
    })?;
    build(root, tmp.path())?;
    let path = tmp.path().join("index.html");
    let page = fs::read_to_string(&path)
        .map_err(|err| Problems(vec![format!("{} cannot be read: {err}", path.display())]))?;
    let problems = bad_links(&page);
    if problems.is_empty() {
        Ok(())
    } else {
        Err(failed("link check", problems))
    }
}

/// `git diff --check` over every tracked file in `root`'s working tree.
fn check_whitespace(root: &Path) -> Result<(), Problems> {
    let label = "git diff --check";
    let git = |args: &[&str]| {
        Command::new("git")
            .args(args)
            .current_dir(root)
            .output()
            .map_err(|err| failed(label, [format!("git cannot be run: {err}")]))
    };
    // Outside a repository, `git diff` would compare paths instead and print its usage.
    let inside = git(&["rev-parse", "--is-inside-work-tree"])?;
    if !inside.status.success() {
        let found = format!("{} is not in a git working tree", root.display());
        return Err(failed(label, [found]));
    }
    let output = git(&["diff", "--check", EMPTY_TREE])?;
    if output.status.success() {
        return Ok(());
    }
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    Err(failed(label, text.trim_end().lines().map(str::to_owned)))
}

/// Render `root`'s page and check its links, then the working tree's whitespace.
///
/// # Errors
///
/// The render's problems, the bad links, or `git diff --check`'s report.
pub fn check(root: &Path) -> Result<(), Problems> {
    check_page(root)?;
    check_whitespace(root)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn good_links() {
        assert!(bad_links(r#"<a href="https://weforge.build">x</a>"#).is_empty());
    }

    #[test]
    fn empty_href() {
        for page in [r#"<a href="">x</a>"#, r#"<a href="  ">x</a>"#] {
            assert_eq!(bad_links(page).len(), 1, "{page}");
        }
    }

    #[test]
    fn missing_href() {
        let found = bad_links("<a>x</a>");
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("missing href"), "{found:?}");
    }

    #[test]
    fn schemeless_href() {
        for href in ["weforge.build", "/projects.toml"] {
            let found = bad_links(&format!(r#"<a href="{href}">x</a>"#));
            assert_eq!(found.len(), 1, "{found:?}");
            assert!(found[0].contains(href), "{found:?}");
        }
    }

    #[test]
    fn link_elements_ignored() {
        assert!(bad_links(r#"<link rel="alternate" href="/projects.toml">"#).is_empty());
    }

    #[test]
    fn uppercase_and_single_quotes() {
        let found = bad_links("<A HREF='weforge.build'>x</A>");
        assert_eq!(found, [r#"<a> href "weforge.build" has no scheme"#]);
    }

    #[test]
    fn bare_href() {
        assert!(bad_links("<a href=https://x>x</a>").is_empty());
    }

    #[test]
    fn data_href_is_not_href() {
        assert_eq!(
            bad_links(r#"<a data-href="https://x">x</a>"#),
            ["<a> with missing href"]
        );
    }

    #[test]
    fn other_elements_ignored() {
        assert!(bad_links("<abbr href=x>x</abbr><area href=x>").is_empty());
    }

    #[test]
    fn valueless_href() {
        assert_eq!(bad_links("<a href>x</a>"), ["<a> with missing href"]);
    }

    #[test]
    fn unclosed_quote() {
        assert_eq!(
            bad_links(r#"<a href="weforge.build"#),
            [r#"<a> href "weforge.build" has no scheme"#]
        );
    }

    #[test]
    fn non_ascii_attribute_name() {
        assert!(bad_links(r#"<a hréf="é" href="https://x">x</a>"#).is_empty());
    }

    #[test]
    fn duplicate_href_takes_the_first() {
        assert!(bad_links(r#"<a href="https://x" href="y">x</a>"#).is_empty());
        assert_eq!(
            bad_links(r#"<a href="y" href="https://x">x</a>"#),
            [r#"<a> href "y" has no scheme"#]
        );
    }
}
