# pentaxis93.dev: design

Date: 2026-10-29. Status: approved for planning once pentaxis93 signs off.

## Intent

pentaxis93.dev is a one-screen calling card for pentaxis93's public hacker
identity, and the canonical register of every project and code repository
pentaxis93 has, wherever it lives. The register is hand-maintained because the
forges drift: GitHub still shows a README that points at projects that have
moved and been archived, and the Radicle repositories have attics and retired
members of their own. When the forges disagree, this file is the truth.

This is the MVP. The domain is expected to grow, probably toward a lab
notebook, over months and years. Nothing in this design prepares for that
beyond not getting in its way.

It is also the first tenant of WeForge Pages, the git-pages service that a
separate unit in weforge-infra will stand up. The site does not depend on
that unit to be built, only to be served.

## Goals

- One page that says who pentaxis93 is, as a hacker, and lists every project.
- A register a person or an agent can edit by hand in one file, and that an
  agent can read to answer "what projects exist and where are they".
- Retired and archived projects stay in the register, visibly set back, because
  they are part of the body of work.
- Publishable today to a `pages` branch; live the moment WeForge Pages exists.

## Non-goals

- No writing, blog, feed, or second page.
- No generation from GitHub or Radicle APIs. The forges are not consulted at
  build time.
- No analytics, no JavaScript, no framework, no CSS toolchain.
- No forge-provided subdomains; the site has one name, pentaxis93.dev.

## Anti-goals

- A page that lies about what pentaxis93 considers a project. If the register
  and a forge disagree, the register wins; the build never "corrects" it.
- A build that needs anything installed beyond Python 3.11 and git.
- Scaffolding for the future lab notebook. Nothing speculative lands.

## Constraints

- The repository lives on WeForge, added with `weforge init`, as the
  pentaxis93 repositories do. Its canonical branch is `main`. It must be
  public: Pages clones it from the seed with no credential.
- Served by git-pages on WeForge Pages. git-pages accepts a site either by
  shallow cloning a branch from a clone URL, or as an uploaded tar or zip
  archive, and serves the tree as-is.
- The WeForge seed serves registered repositories for `git clone` over HTTPS
  at `https://seed.weforge.build/<rid>.git`, and exposes a branch at the top
  level, as `refs/heads/<name>`, only when it is canonical. By default only
  the default branch is; every other branch appears under
  `refs/namespaces/<delegate-did>/refs/heads/...`, where git-pages, which
  clones exactly `refs/heads/<branch>`, cannot see it. Radicle's canonical
  reference rules fix this: a rule for `refs/heads/pages` in the
  repository's identity makes the seed compute and expose `refs/heads/pages`
  from the delegates' pushes. WeForge's own repository already carries such
  a rule for `refs/tags/*`, and the seed serves those tags at the top level.
  Verified 2026-10-29. This is the model Radicle Garden's Pages service
  documents and runs on: a canonical `pages` branch, cloned by git-pages
  from the seed, redeployed on every push.
- The rule is added once, by a delegate, and takes effect when the proposal
  reaches quorum, which with one delegate is immediately:

  ```sh
  rad id update --title "Configure pages canonical branch" \
    --payload xyz.radicle.crefs rules '{ "refs/heads/pages": { "allow": "delegates", "threshold": 1 } }'
  rad sync
  git ls-remote rad refs/heads/pages   # must list it
  ```
- Authorization for the custom domain uses git-pages' DNS allowlist, as
  Garden does: a TXT record at `_git-pages-repository.pentaxis93.dev` whose
  value is the repository's clone URL on the seed. A `PUT` to the site's
  root whose body is that clone URL is then authorized, for the `pages`
  branch only, with no secret: the content can only come from the
  repository the domain owner named, and only delegates can move its
  canonical `pages`. Verified in git-pages `src/auth.go`, which applies the
  allowlist to any domain's index site. (The alternative, a
  `_git-pages-challenge` record plus a token, exists for publishers that
  upload archives, and is not needed here.)
