# pentaxis93.dev unit 1: register and page

Date: 2026-10-29. Status: approved for planning. pentaxis93 decided private
repositories stay in `projects.toml` only, for now.

Unit 1 of the [arc](2026-10-29-pentaxis93-dev-design.md). It builds the
register and the page from it, locally, with nothing served and nothing
pushed. Unit 2 publishes what this unit renders.

## Constraints

- The tooling is Rust, as WeForge's tooling is (pentaxis93's decision,
  2026-10-30; it was first written in Python and ported). It follows
  weforge-docket's conventions: edition 2024, Rust 1.98.0 pinned in
  `rust-toolchain.toml`, clippy pedantic with `unwrap_used` denied. It calls
  `rad` and `curl` as programs rather than linking a network library. No
  templating library, no CSS toolchain.

## Approach

Three ways were considered; the first is the designer's call and pentaxis93
accepted it.

1. **A TOML register, one HTML template, one program (chosen).** The
   register is data that agents can read without parsing HTML; the page is
   rendered from it. One program, one template, one data file.
2. **Hand-written HTML, the list in the markup.** Simplest possible, but the
   register is then only readable by rendering or by reading HTML, and every
   edit is a markup edit.
3. **A static site generator.** Hugo, Zola or similar. Brings a toolchain and
   a theme for one page, and prepares for a notebook that is explicitly not
   today's work.

## The page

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
as its icon. Nothing else is required of the markup.

## The register

`projects.toml` at the repository root is the source of truth for which
projects exist and how they are grouped and shown; each description is a copy
of its repository's own (below). It is an array of `[[project]]` tables. Each
has:

| Field | Meaning |
|---|---|
| `name` | The project's name as shown. |
| `description` | What it is, copied from the repository's own description. |
| `group` | One of `weforge`, `pentaxis93`, `tesserine`, `earlier`. |
| `status` | One of `active`, `attic`, `retired`. |
| `homes` | A list of `{ kind, url }` tables. `kind` is one of `weforge`, `github`, `site`. |
| `repository` | Optional, and only on an entry with no `weforge` or `github` home: the repository it is, as `rad:<id>` (a private Radicle repository) or `github:<owner>/<name>` (a GitHub repository not linked from the page). |
| `note` | Optional. A short remark, such as "retired 2026-10-22, replaced by docket". |

### Descriptions come from the repositories

Amended 2026-10-29 at pentaxis93's request. A repository gets its description
when it is created, before it is in the register, so the repository is where a
description lives and is improved: the project payload on Radicle, the "About"
on GitHub. pentaxis93 wants those descriptions to have eyes on them, and the
page is where they are seen.

Descriptions are short and understated, in the voice Radicle's own
repositories use: a noun phrase of a few words, not a sentence, and no full
stop. "WeForge decisions and conventions", not "WeForge Commons: the
decisions, members and planning conventions the WeForge ecosystem shares."

The register keeps a copy in `description`, so the page renders offline and
deterministically and an agent can read every description in one file.
The `descriptions` command refreshes the copy. For each entry it reads the
description of the entry's repository: its `repository`, or the RID in its
`weforge` home, through `rad inspect --payload`; otherwise its `github` home
through the GitHub API. It trims surrounding whitespace, rewrites only
`description` lines, and reports:

- each description it changed;
- each entry whose repository it could not read;
- each entry with no repository to read, whose description is kept by hand
  (a site-only or local-only project);
- each entry whose `name` differs from its repository's own name;
- each repository the register does not list: those `rad ls` shows, and
  those of the GitHub accounts the register's `github` homes and
  `repository` fields name;
- each source it could not list, so a missing section is never mistaken for
  "nothing missing".

It reads everything and checks the rewrite before it writes `projects.toml`,
so a failure part-way leaves the file as it was.

So a new project enters the register by being created with its description,
named by that report, and given its `name`, `group`, `status` and homes; the
next run fills in its description. Archived GitHub repositories cannot be
edited without unarchiving, so their descriptions stay as they are.

