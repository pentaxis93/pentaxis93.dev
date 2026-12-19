//! The page: the register as an HTML fragment, substituted into the template.

use crate::Problems;
use crate::register::{Group, Project};

const GROUPS: [Group; 4] = [
    Group::Weforge,
    Group::Pentaxis93,
    Group::Tesserine,
    Group::Earlier,
];

const TEMPLATE_PATH: &str = "site/index.html.template";

/// Escape text for HTML: `&`, `<`, `>` and both quotes, so it is safe in an attribute too.
#[must_use]
pub fn escape(s: &str) -> String {
    let mut escaped = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#x27;"),
            _ => escaped.push(c),
        }
    }
    escaped
}

fn list_item(project: &Project) -> String {
    let links = project
        .homes
        .iter()
        .map(|home| {
            format!(
                "<a href=\"{}\">{}</a>",
                escape(&home.url),
                escape(home.kind.as_str())
            )
        })
        .collect::<Vec<_>>()
        .join(" ");
    let note = project
        .note
        .as_ref()
        .map(|note| format!(" <span class=\"note\">{}</span>", escape(note)))
        .unwrap_or_default();
    format!(
        "    <li class=\"{}\"><h3>{}</h3><p><span class=\"description\">{}</span> \
         <span class=\"homes\">{links}</span>{note}</p></li>",
        escape(project.status.as_str()),
        escape(&project.name),
        escape(&project.description),
    )
}

/// The projects with homes, one section per non-empty group.
#[must_use]
pub fn render_register(projects: &[Project]) -> String {
    let mut lines = Vec::new();
    for group in GROUPS {
        let mut shown: Vec<&Project> = projects
            .iter()
            .filter(|p| p.group == group && !p.homes.is_empty())
            .collect();
        if shown.is_empty() {
            continue;
        }
        shown.sort_by_key(|p| p.status);
        lines.push(format!(
            "<section class=\"group\" id=\"group-{}\">",
            group.as_str()
        ));
        lines.push(format!("  <h2>{}</h2>", escape(group.heading())));
        lines.push("  <ul>".to_owned());
        lines.extend(shown.into_iter().map(list_item));
        lines.push("  </ul>".to_owned());
        lines.push("</section>".to_owned());
    }
    lines
        .iter()
        .flat_map(|line| [line.as_str(), "\n"])
        .collect()
}

/// The length of the placeholder name at the start of `s`: `[_A-Za-z][_A-Za-z0-9]*`.
fn identifier_len(s: &str) -> Option<usize> {
    let mut bytes = s.bytes();
    let first = bytes.next()?;
    if !(first == b'_' || first.is_ascii_alphabetic()) {
        return None;
    }
    Some(
        1 + bytes
            .take_while(|b| *b == b'_' || b.is_ascii_alphanumeric())
            .count(),
    )
}

/// The line and column (both from 1) of the last character of `prefix`.
fn line_and_column(prefix: &str) -> (usize, usize) {
    let line = prefix.matches('\n').count() + 1;
    let column = prefix
        .rsplit('\n')
        .next()
        .unwrap_or_default()
        .chars()
        .count();
    (line, column)
}

/// Substitute `fragment` for `$register` or `${register}`, and `$` for `$$`; any
/// other `$` is a problem that names its place.
fn substitute(template: &str, fragment: &str) -> Result<String, String> {
    let mut page = String::with_capacity(template.len() + fragment.len());
    let mut position = 0;
    while let Some(offset) = template[position..].find('$') {
        let dollar = position + offset;
        page.push_str(&template[position..dollar]);
        let after = &template[dollar + 1..];
        let (name, consumed) = if after.starts_with('$') {
            page.push('$');
            position = dollar + 2;
            continue;
        } else if let Some(len) = identifier_len(after) {
            (&after[..len], len)
        } else if let Some(braced) = after.strip_prefix('{')
            && let Some(len) = identifier_len(braced)
            && braced[len..].starts_with('}')
        {
            (&braced[..len], len + 2)
        } else {
            let (line, column) = line_and_column(&template[..=dollar]);
            return Err(format!(
                "{TEMPLATE_PATH}: invalid placeholder at line {line}, column {column}; \
                 write a literal $ as $$"
            ));
        };
        if name != "register" {
            return Err(format!(
                "{TEMPLATE_PATH}: \"${name}\" is not a placeholder; write a literal $ as $$"
            ));
        }
        page.push_str(fragment);
        position = dollar + 1 + consumed;
    }
    page.push_str(&template[position..]);
    Ok(page)
}

