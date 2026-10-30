//! `register publish`: commit the rendering of canonical `main` to `pages`,
//! push it to this delegate's node, and confirm the seed serves it.

use std::path::Path;
use std::time::Duration;

use crate::Problems;
use crate::git::Git;
use crate::radicle::Radicle;

/// Where and how to publish.
pub struct Options {
    /// The seed's clone URL; `None` means [`seed_url`] of the repository's RID.
    pub seed: Option<String>,
    /// How many times to look for the pushed commit on the seed.
    pub tries: u32,
    /// The pause between looks.
    pub pause: Duration,
    /// Environment for every `git` run, such as `GIT_CONFIG_GLOBAL`.
    pub git_env: Vec<(String, String)>,
}

impl Options {
    /// The seed itself, looked at for a minute.
    #[must_use]
    pub fn live() -> Self {
        Options {
            seed: None,
            tries: 12,
            pause: Duration::from_secs(5),
            git_env: Vec::new(),
        }
    }
}

/// The seed's anonymous clone URL for `rid`, which Pages reads.
#[must_use]
pub fn seed_url(rid: &str) -> String {
    let id = rid.strip_prefix("rad:").unwrap_or(rid);
    format!("https://seed.weforge.build/{id}.git")
}

/// What the checks found, for the publish that follows them.
#[expect(dead_code, reason = "the publish that reads them comes next")]
struct Checked {
    rid: String,
    seed: String,
    node: String,
    head: String,
    seed_pages: Option<String>,
}

/// `git ls-remote`'s answer for `name`.
fn listed<'a>(listing: &'a str, name: &str) -> Option<&'a str> {
    listing.lines().find_map(|line| {
        let (id, listed) = line.split_once('\t')?;
        (listed == name).then_some(id)
    })
}

/// Refuse anything but a clean checkout of the seed's `main`, with the
/// `pages` rule in an identity the seed has.
fn check(
    root: &Path,
    git: &Git,
    radicle: &dyn Radicle,
    options: &Options,
) -> Result<Checked, String> {
    if !git.run(&["status", "--porcelain"])?.is_empty() {
        return Err("the working tree has uncommitted or untracked changes; \
                    commit or remove them and publish again"
            .to_owned());
    }
    if git.run(&["rev-parse", "--symbolic-full-name", "HEAD"])? == "refs/heads/pages" {
        return Err(
            "the checkout is on the pages branch, which publishing moves; \
                    check out main and publish again"
                .to_owned(),
        );
    }
    let rid = radicle.rid(root)?;
    let node = git
        .run(&["remote", "get-url", "--push", "rad"])
        .map_err(|_| {
            "the checkout has no rad remote to push pages to; \
         publish from a checkout made with rad clone or rad init"
                .to_owned()
        })?;
    let seed = options.seed.clone().unwrap_or_else(|| seed_url(&rid));
    let listing = git
        .run(&[
            "ls-remote",
            &seed,
            "refs/heads/main",
            "refs/heads/pages",
            "refs/rad/id",
        ])
        .map_err(|err| format!("cannot read the seed at {seed}: {err}"))?;
    let main = listed(&listing, "refs/heads/main")
        .ok_or_else(|| format!("the seed at {seed} serves no main; push main and publish again"))?;
    let head = git.run(&["rev-parse", "HEAD"])?;
    if head != main {
        return Err(if !git.test(&["cat-file", "-e", main])? {
            format!(
                "the seed's main {main} has not been fetched; run rad sync --fetch and \
                 git fetch rad, check out the seed's main and publish again"
            )
        } else if git.test(&["merge-base", "--is-ancestor", &head, main])? {
            format!(
                "HEAD {head} is behind the seed's main {main}; \
                 check out the seed's main and publish again"
            )
        } else if git.test(&["merge-base", "--is-ancestor", main, &head])? {
            format!(
                "HEAD {head} is ahead of the seed's main {main}; \
                 push main with git push rad main and publish again"
            )
        } else {
            format!(
                "HEAD {head} and the seed's main {main} are apart; \
                 publish from the seed's main, or merge and push main first"
            )
        });
    }
    let identity = radicle.identity(&rid)?;
    if !identity.pages_rule {
        return Err(
            "the identity has no xyz.radicle.crefs rule for refs/heads/pages, so the seed \
             would not serve pages; add it with rad id update --title \"Configure pages \
             canonical branch\" --payload xyz.radicle.crefs rules '{ \"refs/heads/pages\": \
             { \"allow\": \"delegates\", \"threshold\": 1 } }', run rad sync, and publish again"
                .to_owned(),
        );
    }
    match listed(&listing, "refs/rad/id") {
        Some(id) if id == identity.head => {}
        served => {
            return Err(format!(
                "the seed's identity is at {}, not {}, so it may not have the pages rule yet; \
                 run rad sync and publish again",
                served.unwrap_or("nothing"),
                identity.head
            ));
        }
    }
    Ok(Checked {
        seed_pages: listed(&listing, "refs/heads/pages").map(str::to_owned),
        rid,
        seed,
        node,
        head,
    })
}

/// Publish the checkout at `root`, which must be canonical `main`, to `pages`;
/// the lines to report.
///
/// # Errors
///
/// Why it was refused or failed, one line.
pub fn publish(
    root: &Path,
    radicle: &dyn Radicle,
    options: &Options,
) -> Result<Vec<String>, Problems> {
    let git = Git::new(root, &options.git_env);
    let _checked = check(root, &git, radicle, options).map_err(|line| Problems(vec![line]))?;
    Ok(Vec::new())
}
