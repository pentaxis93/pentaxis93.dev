# pentaxis93.dev: Repository and Publish Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Finish putting the repository on WeForge (identity rule, short description, `weforge` home) and add `cargo run -- publish`, which commits the rendering of canonical `main` to a canonical `pages` branch, then make the first publish with it.

**Architecture:** A new `publish` subcommand of `register`. `src/radicle.rs` is the seam for `rad` (`inspect`, `sync`), built on `forges.rs`'s `Runner`; `src/git.rs` runs the real `git` in the checkout; `src/publish.rs` checks, renders with `build`, finds the parent, commits with a temporary index, pushes and confirms. Tests in `tests/publish.rs` run real `git` against three local repositories (checkout, node, seed) and fake only `rad`.

**Tech Stack:** Rust 1.98.0, edition 2024, the existing crates (clap, serde_json, tempfile, thiserror); `git` 2.29 or later and `rad` as programs. No new dependency.

**Spec:** `docs/superpowers/specs/2026-10-29-repository-and-publish-design.md`. Read it first; this plan says where each part goes and which test proves it.

## Global Constraints

- RID `rad:z4ZDkDzcL752P8qzZrQXuUen1Yc8K`; clone URL, case kept: `https://seed.weforge.build/z4ZDkDzcL752P8qzZrQXuUen1Yc8K.git`. The code derives it from `rad inspect`, never from a constant RID: `https://seed.weforge.build/<rid without "rad:">.git`.
- `pages` commit message, exactly: `Publish main at <full 40-hex commit id>`.
- Never force a push, never switch branches, never write the checkout's index or working tree. The only ref `publish` writes in the checkout is `refs/heads/pages`, after a successful push.
- No network library (AGENTS.md): `git` and `rad` run as programs. The tests read no forge and start no `rad`.
- `bin/check` passes after every task. Never commit `public/`.
- Code reads like the surrounding code: module doc comment, `///` on every public item with `# Errors` sections, one-line messages built with `format!`, `Problems` for refusals, clippy pedantic clean, no `unwrap` outside tests.
- Commit messages: an imperative subject, a body saying why, ending with the session's `Claude-Session:` line.
- Stop for pentaxis93's go-ahead before each identity update (Task 2) and before the first push of `pages` (Task 9). Everything between lands as one Radicle patch, reviewed and merged without stopping.

## Review Focus

1. **A checkout on a branch named `pages`.** Setting the local `refs/heads/pages` would move the checked-out branch and leave the tree dirty. Expected: refused up front, nothing changed. Test `refuses_on_the_pages_branch` (Task 4).
2. **Git configuration the temporary index inherits.** `.git/info/exclude` or a global `core.excludesFile` that ignores `*.jpg` or `*.toml` would silently drop a served file. Expected: the `pages` tree holds exactly the three output files. Test `excluded_names_are_still_published` (Task 5).
3. **A detached `HEAD`, or a branch other than `main`, at the seed's `main`.** The spec says the branch does not matter. Expected: it publishes. Test `publishes_from_a_detached_head` (Task 5).
4. **`rad sync --announce` reports failure though the seed took the commit.** Expected: the confirmation decides; the sync failure is a line of the report, not a refusal. Test `a_failed_announce_still_confirms` (Task 5).
5. **A seed that cannot be read or serves no `main`.** Expected: a refusal naming the seed URL, nothing changed. Test `refuses_an_unreadable_seed` (Task 4).

---

### Task 1: Bring `main` up to date and start the branch

**Files:** none changed; the spec and this plan are committed.

- [ ] **Step 1: Fast-forward `main` and branch from it**

```sh
git fetch rad
git branch -f main rad/main          # 13314e2 -> ba51236, a fast-forward
git switch -c repository-and-publish main
```

The uncommitted spec and this plan come along in the working tree (`declared-pages` is at `ba51236` too). Expected: `git log -1 --format=%h` prints `ba51236`; `git status --short` lists only the spec, this plan and `.claude/`.

- [ ] **Step 2: Commit the design and the plan**