/// The template with the register fragment in place of `$register`.
///
/// # Errors
///
/// The template has a `$` that is not `$$` or `$register`.
pub fn render_page(template: &str, projects: &[Project]) -> Result<String, Problems> {
    substitute(template, &render_register(projects)).map_err(|problem| Problems(vec![problem]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::register::{Home, Kind, Status};

    const RID: &str = "rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr";

    const WEFORGE_BLOCK: &str = "\
<section class=\"group\" id=\"group-weforge\">
  <h2>WeForge</h2>
  <ul>
    <li class=\"active\"><h3>weforge</h3><p><span class=\"description\">An open-source forge on Radicle.</span> <span class=\"homes\"><a href=\"https://weforge.build/nodes/seed.weforge.build/rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr\">weforge</a> <a href=\"https://weforge.build\">site</a></span></p></li>
  </ul>
</section>
";

    const LINE: &str =
        "Before enlightenment: write code, fix bugs. After enlightenment: write code, fix bugs.";
    const ALTERNATE: &str =
        r#"<link rel="alternate" type="application/toml" href="/projects.toml">"#;

    fn home(kind: Kind, url: &str) -> Home {
        Home {
            kind,
            url: url.to_owned(),
        }
    }

    fn weforge() -> Project {
        Project {
            name: "weforge".to_owned(),
            description: "An open-source forge on Radicle.".to_owned(),
            group: Group::Weforge,
            status: Status::Active,
            homes: vec![
                home(
                    Kind::Weforge,
                    &format!("https://weforge.build/nodes/seed.weforge.build/{RID}"),
                ),
                home(Kind::Site, "https://weforge.build"),
            ],
            note: None,
            repository: None,
        }
    }

    fn project(name: &str) -> Project {
        Project {
            name: name.to_owned(),
            description: "A line.".to_owned(),
            group: Group::Earlier,
            status: Status::Active,
            homes: vec![home(Kind::Github, "https://github.com/pentaxis93/x")],
            note: None,
            repository: None,
        }
    }

    fn hidden(name: &str) -> Project {
        Project {
            homes: Vec::new(),
            note: Some("private".to_owned()),
            ..project(name)
        }
    }

    fn template() -> String {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/site/index.html.template");
        std::fs::read_to_string(path).unwrap()
    }

    #[test]
    fn shape() {
        assert_eq!(render_register(&[weforge()]), WEFORGE_BLOCK);
    }

    #[test]
    fn group_order() {
        let html = render_register(&[project("old"), weforge()]);
        assert!(html.find("id=\"group-weforge\"") < html.find("id=\"group-earlier\""));
    }

    #[test]
    fn status_order_within_group() {
        let with = |name, status| Project {
            status,
            ..project(name)
        };
        let html = render_register(&[
            with("A", Status::Retired),
            with("B", Status::Active),
            with("C", Status::Attic),
            with("D", Status::Active),
        ]);
        let positions: Vec<_> = "BDCA"
            .chars()
            .map(|name| html.find(&format!("<h3>{name}</h3>")).unwrap())
            .collect();
        assert!(positions.is_sorted());
    }

    #[test]
    fn entry_without_homes_is_not_rendered() {
        let html = render_register(&[project("shown"), hidden("hidden")]);
        assert!(html.contains("shown"));
        assert!(!html.contains("hidden"));
    }

    #[test]
    fn empty_group_is_not_rendered() {
        let html = render_register(&[weforge(), hidden("hidden")]);
        assert_eq!(html.matches("<section").count(), 1);
        assert!(!html.contains("Earlier"));
    }

    #[test]
    fn note_rendered() {
        let html = render_register(&[Project {
            status: Status::Attic,
            note: Some("fork".to_owned()),
            ..project("brass")
        }]);
        let li = html.lines().find(|line| line.contains("<li")).unwrap();
        assert!(li.contains("<span class=\"note\">fork</span></p></li>"));
    }

    #[test]
    fn escaping() {
        let html = render_register(&[Project {
            description: "Tom & \"Jerry\"".to_owned(),
            note: Some("<i>x</i>".to_owned()),
            homes: vec![home(Kind::Site, "https://example.com/?a=1&b=2")],
            ..project("a<b")
        }]);
        assert!(html.contains("a&lt;b"));
        assert!(html.contains("Tom &amp; &quot;Jerry&quot;"));
        assert!(html.contains("&lt;i&gt;x&lt;/i&gt;"));
        assert!(html.contains("href=\"https://example.com/?a=1&amp;b=2\""));
        assert!(!html.contains("<i>"));
    }

    #[test]
    fn apostrophe_escaped() {
        assert_eq!(escape("O'Brien"), "O&#x27;Brien");
    }

    #[test]
    fn deterministic() {
        let projects = [
            Project {
                status: Status::Retired,
                ..project("A")
            },
            weforge(),
            project("B"),
        ];
        assert_eq!(render_register(&projects), render_register(&projects));
    }

    fn page() -> String {
        render_page(&template(), &[weforge()]).unwrap()
    }

    #[test]
    fn head() {
        let page = page();
        let head = &page[..page.find("</head>").unwrap()];
        for needle in [
            "<title>pentaxis93</title>",
            "<meta name=\"description\"",
            "<link rel=\"icon\" type=\"image/jpeg\" href=\"/avatar.jpg\">",
            ALTERNATE,
        ] {
            assert!(head.contains(needle), "{needle}");
        }
    }

    #[test]
    fn body() {
        let page = page();
        let explorer = format!("href=\"https://weforge.build/nodes/seed.weforge.build/{RID}\"");
        for needle in [
            "width=\"385\" height=\"385\"",
            LINE,
            "href=\"https://weforge.build\"",
            &explorer,
            WEFORGE_BLOCK,
        ] {
            assert!(page.contains(needle), "{needle}");
        }
    }

    #[test]
    fn no_script() {
        assert!(!page().contains("<script"));
    }

    #[test]
    fn no_placeholder_left() {
        assert!(!page().contains("$register"));
    }

    fn problem(template: &str) -> String {
        let err = render_page(template, &[weforge()]).unwrap_err();
        assert_eq!(err.0.len(), 1);
        err.0[0].clone()
    }

    #[test]
    fn stray_dollar_is_a_template_problem() {
        assert_eq!(
            problem("<p>It cost $5.</p>\n$register"),
            "site/index.html.template: invalid placeholder at line 1, column 12; \
             write a literal $ as $$"
        );
        assert_eq!(
            problem("<p>See $HOME.</p>\n$register"),
            "site/index.html.template: \"$HOME\" is not a placeholder; \
             write a literal $ as $$"
        );
        assert_eq!(
            problem("a\r\nb\n$ x"),
            "site/index.html.template: invalid placeholder at line 3, column 1; \
             write a literal $ as $$"
        );
        assert!(problem("${register").contains("invalid placeholder at line 1, column 1"));
        assert!(problem("${other}").contains("\"$other\" is not a placeholder"));
        assert!(problem("$Register").contains("\"$Register\" is not a placeholder"));
        assert!(problem("end $").contains("line 1, column 5"));
    }

    #[test]
    fn literal_dollar() {
        let page = render_page("<p>$$5</p>\n$register", &[weforge()]).unwrap();
        assert!(page.contains("<p>$5</p>"));
    }

    #[test]
    fn placeholder_forms() {
        let fragment = render_register(&[weforge()]);
        assert_eq!(
            render_page("${register}x $register.", &[weforge()]).unwrap(),
            format!("{fragment}x {fragment}.")
        );
    }
}
