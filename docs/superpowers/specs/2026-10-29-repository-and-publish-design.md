# pentaxis93.dev unit 2: repository and publish

Date: 2026-10-29. Status: done on 2026-10-30. Carried forward from the
arc's first draft, revised when Pages moved to publishing what a repository
declares, settled on 2026-10-30 against `main` at ba51236, built from
[its plan](../plans/2026-10-30-repository-and-publish.md), and landed as
patch 2a0d705, merged as 9b7787b.

Unit 2 of the [arc](2026-10-29-pentaxis93-dev-design.md). It finishes
putting the repository on WeForge and adds `cargo run -- publish`, which
commits what unit 1 renders to a canonical `pages` branch that Pages' poll
deploys. It honours the arc's contracts between units.

## Intent

The register is the truth about pentaxis93's projects, so the site must
never show anything that is not in the repository's published history.
Every `pages` commit is the rendering of one canonical `main` commit, and
names it: the `main` its tree was first published from. A later `main`
that renders the same tree adds no commit. Publishing is one command, and the ways it can go wrong are
tested without a seed or Pages.

## Where things stand

- Done: the repository is on WeForge as `pentaxis93-pentaxis93.dev`,
  `rad:z4ZDkDzcL752P8qzZrQXuUen1Yc8K`, public, with three delegates and a
  threshold of 1. The seed serves `main` at the top level of
  `https://seed.weforge.build/z4ZDkDzcL752P8qzZrQXuUen1Yc8K.git`.
- Done: `.weforge/config.toml` and `.weforge/pages.toml` are on canonical
  `main`, landed by [publish by
  declaration](2026-10-30-declared-pages-design.md). `config.toml` is kept
  by hand until weforge issue 1a00a38 makes `weforge init` write it.
- Done: identity revision dd93411 carries the `xyz.radicle.crefs` rule for
  `refs/heads/pages` and the description "pentaxis93's home page and
  project register". babbie proposed it and mani accepted it, since an
  identity change needs a majority of the delegates. Before it, the
  identity had no rule and the longer description "pentaxis93's home page
  and project register, rendered from one TOML file".
- Done: the register's `pentaxis93-pentaxis93.dev` entry has its `weforge`
  home beside its `site` home, and its description is read from the
  repository; `cargo run -- descriptions` changed nothing.
- Done: `cargo run -- publish` made the first `pages` commit, 50af39b,
  `Publish main at 9b7787b…`, and the seed serves it at the top level.
  Pages deployed it to the derived address (unit 4).

## Goals

- The identity carries the `pages` rule and the short description.
- The register entry has its `weforge` home, and its description comes
  from the repository like every other entry's.
- `cargo run -- publish` publishes canonical `main`, and refuses everything
  else.
- The first publish is done with it, and the seed serves `pages` to an
  anonymous clone at the commit pushed.

## Non-goals

- Anything Pages does after the push. Unit 4 waits for the poll and
  confirms the derived address; unit 5 adds pentaxis93.dev.
- Publishing from a working tree, or from any commit other than the one the
  seed serves as `main`. Which branch names that commit does not matter.
- Closing issues 8ca982d and acca6a7, which belong to publish by
  declaration.

## Anti-goals

- A live site that matches no commit on canonical `main`.
- A publish that touches the checkout: switching branches, overwriting
  uncommitted work, or leaving it stranded when interrupted.
- A `pages` history that drops or rewrites earlier publishes, including one
  another delegate made from another machine.

## Approaches

**What a publish reads.** Two were considered; pentaxis93 chose the first.

1. **Canonical `main` only (chosen).** Refuse a dirty tree or a checkout
   that is not the seed's `main`; name the published commit in the `pages`
   commit. Every version of the live site maps to a commit anyone can look
   up, and `pages` doubles as a log of what was live when. Costs a push of
   `main` before each publish, which is made anyway.
2. **The checkout as it is.** One step instead of two, but the live site can
   show what is in no commit, and its `pages` commit cannot say what
   produced it.

**How publishing is built.** Two were considered; pentaxis93 chose the
first.