```sh
git add docs/superpowers/specs/2026-10-29-repository-and-publish-design.md \
        docs/superpowers/plans/2026-10-30-repository-and-publish.md
git commit
```

Subject `Design and plan unit 2: publish canonical main`; the body says unit 2 is settled against `main` at ba51236 and publishing becomes `cargo run -- publish`.

---

### Task 2: Update the identity — STOP for go-ahead first

Ask pentaxis93 before running anything here: it changes the repository's identity for every delegate.

- [ ] **Step 1: Propose both payloads in one update**

Run the spec's command exactly (section "Setting up the repository"):

```sh
rad id update --title "Configure pages and shorten the description" \
  --payload xyz.radicle.crefs rules '{ "refs/heads/pages": { "allow": "delegates", "threshold": 1 } }' \
  --payload xyz.radicle.project description '"pentaxis93'\''s home page and project register"'
```

If `rad` rejects the second `--payload`, run two updates, one payload each, with titles `Configure pages canonical branch` and `Shorten the description`.

- [ ] **Step 2: Sync and verify**

```sh
rad sync
rad inspect --identity
git ls-remote https://seed.weforge.build/z4ZDkDzcL752P8qzZrQXuUen1Yc8K.git refs/rad/id
rad inspect --history | head -1
```

Expected: the identity shows `xyz.radicle.crefs` with the `refs/heads/pages` rule and the description `pentaxis93's home page and project register`; the seed's `refs/rad/id` equals the commit on the first line of `--history`. `rad id list` shows the update as accepted.

---

### Task 3: The Radicle seam