On the page, each project's name is a heading; beneath it are its description
and then its links.

Groups render in the order WeForge, pentaxis93, Tesserine, earlier, with a
short heading each. Tesserine is its own group because it was its own
ecosystem, with an organisation and a constitution, before WeForge. Within a
group, active entries come first in file order, then attic, then retired. A
project with several homes shows each as a link labelled by its kind. A
`weforge` home's URL is the Explorer page for the repository,
`https://weforge.build/rad:<rid>`, which resolves today. An entry's `note`,
when it has one, renders beside its links.

The page shows only what can be reached: an entry with no homes stays in
`projects.toml` and is left off the page. That covers private repositories
on WeForge and anything local only. Such an entry must carry a `note` saying
why it has no home, "private on WeForge", "local only", or whatever is true,
so the file stays a complete answer for an agent. A group with no entries to
show is left off the page with its heading. To show a project, give it a
public home; there is no separate visibility field.

The `render` command validates the file: unknown fields, missing required
fields, unknown `group`, `status` or `kind` values, a home `url` that does
not start with `https://`, a `weforge` home whose URL is not an Explorer
repository page, an entry with no homes and no `note`, and two entries with
the same `name` in the same group all
fail with a message naming the entry, a non-zero exit, and no output written.
Names may repeat across groups: the archived `commons` on GitHub and
Tesserine's `commons` are different projects and keep their own names.

## Seed content

The builder seeds `projects.toml` from what the 2026-10-29 reconnaissance
found, and pentaxis93 prunes it. The seed, with the homes found:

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

**pentaxis93, active:** pentaxis93.dev (this site, with the `site` home
`https://pentaxis93.dev`; unit 2 adds its `weforge` home once the repository
has a RID), pentaxis93-nix-config (`rad:z4CJuBukmtGdmNLCdVSGj5dRAWn5s`,
public), pentaxis93-commons, pentaxis93-dotfiles, pentaxis93-library,
pentaxis93-library-originals, pentaxis93-babbie-ops, pentaxis93-fixture, all
private on WeForge, and vane, local only with no remote yet, each with a note
saying so.

**Tesserine, on GitHub, all archived:** groundwork, runa, agentd, commons,
base, gazette, agent-protocols, example-hello.

**Earlier, on the pentaxis93 GitHub account:** aiandi (archived; site
aiandi.dev), oracy and oracy-python (archived), loadout, principles, commons,
dotfiles, second-brain-gtd (archived), mint, runa-orig, rice, exoskeleton,
5th-avegallery (site `https://5th-avegallery.vercel.app`), and the forks
brass-birmingham and skills-supply. The builder sets archived ones to
`retired`, the two forks to `attic` with the note "fork", the rest to
`active`, writes each `description` from the forge description where one exists, and
writes every `site` home as a full `https://` URL.

Which public Radicle repositories exist was checked against the seed's clone
endpoint on 2026-10-29; "private" above means the seed did not serve it.

## Render and check

- The `render` command reads `projects.toml` and
  `site/index.html.template` or equivalent, writes the finished page and
  copies static files (the avatar, a favicon if any) into an output
  directory. The builder decides file names and how the template is filled.
- Rendering is deterministic: the same inputs give the same bytes, with
  no build timestamp in the output. Unit 2 relies on this to commit nothing
  when nothing changed.
- It also copies `projects.toml` itself into the output, so
  `https://pentaxis93.dev/projects.toml` serves the register as data, and the
  page's head links it with
  `<link rel="alternate" type="application/toml" href="/projects.toml">`.
- A check, runnable locally, renders the site, fails on validation errors,
  and fails if the rendered page has an `<a>` whose `href` is missing, empty
  or lacks a scheme, since the identity paragraph is edited as HTML and
  escapes the register's validation. The head's `<link>` elements are fixed
  in the template and point at the site's own root-relative files, so they
  are not scanned. The builder adds it to whatever the repository
  uses for checks.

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