- The redeploy request is `PUT` to the site's root with
  `Content-Type: application/x-www-form-urlencoded` and the clone URL as the
  body; git-pages reads the body as a clone URL only under that type.
- Before the first deploy there is no certificate for pentaxis93.dev:
  Caddy's on-demand TLS asks git-pages whether it serves the domain, and
  git-pages (`src/proxy.go`) answers yes only once a site exists for it. So
  the first redeploy request must reach git-pages over plain HTTP, and the
  Pages tenant must accept it that way; `.dev` being HSTS-preloaded binds
  browsers, not curl. The infra unit owns that arrangement. On this side,
  the publish script's site root is overridable, scheme included.
- Python 3.11 is the floor, matching pentaxis93-commons. `tomllib` is in the
  standard library from 3.11.

## Approaches

### Serving

Three ways were considered; pentaxis93 chose the third.

1. **Pages v0 on the seed.** Generalise Gazette's puller, which checks a
   `pages` branch out of a Radicle node's storage after verifying the commit's
   signature and ancestry, into a configured list of repositories and names
   on the seed guest. Smallest infra change that keeps everything on WeForge,
   but a bespoke service that real Pages would later replace.
2. **GitHub Pages as a bridge.** Mirror the repository to GitHub and point
   the domain there. Live within the hour, no infra. Puts the canonical
   register's front door on the forge pentaxis93 just said gets sloppy, and
   DNS and the deploy both move again later.
3. **WeForge Pages on git-pages (chosen).** Install git-pages, an open-source
   static site server written for Git forges (Go, 0-clause BSD, packaged in
   nixpkgs, Nix flake upstream, active as of today), as a new tenant on
   metal-1. It publishes from a clone URL with one HTTP request and
   authorizes custom domains by DNS, so it works with Radicle, which has no
   webhooks. Radicle Garden runs its Pages service on exactly this
   combination, which is the reference this design follows. Chosen because it builds the thing WeForge actually wants from
   the beginning and nothing is thrown away. The cost is a one-to-two-day
   unit in weforge-infra, designed separately, that this site waits on only
   to go live.

### Building the page

Three ways were considered; the first is the designer's call and pentaxis93
accepted it.

1. **A TOML register, one HTML template, a Python script (chosen).** The
   register is data that agents can read without parsing HTML; the page is
   rendered from it. Standard library only. One script, one template, one
   data file.
2. **Hand-written HTML, the list in the markup.** Simplest possible, but the
   register is then only readable by rendering or by reading HTML, and every
   edit is a markup edit.
3. **A static site generator.** Hugo, Zola or similar. Brings a toolchain and
   a theme for one page, and prepares for a notebook that is explicitly not
   today's work.

## What is decided

### The page

One screen, top to bottom:

1. The avatar. The image is pentaxis93's GitHub account avatar (the bald,
   grinning, cyber-suited cartoon with code in the glasses), fetched once
   from `https://avatars.githubusercontent.com/u/13393192?v=4&s=460` and
   committed to the repository as a file, so the page never depends on
   GitHub at serve time. What GitHub serves at that URL is a 385 by 385
   JPEG, whatever the extension; commit it as `.jpg`, and give the `img`
   explicit width and height so the page does not shift as it loads. The
   icon is a small copy, or omitted; the builder decides.
2. The name, `pentaxis93`.
3. The line, verbatim: *Before enlightenment: write code, fix bugs. After
   enlightenment: write code, fix bugs.*
4. One short paragraph of hacker identity. It is drawn from the former
   GitHub README ("Building agent infrastructure, discipline before code")
   and from WeForge: an open-source forge on Radicle with no accounts, where
   every issue, patch and review is signed by the key that made it, and an
   agent-staffed newspaper reports on what is built there. The builder writes
   the paragraph; pentaxis93 edits it as text in the template. It links to
   weforge.build and to the WeForge repository.
5. The register, grouped as below.

Retired and attic entries render in the same list as the active ones, but
visibly set back: lower contrast, and ordered after the active entries within
their group. The builder chooses how, within "clearly secondary, still
readable, still linked".

