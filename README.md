# pentaxis93.dev

The source of [pentaxis93.dev](https://pentaxis93.dev): pentaxis93's calling
card, and a register of every project pentaxis93 has made, wherever it lives.
The page is one screen: the avatar, the name, a short paragraph, then the
projects grouped as WeForge, pentaxis93, Tesserine, and Earlier, each with
links to its homes. The same register is served as data at `/projects.toml`,
so an agent can read it without parsing HTML.

## Source

This repository's source is on Radicle, at `rad:z4ZDkDzcL752P8qzZrQXuUen1Yc8K`;
read it at
<https://weforge.build/nodes/seed.weforge.build/rad:z4ZDkDzcL752P8qzZrQXuUen1Yc8K>,
or clone it without credentials from
<https://seed.weforge.build/z4ZDkDzcL752P8qzZrQXuUen1Yc8K.git>. Any copy of it
on GitHub is a read-only mirror of its main branch and tags. GitHub is not the
forge this repository is developed with: it takes no issues or pull requests.
Propose a change, or report a problem, with a patch or an issue on Radicle.

## The register

[`projects.toml`](projects.toml) lists every project, and the page is
rendered from it. Each project is a `[[project]]` table:

| Field | Meaning |
|---|---|
| `name` | The project's name as shown. |
| `description` | What it is: a copy of the repository's own description. |
| `group` | `weforge`, `pentaxis93`, `tesserine`, or `earlier`. |
| `status` | `active`, `attic`, or `retired`. Attic and retired entries are listed after active ones in their group, set back in a quieter colour. |
| `homes` | A list of `{ kind, url }` tables. `kind` is `weforge`, `github`, or `site`; `url` starts with `https://`, and a `weforge` home is the repository's Explorer page, `https://weforge.build/nodes/seed.weforge.build/rad:<rid>`. |
| `repository` | Optional, and only on an entry with no `weforge` or `github` home. The repository the entry is: `rad:<id>` for a Radicle repository, such as a private one, or `github:<owner>/<name>` for a GitHub repository the page does not link. |
| `note` | Optional. A short remark shown beside the links, such as `fork`. |

The page shows only what a visitor can reach: each project's name, its
description, and its links. An entry with no homes, such as a private
repository on WeForge or one that exists only on a local machine, stays in
`projects.toml` and is left off the page. It must have a `note` saying why,
so the file remains a complete answer. To show a project, give it a public
home.

### Descriptions

A project's description lives in its repository: the project description on
Radicle, the "About" on GitHub. It is written the way Radicle describes its
own repositories, as a few understated words rather than a sentence:
"WeForge decisions and conventions". To change one, change it in the
repository, then run `cargo run -- descriptions` to copy it into
`projects.toml`.

`cargo run -- descriptions` reads every entry's repository, through `rad` for
a Radicle `repository` or a `weforge` home and through the GitHub API, fetched
with `curl`, for a GitHub `repository` or a `github` home. It rewrites the
`description` lines that differ and leaves the rest of the file as written.
It reads Radicle and GitHub, so it needs `rad` with the repositories in its
local storage, `curl`, and a network connection; whatever it cannot read is
reported, and the rest is still refreshed. It also
reports the entries with no repository, whose descriptions are kept by hand,
names that differ from the repository's own, and repositories that are not in
the register yet. A new project starts as a repository with a description;
that report names it, and adding its `name`, `group`, `status`, and homes
brings it in.

The [design](docs/superpowers/specs/2026-10-29-register-and-page-design.md)
records why the register is shaped this way.

## Render, preview, and check

The tooling is one Rust program, `register`, built with Rust 1.98.0, which
`rust-toolchain.toml` selects. The preview uses Python's built-in web server.

```sh
cargo run -- render                     # writes public/index.html, avatar.jpg, projects.toml
python3 -m http.server -d public        # preview at http://localhost:8000/
bin/check                               # fmt, clippy, tests, a render, the page's links, git diff --check
cargo run -- publish                    # commits the rendering of canonical main to pages and pushes it
```

`cargo run -- render` validates the register first. Every problem, such as
an unknown field, a missing `note`, or a duplicate name within a group, is
reported with the entry it belongs to, and nothing is written. It also
refuses to write into an output directory that holds files it did not create,
so nothing stray is ever published with the page.
`cargo run -- render --out DIR` renders somewhere other than `public/`.

The page itself is [`site/index.html.template`](site/index.html.template):
plain HTML with inline CSS, where `$register` marks the place of the rendered
list. The paragraph about pentaxis93 is edited there as HTML. Because `$`
marks a placeholder, a literal dollar sign is written `$$`.

## Publishing

The site is declared to WeForge Pages in [`.weforge/`](.weforge):
`config.toml` names the seed, and `pages.toml` turns the site on, claims the
label `pentaxis93`, and declares the domain pentaxis93.dev. To publish,
commit, push `main`, and run `cargo run -- publish` in a clean checkout of
it. It publishes only the commit the seed serves as `main`, and refuses
anything else: uncommitted or untracked files, a checkout behind, ahead of,
or apart from the seed's `main`, or an identity without the canonical rule
for `refs/heads/pages`. It renders that commit, commits the rendering to the
`pages` branch as `Publish main at <commit>`, pushes it to this delegate's
node, and confirms the seed serves it; a rendering that has not changed adds
no commit. `pages` holds only the served files and is never merged into
`main`. It reads and pushes to the seed, so it needs `rad` with a running
node and a network connection.

Pages' poll then publishes it, usually within one or two runs five minutes
apart. The site is live at `https://pentaxis93.weforge.page/`, the label
`pages.toml` claims, and at the derived address
`https://z4zdkdzcl752p8qzzrqxuuen1yc8k.weforge.page/`. Pages also serves it
at `https://pentaxis93.dev/` while that domain's DNS records, listed in the
arc's unit 5, name this repository. Pages' status document for the
repository,
`https://pages.weforge.build/status/rad:z4ZDkDzcL752P8qzZrQXuUen1Yc8K.json`,
says whether each name serves and, if not, why. The
[arc](docs/superpowers/specs/2026-10-29-pentaxis93-dev-design.md) describes
each step.
