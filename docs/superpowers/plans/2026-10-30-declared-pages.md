# pentaxis93.dev: Publish by Declaration Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Commit the two `.weforge` declaration files and revise the arc, unit 2 and the README so they describe publishing by declaration, with going live split into the derived address (unit 4) and pentaxis93.dev (unit 5).

**Architecture:** No code changes. One file pair declares the site; three documents are rewritten in place. Each task's test is a set of `grep` and `tomllib` checks that fail before the edit and pass after, plus `bin/check`.

**Tech Stack:** TOML, Markdown. `python3 -I -c 'import tomllib …'` to parse the TOML (Python is already used for the preview); `bin/check` for the repository.

**Spec:** `docs/superpowers/specs/2026-10-30-declared-pages-design.md`. Every revision below is stated there; this plan says where each goes and how to prove it landed.

## Global Constraints

- Branch `declared-pages`, already holding the design commit, "Design: publish by declaration". Never commit `public/`.
- Derived address, exactly: `https://z4zdkdzcl752p8qzzrqxuuen1yc8k.weforge.page/` (lowercased RID).
- Clone URL, exactly, case kept: `https://seed.weforge.build/z4ZDkDzcL752P8qzZrQXuUen1Yc8K.git`.
- Address records: `A 65.109.66.251`, `AAAA 2a01:4f9:5a:434a::10`.
- Call `seed.weforge.build` "the seed", never "the server".
- No `PUT`, no plain-HTTP first deploy, no site-root override remains in any revised document.
- Prose matches the documents around it: plain declarative sentences, wrapped at 78 columns, no bullet where the source uses a paragraph.
- Commit messages follow the repository's style: an imperative subject (`Design: …` for design documents), a body saying why.

## Review Focus

1. **A domain declared too early.** `pages.toml` must carry no `domains` key until unit 5; a declared domain without its TXT record is skipped, but it misstates the plan. Task 1 checks the key is absent.
2. **The RID's case.** The clone URL keeps its case; only the derived address is lowercased. A lowercased clone URL can name a different repository. Tasks 2 and 3 grep for the exact strings.
3. **The rule pushed after `pages`.** A `pages` branch pushed before its canonical rule was accepted needs one more pushed commit before the seed exposes it (weforge-infra `docs/operations.md`, "Publish a site"). Unit 2 must keep its rule-before-push check and say why. Task 3 checks it.
4. **Declared but not canonical.** The files act only at the canonical default head: committed on a branch or in an open patch they do nothing. Unit 4's steps must say "canonical". Task 2 checks it.
5. **A stale goal.** The arc's goal "Publishable to a `pages` branch before Pages exists; live the moment it does" no longer matches: Pages exists and goes live by poll. Task 2 rewrites and checks it.

---

### Task 1: Declare the site

**Files:**
- Create: `.weforge/config.toml`
- Create: `.weforge/pages.toml`

**Interfaces:**
- Produces: the two files at the paths above, which Tasks 2 and 3 describe.

- [ ] **Step 1: Write the check and run it to see it fail**

```sh
python3 -I -c '
import tomllib
c = tomllib.load(open(".weforge/config.toml", "rb"))
p = tomllib.load(open(".weforge/pages.toml", "rb"))
assert c == {"forge": {"seed": "seed.weforge.build"}}, c
assert p == {"enabled": True}, p
print("ok")'
```

Expected: `FileNotFoundError` for `.weforge/config.toml`.

- [ ] **Step 2: Create the files**

`.weforge/config.toml`, exactly:

```toml
[forge]
seed = "seed.weforge.build"
```

`.weforge/pages.toml`, exactly:

```toml
enabled = true
```

No comments in either file: the design and README say why they exist.

- [ ] **Step 3: Run the check again**

Expected: `ok`. Then `bin/check` exits 0.

- [ ] **Step 4: Commit**

```sh
git add .weforge/config.toml .weforge/pages.toml
git commit
```

Subject `Declare the site to WeForge Pages`; the body says the files turn Pages on at the derived address only, that unit 5 adds the domain, and that `config.toml` is written by hand until weforge issue 1a00a38 makes `weforge init` write it.

---

### Task 2: Revise the arc

**Files:**
- Modify: `docs/superpowers/specs/2026-10-29-pentaxis93-dev-design.md`

**Interfaces:**
- Consumes: Task 1's files, by path.
- Produces: units numbered 1 to 5; unit 4 "Go-live at the derived address", unit 5 "pentaxis93.dev". Task 3's README text names them.

- [ ] **Step 1: Write the check and run it to see it fail**

```sh
f=docs/superpowers/specs/2026-10-29-pentaxis93-dev-design.md
! grep -n -E 'PUT|one HTTP request|plain HTTP|overrid|before Pages exists|the site has one name' "$f" &&
grep -q 'z4zdkdzcl752p8qzzrqxuuen1yc8k.weforge.page' "$f" &&
grep -q 'https://seed.weforge.build/<rid>.git' "$f" &&
grep -q '^| 5\. pentaxis93.dev |' "$f" &&
grep -q '^## Unit 5: pentaxis93.dev' "$f" &&
grep -q '\.weforge/pages.toml' "$f" &&
sed -n '/^## Unit 4/,/^## Unit 5/p' "$f" | grep -q 'canonical' &&
echo ok
```