The page must read well at phone width and in both light and dark colour
schemes, with inline CSS and no JavaScript. It carries a `<title>`, a
description meta tag, the alternate link to `projects.toml`, and the avatar
as its icon. Nothing else is required
of the markup.

### The register

`projects.toml` at the repository root is the source of truth. It is an array
of `[[project]]` tables. Each has:

| Field | Meaning |
|---|---|
| `name` | The project's name as shown. |
| `line` | One sentence on what it is. |
| `group` | One of `weforge`, `pentaxis93`, `tesserine`, `earlier`. |
| `status` | One of `active`, `attic`, `retired`. |
| `homes` | A list of `{ kind, url }` tables. `kind` is one of `weforge`, `github`, `site`. |
| `note` | Optional. A short remark, such as "retired 2026-10-22, replaced by docket". |

Groups render in the order WeForge, pentaxis93, Tesserine, earlier, with a
short heading each. Tesserine is its own group because it was its own
ecosystem, with an organisation and a constitution, before WeForge. Within a group, active entries come first in file order, then
attic, then retired. A project with several homes shows each as a link
labelled by its kind. A `weforge` home's URL is the Explorer page for the
repository, `https://weforge.build/rad:<rid>`, which resolves today. A project with no public home still appears, with its
line, no link, and its `note` in the link's place, so the note says why:
"private on WeForge", "local only", or whatever is true. The renderer never
invents a reason. (Designer's call: listing private repositories by name is
fine; nothing about them is secret but their contents. pentaxis93 can strike
any entry.)

The render script validates the file: unknown fields, missing required
fields, unknown `group`, `status` or `kind` values, a home `url` that does
not start with `https://`, a `weforge` home whose URL is not an Explorer
repository page, and two entries with the same `name` in the same group all
fail the build with a message naming the entry. Names may repeat across groups: the archived `commons` on GitHub and
Tesserine's `commons` are different projects and keep their own names. A failed build leaves the
`pages` branch untouched.

### Seed content

The builder seeds `projects.toml` from what today's reconnaissance found, and
pentaxis93 prunes it. The seed, with the homes found:

**WeForge, active:** weforge (`rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr`, site
weforge.build), weforge-explorer (`rad:zfDzx7HXQQjT1x9ue1iMyHsjydQy`),
weforge-commons (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), weforge-docket
(`rad:z4De6Hp2tRvKbzFq85uyybQucNnii`), gazette-works
(`rad:z3uwKPq1r8VKRzdvFBNmyJbBouZUW`, site gazette.weforge.build),
weforge-infra (private), weforge-internal (private), weforge-method (private).

**WeForge, retired or attic:** weforge-commons-attic, weforge-gylf-ops
(retired 2026-10-22), weforge-proposals (retired 2026-10-27, replaced by
weforge-commons ADRs), weforge-speckit-weforge-attic (retired 2026-10-28),
weforge-weforge (retired, moved to weforge), weforge-weforge-ops (retired
2026-10-22), weforge-work-attic. All private as found.

**pentaxis93, active:** pentaxis93.dev (this site; public, with a
`weforge` home and the `site` home `https://pentaxis93.dev`),
pentaxis93-nix-config (`rad:z4CJuBukmtGdmNLCdVSGj5dRAWn5s`, public),
pentaxis93-commons, pentaxis93-dotfiles, pentaxis93-library,
pentaxis93-library-originals, pentaxis93-babbie-ops, pentaxis93-fixture, all
private on WeForge, and vane, local only with no remote yet, each with a
note saying so.

**Tesserine, on GitHub, all archived:** groundwork, runa, agentd, commons,
base, gazette, agent-protocols, example-hello.

**Earlier, on the pentaxis93 GitHub account:** aiandi (archived; site aiandi.dev), oracy and oracy-python
(archived), loadout, principles, commons, dotfiles, second-brain-gtd
(archived), mint, runa-orig, rice, exoskeleton, 5th-avegallery (site
`https://5th-avegallery.vercel.app`), and the forks brass-birmingham and
skills-supply. The builder sets archived ones to `retired`, the two forks
to `attic` with the note "fork", the rest to `active`, writes each `line`
from the forge description where one exists, and writes every `site` home
as a full `https://` URL.