**Files:**
- Modify: `src/forges.rs` (`run` and `one_line` become shareable; the tests' script runner is shared)
- Create: `src/radicle.rs`
- Modify: `src/lib.rs` (`pub mod radicle;`, and the crate doc mentions publishing)

**Interfaces:**
- Consumes: `forges::Runner`, `register::is_rid`.
- Produces:
  - `pub fn forges::run(program: &str, args: &[&str]) -> Result<(i32, String), String>` (was private) and `pub(crate) fn forges::one_line(text: &str) -> String`.
  - `#[cfg(test)] pub(crate) fn forges::script(script: &Script) -> (Runner, Calls)`: the runner half of today's `scripted`, which then wraps it; `Answer`, `Script` and `Calls` move with it as `pub(crate)` test types.
  - In `src/radicle.rs`:

```rust
/// What a publish needs from the repository's identity.
pub struct Identity {
    /// The commit of the identity's latest accepted revision.
    pub head: String,
    /// Whether `xyz.radicle.crefs` has a rule for `refs/heads/pages`.
    pub pages_rule: bool,
}

pub trait Radicle {
    /// The RID of the repository at `root`: `rad inspect <root>`.
    fn rid(&self, root: &Path) -> Result<String, String>;
    /// `rad inspect --identity <rid>` and `rad inspect --history <rid>`.
    fn identity(&self, rid: &str) -> Result<Identity, String>;
    /// `rad sync --announce <rid>`.
    fn announce(&self, rid: &str) -> Result<(), String>;
}

pub struct Rad { run: Runner }
impl Rad { pub fn new() -> Self; pub fn with_runner(run: Runner) -> Self }  // + Default
impl Radicle for Rad { … }
```

- [ ] **Step 1: Write the failing tests** in `src/radicle.rs`'s `tests` module, scripted with `forges::script` as `forges.rs` does:

```rust
#[test]
fn rid_is_read_from_the_root() {
    let (run, calls) = script(&[("rad inspect", Ok((0, "rad:z4ZDkDzcL752P8qzZrQXuUen1Yc8K\n")))]);
    let rad = Rad::with_runner(run);
    assert_eq!(rad.rid(Path::new("/r")), Ok("rad:z4ZDkDzcL752P8qzZrQXuUen1Yc8K".into()));
    assert_eq!(*calls.borrow(), ["rad inspect /r"]);
}

#[test]
fn rid_failures() {
    // exit 1 with "✗ Error: not a repository\n" -> Err starting "✗ Error: not a repository", one line
    // exit 0 with "nonsense\n"                   -> Err("rad inspect /r printed no RID")
}

#[test]
fn identity_reads_the_rule_and_the_head() {
    // --identity prints {"payload": {"xyz.radicle.crefs": {"rules": {"refs/heads/pages":
    //   {"allow": "delegates", "threshold": 1}}}, "xyz.radicle.project": {...}}, "delegates": [...], "threshold": 1}
    // --history prints "commit 1aeeda6301d2b2b26fd92e2c190fe4690c728247\nparent a4ec…\n…"
    // -> Identity { head: "1aeeda63…c728247", pages_rule: true }
    // calls == ["rad inspect --identity rad:zX", "rad inspect --history rad:zX"]
}

#[test]
fn identity_without_the_rule() {
    // no xyz.radicle.crefs; and crefs whose rules hold only "refs/tags/*" -> pages_rule: false both times
}

#[test]
fn identity_failures() {
    // --identity not JSON          -> Err("rad inspect --identity rad:zX did not print an identity")
    // --history with no commit line -> Err("rad inspect --history rad:zX printed no revision")
    // either exiting non-zero       -> its message on one line
}

#[test]
fn announce_runs_sync() {
    // exit 0 -> Ok(()), calls == ["rad sync --announce rad:zX"]; exit 1 "timed out\n" -> Err("rad sync --announce failed: timed out")
}
```

`Identity` derives `Debug, PartialEq, Eq` for these assertions.

- [ ] **Step 2: Run them to see them fail**

Run: `cargo test --lib radicle`
Expected: compile error, `radicle` has no `Rad`.

- [ ] **Step 3: Implement `src/radicle.rs`**

`rid` takes the first whitespace-separated word of the output that `is_rid` accepts. `identity` parses `--identity` with `serde_json::Value` and tests `payload["xyz.radicle.crefs"]["rules"]["refs/heads/pages"]` is an object; the head is the first line of `--history` of the form `commit <40 hex>`. Errors are one line, through `one_line`, in the wording the tests pin.

- [ ] **Step 4: Run the tests**

Run: `cargo test --lib` — Expected: PASS, the `forges` tests included. Then `bin/check` exits 0.

- [ ] **Step 5: Commit**

Subject `Read the identity and announce through rad`; the body says `publish` needs the RID, the `pages` rule and the identity's head, and fakes `rad` the way `descriptions` does.

---

### Task 4: Refuse what is not canonical `main`

**Files:**
- Create: `src/git.rs`
- Create: `src/publish.rs`
- Modify: `src/lib.rs` (`pub mod git; pub mod publish;`)
- Test: `tests/publish.rs`

**Interfaces:**
- Consumes: `radicle::{Radicle, Identity}`, `Problems`.
- Produces:

```rust
// src/git.rs: the real git, run in one directory.
pub struct Git<'a> { dir: &'a Path, env: &'a [(String, String)] }
impl<'a> Git<'a> {
    pub fn new(dir: &'a Path, env: &'a [(String, String)]) -> Self;
    /// Trimmed standard output; Err("git <args> failed: <stderr on one line>").
    pub fn run(&self, args: &[&str]) -> Result<String, String>;
    /// As `run`, with extra environment such as `GIT_INDEX_FILE`.
    pub fn run_with(&self, args: &[&str], env: &[(&str, &OsStr)]) -> Result<String, String>;
    /// Exit 0 -> true, 1 -> false, anything else -> Err (for `merge-base --is-ancestor`, `cat-file -e`).
    pub fn test(&self, args: &[&str]) -> Result<bool, String>;
}

// src/publish.rs
pub struct Options {
    /// The seed's clone URL; `None` means `seed_url(rid)`.
    pub seed: Option<String>,
    /// How many times to look for the pushed commit on the seed, and the pause between.
    pub tries: u32,
    pub pause: Duration,
    /// Environment for every `git` run, such as `GIT_CONFIG_GLOBAL`.
    pub git_env: Vec<(String, String)>,
}
impl Options { pub fn live() -> Self }   // seed None, tries 12, pause 5 s, git_env empty
pub fn seed_url(rid: &str) -> String;    // "rad:zAb" -> "https://seed.weforge.build/zAb.git"
/// Publish canonical `main` at `root` to `pages`; the lines to report.
pub fn publish(root: &Path, radicle: &dyn Radicle, options: &Options) -> Result<Vec<String>, Problems>;
```

The node is the push URL of the checkout's `rad` remote (`git remote get-url --push rad`), so tests set it by pointing `rad` at a local bare repository.

- [ ] **Step 1: Write the fixture and the failing tests** in `tests/publish.rs` (`#![allow(clippy::unwrap_used)]` as in `tests/cli.rs`)

The fixture, in one `TempDir`:
- `work/`: the register files as `tests/cli.rs`'s `make_root` writes them, plus `.gitignore` holding `public/`; `git init -b main`, local `user.name`/`user.email`, one commit; remote `rad` with URL `node.git`.
- `node.git/` and `seed.git/`: bare; `main` pushed to both; `seed.git`'s `refs/rad/id` set to the `work` `HEAD` commit (any commit id serves).
- `FakeRad { node, seed, head, pages_rule: Cell<bool>, reaches_seed: Cell<bool>, announce_fails: Cell<bool>, calls: RefCell<Vec<String>> }`: `rid` gives `rad:zTest`; `identity` gives `Identity { head, pages_rule }`; `announce`, when `reaches_seed`, runs `git --git-dir seed.git fetch node.git +refs/heads/pages:refs/heads/pages`, then returns `Err("rad sync --announce failed: timed out")` if `announce_fails`, else `Ok(())`.
- `options()`: `seed: Some(seed.git path)`, `tries: 2`, `pause: Duration::ZERO`, `git_env` = `GIT_CONFIG_GLOBAL=/dev/null`, `GIT_CONFIG_NOSYSTEM=1`.
- Helpers: `git(dir, args) -> String` (same env), `pages(repo) -> Option<String>` (`rev-parse --verify -q refs/heads/pages`), `unchanged(f)` asserting no `pages` in `work`, `node.git` or `seed.git`, `git status --porcelain` in `work` as before the call, and `HEAD`'s symbolic ref as before.

Tests, each asserting `publish(...)` is `Err` whose single line contains the phrase, and `unchanged(f)`:

```rust
#[test] fn refuses_uncommitted_changes()   // modify projects.toml          -> "uncommitted or untracked"
#[test] fn refuses_untracked_files()       // write notes.txt               -> "uncommitted or untracked"
#[test] fn ignored_files_do_not_count()    // write public/x; reaches past the dirty check (Ok in this task)
#[test] fn refuses_on_the_pages_branch()   // git switch -c pages            -> "on the pages branch"
#[test] fn refuses_behind()                // seed main one commit ahead, fetched -> "behind" and both full ids
#[test] fn refuses_ahead()                 // work one commit ahead          -> "ahead", says to push main
#[test] fn refuses_apart()                 // seed main on a sibling commit, fetched -> "apart"
#[test] fn refuses_an_unfetched_main()     // seed main made in another clone -> "has not been fetched"
#[test] fn refuses_without_the_pages_rule()// pages_rule false -> contains "xyz.radicle.crefs", "refs/heads/pages", "rad id update"
#[test] fn refuses_a_stale_seed_identity() // seed refs/rad/id another commit -> "rad sync"
#[test] fn refuses_an_unreadable_seed()    // seed: Some(tmp/"missing.git") -> names that path; seed with no main -> "serves no main"
#[test] fn refuses_without_a_rad_remote()  // git remote remove rad          -> "no rad remote"
```

- [ ] **Step 2: Run them to see them fail**

Run: `cargo test --test publish`
Expected: compile error, no `register::publish`.

- [ ] **Step 3: Implement `src/git.rs` and the checks in `publish`**

Order, each refusal one line saying what to do: `git status --porcelain` non-empty; `git symbolic-ref -q HEAD` is `refs/heads/pages`; `radicle.rid(root)`; `git remote get-url --push rad`; `git ls-remote <seed> refs/heads/main refs/heads/pages refs/rad/id` (keep the `pages` id for Task 5); `git rev-parse HEAD` against the seed's `main`, where unequal means `cat-file -e <main>^{commit}` false → not fetched, else `merge-base --is-ancestor` both ways → behind, ahead, apart; `radicle.identity(rid)` → the rule, then the seed's `refs/rad/id` against `head`. The rule's message gives the command `rad id update --title "Configure pages canonical branch" --payload xyz.radicle.crefs rules '{ "refs/heads/pages": { "allow": "delegates", "threshold": 1 } }'` and says to run `rad sync` after. In this task `publish` returns `Ok(Vec::new())` after the checks; Task 5 replaces that.

- [ ] **Step 4: Run the tests**

Run: `cargo test --test publish` — Expected: PASS. Then `bin/check` exits 0.

- [ ] **Step 5: Commit**

Subject `Refuse to publish anything but canonical main`.

---

### Task 5: Render, commit, push and confirm

**Files:**
- Modify: `src/publish.rs`
- Test: `tests/publish.rs`

**Interfaces:**
- Consumes: `build::build(root, out) -> Result<usize, Problems>`, `build::OUTPUT_FILES`, Task 4's `Git` and checks.
- Produces: `publish` complete. Its `Ok` lines, which Task 6 prints:
  - `published main at <main id> as pages <commit id>` after a confirmed push;
  - `the seed already serves pages at <commit id>, published from main at <main id>` when nothing changed;
  - `<announce error>; looking for the commit on the seed anyway` before either, when `announce` failed.

- [ ] **Step 1: Write the failing tests**

Add a `second(f)` helper: a clone of `seed.git` in `other/` with its own bare `node2.git` as its `rad` remote and its own `FakeRad`, sharing `seed.git`. Give it another `user.name`: two orphan commits of the same tree made in the same second by the same author are the same commit, and the diverged test would pass by accident. And `advance(f, file, text) -> String`: commit a change in `work`, push `main` to `node.git` and `seed.git`, return the commit id (also `other`'s `git pull` when that test needs it).

```rust
#[test] fn first_publish_is_an_orphan()
// Ok line == format!("published main at {head} as pages {c}") where c = seed.git's pages;
// c has no parents; its message is format!("Publish main at {head}");
// ls-tree --name-only c == ["avatar.jpg", "index.html", "projects.toml"], projects.toml's blob equals work's;
// work's refs/heads/pages == c; work's status, symbolic HEAD and .git/index bytes unchanged;
// FakeRad calls contain "announce rad:zTest".

#[test] fn ignored_files_do_not_count()   // extend Task 4's: now publishes
#[test] fn nothing_to_publish()
// publish twice: second Ok line == "the seed already serves pages at {c}, published from main at {head}";
// then advance README.md (not rendered) and publish: same line, seed pages still c.

#[test] fn a_new_main_is_a_child()        // advance projects.toml description; new commit's parent is c

#[test] fn continues_another_machines_pages()
// other publishes first (seed pages = c1, work's node has none); advance projects.toml in work, pull in nothing;
// work publishes: its commit's parent is c1.

#[test] fn a_seed_that_does_not_show_the_push()
// reaches_seed false: Err line contains the commit id, "lists no pages" and "publish again";
// node.git's pages == that commit; seed has none.

#[test] fn a_rerun_after_an_unconfirmed_push()
// as above, then reaches_seed true and publish again: Ok "published main at {head} as pages {same id}";
// no second commit made (node, seed and work all at the first commit).

#[test] fn diverged_pages_are_refused()
// work publishes with reaches_seed false (node pages = o, orphan); other publishes (seed pages = s, orphan);
// advance nothing; work publishes: Err line contains o, s, "rad sync" and "git push --force";
// node, seed and work's pages unchanged.

#[test] fn a_render_problem_stops_the_publish()
// commit "[[project]\n" as projects.toml and push main: Err contains "not valid TOML"; unchanged(f).

#[test] fn excluded_names_are_still_published()
// .git/info/exclude holds "*.jpg\n*.toml\n": tree still lists all three files.

#[test] fn publishes_from_a_detached_head()   // git switch --detach: publishes; HEAD stays detached

#[test] fn a_failed_announce_still_confirms()
// announce_fails true, reaches_seed true: Ok lines == ["rad sync --announce failed: timed out; looking for the commit on the seed anyway",
//   "published main at … as pages …"]
```

- [ ] **Step 2: Run them to see them fail**

Run: `cargo test --test publish`
Expected: the new tests FAIL (`publish` returns no lines and makes no commit).

- [ ] **Step 3: Implement the rest of `publish`**

1. Render with `build(root, &tmp.join("site"))` into a `tempfile::TempDir`; its `Problems` are returned as they are.
2. Parent: the seed's `pages` (from the `ls-remote` in Task 4) and the node's (`git ls-remote <node> refs/heads/pages`). Fetch each only when `cat-file -e <id>^{commit}` is false, with `git fetch --no-tags --no-write-fetch-head <url> refs/heads/pages`. Equal or one an ancestor of the other: the newer; neither: none; else the diverged refusal, naming both ids, with `rad sync` to send the node's, or `git push --force rad <seed's>:refs/heads/pages` once its commit is known never to have been live.
3. Tree: `GIT_INDEX_FILE=<tmp>/index` with `git --work-tree <tmp>/site add --all --force .` then `write-tree`, both through `run_with`. Equal to `<parent>^{tree}`: no commit; if the seed's `pages` is the parent, return the "already serves" line, taking the `main` id from the parent's subject after `Publish main at `.
4. Otherwise `commit-tree <tree> [-p <parent>] -m "Publish main at <HEAD id>"`.
5. `git push <node> <commit>:refs/heads/pages` (no `+`, no `--force`); then `update-ref refs/heads/pages <commit>`; then `radicle.announce(rid)`, a failure becoming the report line above.
6. Confirm: up to `tries` times, `ls-remote <seed> refs/heads/pages` equal to the commit, sleeping `pause` between; else the refusal `the seed lists pages at <id>` or `lists no pages`, `not <commit>; run cargo run -- publish again`.

- [ ] **Step 4: Run the tests**

Run: `cargo test --test publish` — Expected: PASS, Task 4's included. Then `bin/check` exits 0.

- [ ] **Step 5: Commit**

Subject `Publish the rendering of canonical main to pages`; the body names the parent rule and the temporary index.

---

### Task 6: The `publish` command

**Files:**
- Modify: `src/main.rs`
- Test: `tests/cli.rs`

**Interfaces:**
- Consumes: `publish::{publish, Options}`, `radicle::Rad`.
- Produces: `cargo run -- publish [--root DIR]`.

- [ ] **Step 1: Write the failing test** in `tests/cli.rs`

```rust
#[test]
fn publish_refuses_a_dirty_tree() {
    // make_root, track (files staged, uncommitted): run `register publish --root <root>` with the
    // check() env. stdout == ""; stderr contains "uncommitted or untracked"; exit code 1.
}
```

The dirty check comes before any `rad` call, so this runs without `rad` or a network.

- [ ] **Step 2: Run it to see it fail**

Run: `cargo test --test cli publish` — Expected: FAIL, clap reports an unrecognised subcommand.

- [ ] **Step 3: Add `Command::Publish { root: Root }`**, doc `/// Publish canonical main to the pages branch on the seed.`, and `fn run_publish(root: &Path) -> ExitCode` calling `publish(root, &Rad::new(), &Options::live())`: lines through `say`, `Problems` through `warn`, as `render` does.

- [ ] **Step 4: Run the tests** — `cargo test` PASS, then `bin/check` exits 0.

- [ ] **Step 5: Commit** — subject `Add the publish command`.

---

### Task 7: The register entry, `.gitignore` and the documents

**Files:**
- Modify: `projects.toml` (the `pentaxis93-pentaxis93.dev` entry, lines 126–131)
- Modify: `.gitignore`
- Modify: `README.md`, `AGENTS.md`, `docs/superpowers/specs/2026-10-29-pentaxis93-dev-design.md`

Needs Task 2 done: the description is read from the identity.

- [ ] **Step 1: Write the check and run it to see it fail**

```sh
a=docs/superpowers/specs/2026-10-29-pentaxis93-dev-design.md
grep -q 'kind = "weforge", url = "https://weforge.build/rad:z4ZDkDzcL752P8qzZrQXuUen1Yc8K"' projects.toml &&
grep -qx '/.claude/' .gitignore &&
! grep -n 'bin/publish' README.md AGENTS.md "$a" &&
! grep -n -E 'only command that reads a forge|is the one\s*$' README.md AGENTS.md &&
grep -q 'cargo run -- publish' README.md &&
grep -q '`cargo run -- publish` commits, pushes and confirms the ref' "$a" &&
sed -n '/^## Unit 4/,/^## Unit 5/p' "$a" | grep -q 'cargo run -- publish' &&
echo ok
```

Expected: stops without `ok` (the entry has no `weforge` home).

- [ ] **Step 2: The entry.** Make its `homes` `[{ kind = "weforge", url = "https://weforge.build/rad:z4ZDkDzcL752P8qzZrQXuUen1Yc8K" }, { kind = "site", url = "https://pentaxis93.dev" }]`, wrapped as the `weforge` entry's homes are. Then run `cargo run -- descriptions`. Expected: it reports the entry as read from its repository and `git diff projects.toml` shows only the `homes` change. If the description changes, the identity update has not reached local storage: run `rad sync --fetch` and repeat.

- [ ] **Step 3: `.gitignore`** gains the line `/.claude/`.

- [ ] **Step 4: The documents**, as the spec's "Documents" section says:
- Arc: unit 2's row reads "`cargo run -- publish` commits, pushes and confirms the ref"; unit 4's step 1 says the `pages` commit is the one `cargo run -- publish` last pushed.
- README "Publishing": how to publish (commit, push `main`, run `cargo run -- publish`), that it refuses anything that is not canonical `main`, then the existing sentences on the poll and the addresses. The command block gains `cargo run -- publish                   # commits the rendering of canonical main to pages and pushes it` (aligned with the others).
- README "Descriptions" and AGENTS.md "Checks": `descriptions` reads Radicle and GitHub, `publish` reads and pushes to the seed, `bin/check` reads none.

- [ ] **Step 5: Run the check** — `ok`; `bin/check` exits 0; `git diff --check` prints nothing.

- [ ] **Step 6: Commit** — subject `Give the register's own entry its WeForge home`, or two commits if the documents read better apart (`Document publishing`).

---

### Task 8: Land the patch

- [ ] **Step 1: Review the branch** with a fresh reviewer on the whole diff against `main` (superpowers:requesting-code-review), with the spec and this plan's Review Focus. Fix what it confirms.
- [ ] **Step 2: Open, merge and push** following the weforge:radicle skill: open the patch from `repository-and-publish`, merge it to `main` without stopping (pentaxis93's decision, 2026-10-30), push `main`, `rad sync`. Expected: `git ls-remote https://seed.weforge.build/z4ZDkDzcL752P8qzZrQXuUen1Yc8K.git refs/heads/main` equals local `main`.

---

### Task 9: The first publish — STOP for go-ahead first

Ask pentaxis93 before Step 2: the push changes what Pages will serve.

- [ ] **Step 1: Check out the canonical `main`**

```sh
git switch main && git status --short
```

Expected: nothing listed (`.claude/` is ignored now).

- [ ] **Step 2: Publish**

Run: `cargo run -- publish`
Expected: `published main at <main> as pages <commit>`, exit 0.

- [ ] **Step 3: Verify anonymously**

```sh
git ls-remote https://seed.weforge.build/z4ZDkDzcL752P8qzZrQXuUen1Yc8K.git refs/heads/pages
cargo run -- publish
```

Expected: the first lists `<commit>`; the second prints `the seed already serves pages at <commit>, published from main at <main>`. Report both to pentaxis93; confirming the deploy is unit 4.