1. **A `publish` subcommand of `register` (chosen).** Beside `render`,
   using its code directly, running `git` and `rad` behind a seam the tests
   replace, as `descriptions` does through `forges.rs`. The refusals and
   failures are tested against local repositories. Costs more code than a
   script, and renames `bin/publish` to `cargo run -- publish` in the arc
   and README, matching how `render` and `descriptions` are run.
2. **A `bin/publish` shell script.** About forty lines and easy to read, but
   untestable short of a real publish, and logic in shell where AGENTS.md
   wants Rust.

## Setting up the repository

A delegate updates the identity once, before the first publish, in one
proposal. The threshold of 1 governs canonical references only: a change to
the identity takes effect once a majority of the delegates, two of the
three, accept it, so a second delegate runs `rad id accept` on the
revision and syncs.

```sh
rad id update --title "Configure pages and shorten the description" \
  --payload xyz.radicle.crefs rules '{ "refs/heads/pages": { "allow": "delegates", "threshold": 1 } }' \
  --payload xyz.radicle.project description '"pentaxis93'\''s home page and project register"'
rad sync
```

If `rad` does not take two `--payload` options in one proposal, two
proposals, one per payload, do the same.

The rule has the shape WeForge's own identity uses for `refs/tags/*`. The
description is shortened at its home rather than kept by hand here
(pentaxis93's decision, 2026-10-30), so the page keeps its wording and the
repository matches the register's style of a few understated words.

Then, in a change to `main`, the register entry gains
`{ kind = "weforge", url = "https://weforge.build/rad:z4ZDkDzcL752P8qzZrQXuUen1Yc8K" }`
beside its `site` home, which stays (publish by declaration kept it), and
`cargo run -- descriptions` is run. It should report the entry as read
from the repository and change nothing; if it changes the description, the
identity update has not reached local storage yet.

## Publishing

`cargo run -- publish` takes the same `--root` as the other subcommands.
It reads the seed at its clone URL, `https://seed.weforge.build/<rid>.git`,
anonymously with `git ls-remote` and `git fetch`, since that is what Pages
reads; the RID comes from `rad inspect` in the root, not from a constant.
In order:

1. **Refuses**, with a message saying what to do, and changes nothing, when:
   - the working tree has uncommitted or untracked changes (ignored files,
     such as `public/` and `target/`, do not count);
   - `HEAD` is not the commit the seed serves as `refs/heads/main`. The
     message says whether the checkout is behind, ahead or apart, or, when
     the seed's `main` is not in the local object store, that it has not
     been fetched;
   - the identity has no `xyz.radicle.crefs` rule for `refs/heads/pages`,
     read with `rad inspect --identity`; the message names the rule and
     the command above. It checks the rule, not the ref, because a `pages`
     pushed before its rule needs one more pushed commit to become
     canonical;
   - the seed's `refs/rad/id` is not the local identity's head, so the seed
     may not have the rule yet; the message says to run `rad sync`.
2. **Renders** `HEAD` with unit 1's render into a fresh temporary
   directory. Since the tree is clean, the checkout is `HEAD`. A render that
   reports problems stops the publish, and `pages` is untouched.
3. **Finds the parent**: the newer of the seed's `refs/heads/pages`,
   fetched from the clone URL, and this delegate's own `pages` on its node,
   when one descends from the other. The seed's continues a history
   another delegate or machine moved; this delegate's own continues a
   publish of its that the seed has not taken yet. With neither, the commit
   is an orphan root. When they have diverged, as when a publish from this
   machine never reached the seed and another delegate has published
   since, it refuses, names both commits and says how to recover: move its
   own `pages` back to the seed's. Syncing the unpublished commit instead
   would not help: while two delegates' `pages` have diverged, the seed
   cannot move its canonical `pages` for any of them.
4. **Makes no commit** when the rendered tree equals the parent's tree, and
   goes on to push and confirm the parent if the seed does not serve it
   yet. When the seed already serves it, it says so, naming the seed's
   `pages` commit and the `main` it was published from, and stops with
   success.
5. **Commits** the rendered tree as a child of the parent, with the message
   `Publish main at <full commit id>`, using git plumbing with a temporary
   index (`GIT_INDEX_FILE`, `write-tree`, `commit-tree`), so the checkout,
   its index and its branches are untouched and an interrupted publish
   leaves nothing behind. `pages` holds only the served files and is never
   merged into `main`.
6. **Pushes** the commit to `refs/heads/pages` on the `rad` remote, never
   forcing, then sets the local `refs/heads/pages` to it, and runs
   `rad sync --announce` so the seed takes it.
7. **Confirms** that the seed lists `refs/heads/pages` at the pushed
   commit, waiting a bounded time, and fails saying what it saw if it does
   not. Running `publish` again after such a failure finds the same commit
   in step 3 and pushes and confirms it again.

It sends nothing to Pages. With the declaration on `main`, Pages' poll
deploys the canonical `pages` tip on its next run, which starts five minutes
after the previous one ends; a slow first fetch is recorded by the run
after that.

## Documents

- The arc's unit 2 row reads "`cargo run -- publish` commits, pushes and
  confirms the ref" for "`bin/publish` …", and unit 4's first step names
  `cargo run -- publish`.
- The README's "Publishing" section says how to publish: commit, push
  `main`, run `cargo run -- publish`, and that it refuses anything that is
  not canonical `main`. Its command block lists `cargo run -- publish`
  beside `render`.
- AGENTS.md and the README stop saying `descriptions` is the only command
  that reads a forge: `descriptions` reads Radicle and GitHub, `publish`
  reads and pushes to the seed, and `bin/check` reads none.
- `.gitignore` gains `/.claude/`, the agent harness's local state, which
  would otherwise count as untracked and block every publish from a
  checkout that has it.
- Publish by declaration's spec is a record of its time and keeps
  `bin/publish`.

## Done when

The identity carries the rule and the short description; the register entry
has its `weforge` home and `descriptions` leaves it unchanged; `bin/check`
passes with the publish tests in it; and `cargo run -- publish` has made
the first `pages` commit, which an anonymous
`git ls-remote https://seed.weforge.build/z4ZDkDzcL752P8qzZrQXuUen1Yc8K.git refs/heads/pages`
lists. Pages may deploy it at once, since the declaration is already on
`main`; confirming that is unit 4.

## How it lands

The identity updates come first. The code, the register entry, the
`.gitignore` entry and the documents then go to `main` as one Radicle patch,
reviewed and merged by the plan without stopping, as the earlier patches
here were (pentaxis93's decision, 2026-10-30). The plan stops for
pentaxis93's go-ahead before each identity update and before the first push
of `pages`, which is the step that changes the live site.

## Left to the builder

- How the tests stand in for the forge. They run the real `git` against
  local repositories, one standing in for the seed's clone URL and one for
  the `rad` remote, both parameters the tests set, and fake only `rad`
  (`inspect` and `sync`), as `descriptions` fakes it through `forges.rs`.
  The refusals, nothing to publish, the orphan first commit, continuing
  another machine's `pages`, a rerun after an unconfirmed push, diverged
  `pages`, and a seed that does not show the push must each be tested
  without a network.
- How long the confirmation waits.
- How the local identity's head is read for the comparison with the
  seed's `refs/rad/id`.
- Whether a fetch is skipped when the seed's commit is already local.
- Message wording.

## My calls (open to change)

- The parent of a new `pages` commit is the newer of the seed's `pages`
  and this delegate's own, so neither another machine's publish nor this
  machine's unconfirmed one is lost, and a rerun never wedges.
- Untracked files count as dirty, since a render could read one.
- A push that would need forcing is refused rather than forced, since
  forcing could drop a publish.
- Building the commit with a temporary index, the test seam, one identity
  proposal, `rad sync --announce` after the push, and the check of the
  seed's identity were taken from an outside review on 2026-10-30.
- AGENTS.md's line on which commands read a forge is corrected, since it
  would otherwise be false.
- Local `main` is behind the seed's (13314e2 against ba51236); the plan
  starts by bringing it up to date.