Which public Radicle repositories exist was checked against the seed's clone
endpoint today; "private" above means the seed did not serve it.

### Build and publish

- `bin/render` (Python, standard library) reads `projects.toml` and
  `site/index.html.template` or equivalent, writes the finished page and
  copies static files (the avatar, a favicon if any) into an output
  directory. The builder decides file names and how the template is filled;
  no templating library.
- `bin/render` is deterministic: the same inputs give the same bytes, with
  no build timestamp in the output. It also copies `projects.toml` itself
  into the output, so `https://pentaxis93.dev/projects.toml` serves the
  register as data, and the page's head links it with
  `<link rel="alternate" type="application/toml" href="/projects.toml">`.
- `bin/publish` builds, then commits the output tree as the next commit on
  `refs/heads/pages`, a history that continues from the previous `pages`
  commit (an orphan root the first time), using plumbing or a temporary
  worktree rather than checking `pages` out in the working tree, so an
  interrupted publish never strands the checkout or touches uncommitted work
  on `main`. When the rendered tree equals the current `pages` tree it
  commits nothing and says so. Then it pushes `pages` to WeForge. The
  `pages` branch holds only the served files. It is never merged into
  `main`. It is what Pages serves, and the signed record of what was
  published, as Gazette's `pages` branch is for its site.
- The `pages` branch is canonical by the rule in Constraints. The builder
  adds the rule as the first step of setting the repository up on WeForge,
  after `weforge init`. The seed exposes `refs/heads/pages` only after the
  first push to it, so `bin/publish` checks the rule, not the ref, before
  pushing: it reads `rad inspect --identity` and refuses with a message that
  names the rule when `xyz.radicle.crefs` has no entry for
  `refs/heads/pages`. After pushing it confirms with
  `git ls-remote rad refs/heads/pages` that the seed materialised the ref,
  and fails if it did not.
- After pushing, `bin/publish` tells Pages to redeploy: the `PUT` described
  in Constraints, body `https://seed.weforge.build/<rid>.git`. The site
  root is `https://pentaxis93.dev/` by default and overridable, scheme
  included, for first deploy and for the window before the domain's address
  records move. No credential is involved. The script distinguishes nothing
  answering from a refusal: on a DNS failure, connection refused or timeout
  it says the branch is published and Pages will pick it up, and exits
  zero; on any HTTP response other than success it prints the status and
  body and exits non-zero. Whether the Pages service also redeploys on its
  own when the seed receives a push, as Garden does, is the infra unit's
  decision; this script works either way.
- A check, runnable locally, renders the site, fails on validation errors,
  and fails if the rendered page has a link whose `href` is empty or lacks
  a scheme, since the identity paragraph is edited as HTML and escapes the
  register's validation. The builder adds it to whatever the repository
  uses for checks.

### DNS

pentaxis93 owns the records. Two are needed when Pages is ready: the address
records for pentaxis93.dev pointing at the Pages tenant, and the
`_git-pages-repository` TXT record holding the clone URL. The site design
does not depend on them.

## Left to the builder

- Template mechanics, file layout under `site/`, output directory name.
- The exact visual treatment: type, spacing, how "set back" is achieved,
  how homes are labelled, the group headings' wording.
- The identity paragraph's wording, within the sources named above.
- Favicon handling, if any.
- How tests are written; the check must exist, its form is open.
- README content for the repository, and `AGENTS.md`/`CLAUDE.md` if the
  builder wants them, following the pattern of the sibling pentaxis93
  repositories.

## Not this design

- The WeForge Pages unit (git-pages tenant on metal-1, edge routing, VM
  test, backup) is designed and planned in weforge-infra. It should follow
  Garden's model: git-pages clones a canonical `pages` branch from the seed,
  authorized by the domain's `_git-pages-repository` record, and ideally
  redeploys when the seed receives a push to that branch.
- Forge-provided subdomains on Pages.
- Anything the domain becomes after this page.