Expected: the first `grep` prints the `PUT` lines and the chain stops without `ok`.

- [ ] **Step 2: Revise the document**

Make each revision the design's "The arc" section lists, in these places:

- Header: add a line saying it was revised again on 2026-10-30, when Pages moved to publishing by declaration.
- Goals: replace the last goal with one saying the site goes live once its declaration and `pages` branch are canonical, first at the derived address.
- Non-goals: replace "No forge-provided subdomains…" as the design says.
- Serving, option 3: replace the "publishes from a clone URL with one HTTP request…" sentence as the design says. Keep "so it works with Radicle, which has no webhooks" only if it still holds; the poll is now the reason.
- Units table and the bullet list under it: unit 4 renamed and its "Done when" changed; a row and bullet for unit 5.
- Contracts: rewrite Authorization, Redeploy and First deploy; keep Source and Address; rewrite the closing paragraph on what unit 3 settled.
- Replace "## Unit 4: go-live" with "## Unit 4: go-live at the derived address" and its steps, then add "## Unit 5: pentaxis93.dev" with its steps, both as numbered lists like the current unit 4. Unit 4's steps say the two files and `pages` must be canonical. Unit 5's steps keep the current warning that the TXT value keeps the RID's case.
- Not this arc: replace the forge-subdomains bullet with the note about the derived address.

- [ ] **Step 3: Run the check again**

Expected: `ok`. Then `bin/check` exits 0 and `git diff --check` prints nothing.

- [ ] **Step 4: Commit**

Subject `Design: publish the arc by declaration`; the body names issue 8ca982d and summarises the contract changes and the unit 4/5 split.

---

### Task 3: Revise unit 2 and the README

**Files:**
- Modify: `docs/superpowers/specs/2026-10-29-repository-and-publish-design.md`
- Modify: `README.md` (the "Publishing" section, lines 80–84)

**Interfaces:**
- Consumes: Task 1's file paths; Task 2's unit names.

- [ ] **Step 1: Write the check and run it to see it fail**

```sh
u=docs/superpowers/specs/2026-10-29-repository-and-publish-design.md
! grep -n -E 'PUT|overrid|redeploy|one delegate' "$u" README.md &&
grep -q 'https://seed.weforge.build/<rid>.git refs/heads/pages' "$u" &&
grep -q 'three delegates' "$u" &&
grep -q 'one more' "$u" &&
grep -q '\.weforge/' README.md &&
grep -q 'z4zdkdzcl752p8qzzrqxuuen1yc8k.weforge.page' README.md &&
! grep -q 'not built yet' README.md &&
echo ok
```

Expected: the first `grep` prints the `PUT` lines and the chain stops without `ok`.

Note: `not built yet` must not survive in the README's old sentence; if the new text says `bin/publish` is still to be built, word it another way (for example "unit 2 adds `bin/publish`").

- [ ] **Step 2: Revise unit 2**

As the design's "Unit 2" section says:

- The opening paragraph drops "then asks Pages to redeploy".
- Constraints: "with one delegate is immediately" becomes the actual state, three delegates with threshold 1. Add that `.weforge/config.toml` and `.weforge/pages.toml` are already on `main`, landed by the declared-pages change.
- Build and publish: the rule-before-push check stays, with the reason now including that a `pages` pushed before its rule is accepted needs one more pushed commit to become canonical. The confirmation becomes `git ls-remote https://seed.weforge.build/<rid>.git refs/heads/pages`, the top-level branch Pages reads. The whole `PUT` bullet goes; in its place, one sentence that `bin/publish` sends nothing to Pages, whose poll deploys the pushed tip.
- Left to the builder: unchanged.

- [ ] **Step 3: Revise the README's "Publishing" section**

Replace its paragraph with one saying: the site is declared to WeForge Pages in `.weforge/`; unit 2 adds `bin/publish`, which puts the rendered page on the `pages` branch; Pages publishes it within a poll at `https://z4zdkdzcl752p8qzzrqxuuen1yc8k.weforge.page/`, and at pentaxis93.dev once unit 5 adds the domain. Keep the link to the arc.

- [ ] **Step 4: Run the check again**

Expected: `ok`. Then `bin/check` exits 0 and `git diff --check` prints nothing.

- [ ] **Step 5: Commit**

Subject `Design: publish unit 2 by declaration`; the body says the `PUT` and the site-root override go and the README follows.

---

### Task 4: Report and close the issues

Runs after the branch is merged to `main` and `main` is pushed, so the merge commit is canonical. Ask pentaxis93 before posting: the comments go to other repositories.

- [ ] **Step 1: Report to the homes**

Comment on weforge-infra (`rad:z4UfkCMB1pmskpWMQUutj8yr7aLF3`) issues bc8a7a1 (for 8ca982d) and aa29d7b (for acca6a7), each naming the merge commit, what merged, and that `pages.toml` declares no domain until unit 5, by pentaxis93's decision, which departs from the file 8ca982d showed.

- [ ] **Step 2: Close this repository's issues**

Comment the merge commit on 8ca982d and acca6a7, then `rad issue state --solved` each. Expected: `rad issue list` no longer shows either as open.
