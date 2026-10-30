# pentaxis93.dev Unit 1: Register and Page Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A hand-edited `projects.toml` register, validated and rendered by `bin/render` into a one-screen static page plus the served register, with a local check.

**Architecture:** One standard-library Python script, `bin/render`, parses and validates the register into dataclasses, renders the register as an HTML fragment, substitutes it into `site/index.html.template` with `string.Template`, and writes `index.html`, `avatar.jpg` and `projects.toml` into an output directory. `checks/check.py` runs the unit tests, renders into a temporary directory and scans the page's `<a>` links. Nothing is pushed or served in this unit.

**Tech Stack:** Python 3.11+ standard library only (`tomllib`, `dataclasses`, `html`, `html.parser`, `string`, `unittest`), git.

**Spec:** `docs/superpowers/specs/2026-10-29-register-and-page-design.md` (unit 1 of the arc `docs/superpowers/specs/2026-10-29-pentaxis93-dev-design.md`). Read both before starting.

## Global Constraints

- Python 3.11 is the floor: no syntax or library newer than 3.11 (no PEP 695 `type` statements or generic syntax, no `itertools.batched`). Every module starts with `from __future__ import annotations`, as pentaxis93-library's `bin/catalogue` does.
- Standard library only. No templating library, no CSS toolchain, no JavaScript anywhere in the output.
- Groups, in render order: `weforge`, `pentaxis93`, `tesserine`, `earlier`. Statuses: `active`, `attic`, `retired`. Home kinds: `weforge`, `github`, `site`.
- Fields of a `[[project]]`: required `name`, `line`, `group`, `status`, `homes`; optional `note`. Nothing else.
- Every home `url` starts with `https://`. A `weforge` home's URL matches `^https://weforge\.build/rad:z[1-9A-HJ-NP-Za-km-z]+$`.
- The line, verbatim: `Before enlightenment: write code, fix bugs. After enlightenment: write code, fix bugs.`
- The head's alternate link, verbatim: `<link rel="alternate" type="application/toml" href="/projects.toml">`.
- Rendering is deterministic: same inputs, same bytes; no timestamps.
- An entry with no homes stays in `projects.toml` and is not rendered; it must have a `note`.
- Tests run with `python3 -m unittest discover -s tests`; the full check is `python3 checks/check.py`.

## Review Focus

1. Register text containing `&`, `<`, `>` or `"` (a `line`, `note`, `name` or a URL with a query string) must come out escaped, never as markup. Test in Task 2.
2. Wrong TOML types (`name = 5`, `homes = "x"`, a home missing `url`, a home with an extra key, `note = ""`, a whitespace-only `name`) must be reported as register problems naming the entry, not raise a traceback. Test in Task 1.
3. A TOML syntax error must give one readable problem and exit 1 with no traceback and no output written. Test in Task 1 (parse) and Task 3 (CLI).
4. Running `bin/render` from any working directory must find the repository's files by the script's location. Test in Task 3.
5. An output directory holding a file the renderer did not write (a stale favicon, a stray note) must make the render refuse, not delete the file and not leave it to be published. Test in Task 3.

---

## File Structure

| Path | Responsibility |
|---|---|
| `bin/render` | Parse and validate the register; render the fragment and page; build the output directory; CLI |
| `site/index.html.template` | The page: head, inline CSS, avatar, name, line, identity paragraph, `$register` placeholder |
| `site/avatar.jpg` | The avatar, 385×385 JPEG, committed once |
| `projects.toml` | The register |
| `checks/check.py` | Runs the tests, renders into a temporary directory, scans `<a>` hrefs |
| `tests/support.py` | Loads `bin/render` and `checks/check.py` as modules for tests |
| `tests/test_register.py` | Parsing and validation |
| `tests/test_render.py` | Fragment, page, build and CLI |
| `tests/test_check.py` | The link scan |
| `.gitignore` | `public/`, `__pycache__/` |
| `README.md`, `AGENTS.md`, `CLAUDE.md` | What the repository is, how to work in it |

The output directory defaults to `public/` at the repository root and is never committed on `main`.

---

### Task 1: Register parsing and validation

**Files:**
- Create: `bin/render` (executable, `#!/usr/bin/env python3`)
- Create: `tests/support.py`, `tests/test_register.py`
- Create: `.gitignore`

**Interfaces:**
- Produces, in `bin/render`:
  - `GROUPS = ("weforge", "pentaxis93", "tesserine", "earlier")`, `STATUSES = ("active", "attic", "retired")`, `KINDS = ("weforge", "github", "site")`
  - `@dataclass(frozen=True) class Home: kind: str; url: str`
  - `@dataclass(frozen=True) class Project: name: str; line: str; group: str; status: str; homes: tuple[Home, ...]; note: str | None`
  - `class RegisterError(Exception)`, constructed with `problems: list[str]`, stored as `.problems`; `str(err)` is the problems joined with newlines.
  - `def parse(text: str) -> list[Project]`: projects in file order; raises `RegisterError` listing every problem found.
- Produces, in `tests/support.py`: `REPO_ROOT: Path`, `load_render()` and `load_check()` returning the modules. Load with `importlib.machinery.SourceFileLoader` plus `importlib.util.spec_from_loader`/`module_from_spec`, and **register the module in `sys.modules` under its name before `exec_module`**: `bin/render` has no `.py` suffix, and `dataclasses` looks the module up in `sys.modules` while building the classes.

Problem messages have the form `project {n} ({label}): {problem}`, with `n` counting from 1 in file order and `label` being `"<name>", group <group>` when those are valid strings, otherwise `unnamed`. A TOML syntax error is the single problem `projects.toml is not valid TOML: {error}`. A top-level key other than `project` is the problem `unknown top-level key "{key}"`.

- [ ] **Step 1: Write the failing tests** in `tests/test_register.py`, a `unittest.TestCase` with a helper `problems(text) -> list[str]` that returns `RegisterError.problems` (failing the test if `parse` succeeds). A valid entry for reuse:

```python
VALID = '''
[[project]]
name = "weforge"
line = "An open-source forge on Radicle."
group = "weforge"
status = "active"
homes = [{ kind = "weforge", url = "https://weforge.build/rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr" },
         { kind = "site", url = "https://weforge.build" }]
'''
```

Tests:
- `test_valid_entry_parses`: `parse(VALID)` equals `[Project("weforge", "An open-source forge on Radicle.", "weforge", "active", (Home("weforge", "https://weforge.build/rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr"), Home("site", "https://weforge.build")), None)]`.
- `test_file_order_is_kept`: three entries come back in file order.
- `test_note_is_kept`: `note = "fork"` comes back as `"fork"`.
- `test_unknown_field`: adding `stars = 3` gives a problem containing `project 1 ("weforge", group weforge)` and `unknown field "stars"`.
- `test_missing_field`: one test per required field (loop with `subTest`), problem contains `missing field "<field>"`.
- `test_unknown_group`, `test_unknown_status`, `test_unknown_kind`: problem contains the bad value in quotes.
- `test_url_must_be_https`: `http://weforge.build` and `weforge.build` each fail with a problem containing `must start with https://`.
- `test_weforge_home_must_be_explorer_page`: `kind = "weforge", url = "https://seed.weforge.build/zyT4.git"` fails with `not an Explorer repository page`.
- `test_no_homes_needs_note`: `homes = []` without `note` fails with `no homes and no note`; with `note = "private on WeForge"` it parses.
- `test_duplicate_name_in_group`: two `commons` in `earlier` fail with a problem on project 2 containing `duplicate name in group earlier, first at project 1`; the same name in `earlier` and `tesserine` parses.
- `test_wrong_types` (Review Focus 2): each of `name = 5`, `name = "  "`, `homes = "x"`, `homes = [{ kind = "github" }]`, `homes = [{ kind = "github", url = "https://github.com/a", label = "x" }]`, `note = ""`, `note = 3` gives at least one problem and no other exception.
- `test_every_problem_reported`: two broken entries give at least two problems, one naming each.
- `test_invalid_toml` (Review Focus 3): `parse("[[project]\n")` gives exactly one problem starting `projects.toml is not valid TOML:`.
- `test_unknown_top_level_key`: `title = "x"` plus `VALID` gives `unknown top-level key "title"`.

- [ ] **Step 2: Run the tests to verify they fail**

Run: `python3 -m unittest discover -s tests -v`
Expected: errors, because `bin/render` does not exist yet.

- [ ] **Step 3: Implement `parse`, the dataclasses and `RegisterError` in `bin/render`**

Use `tomllib.loads`. Check types before values, so a wrong type is a problem and never an exception. Strings must be non-empty after `strip()`. Track first occurrence by `(group, name)` for duplicates. The script's `main` comes in Task 3; guard the module with `if __name__ == "__main__":` from the start. Add `.gitignore` with `public/` and `__pycache__/`.

- [ ] **Step 4: Run the tests to verify they pass**

Run: `python3 -m unittest discover -s tests -v`
Expected: all pass.

- [ ] **Step 5: Commit**

```bash
git add bin/render tests/support.py tests/test_register.py .gitignore
git commit -m "render: parse and validate the register"
```

---

### Task 2: Register fragment

**Files:**
- Modify: `bin/render`
- Create: `tests/test_render.py`

**Interfaces:**
- Consumes: `Project`, `Home`, `GROUPS`, `STATUSES` from Task 1.
- Produces: `GROUP_HEADINGS = {"weforge": "WeForge", "pentaxis93": "pentaxis93", "tesserine": "Tesserine", "earlier": "Earlier"}` and `def render_register(projects: list[Project]) -> str`.

The fragment's shape, which tests and the template's CSS rely on (one element per line, two-space indentation, ending in a newline):

```html
<section class="group" id="group-weforge">
  <h2>WeForge</h2>
  <ul>
    <li class="active"><span class="name">weforge</span> <span class="line">An open-source forge on Radicle.</span> <span class="homes"><a href="https://weforge.build/rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr">weforge</a> <a href="https://weforge.build">site</a></span></li>
  </ul>
</section>
```

When an entry has a note, ` <span class="note">{note}</span>` follows the homes span inside the `li`. Each link's text is its kind.

- [ ] **Step 1: Write the failing tests** in `tests/test_render.py` (class `RegisterFragmentTest`), building `Project` values directly:
- `test_shape`: one active project with two homes renders exactly the block above.
- `test_group_order`: projects given in order `earlier`, `weforge` render `id="group-weforge"` before `id="group-earlier"`.
- `test_status_order_within_group`: file order `retired A`, `active B`, `attic C`, `active D` renders `B`, `D`, `C`, `A`.
- `test_entry_without_homes_is_not_rendered`: a `homes=()` entry's name does not appear.
- `test_empty_group_is_not_rendered`: a group whose only entry has no homes renders no `<section>` and no heading.
- `test_note_rendered`: `note="fork"` gives `<span class="note">fork</span>` inside its `li`.
- `test_escaping` (Review Focus 1): `name="a<b"`, `line='Tom & "Jerry"'`, `note="<i>x</i>"`, `url="https://example.com/?a=1&b=2"` render as `a&lt;b`, `Tom &amp; &quot;Jerry&quot;`, `&lt;i&gt;x&lt;/i&gt;` and `href="https://example.com/?a=1&amp;b=2"`, and the output contains no `<i>`.
- `test_deterministic`: rendering the same list twice gives equal strings.

- [ ] **Step 2: Run to verify they fail**

Run: `python3 -m unittest tests.test_render -v`
Expected: FAIL, `render_register` not defined.

- [ ] **Step 3: Implement `render_register` in `bin/render`**

Order within a group with a stable sort on `STATUSES.index(status)`. Escape every value with `html.escape(value, quote=True)`.

- [ ] **Step 4: Run to verify they pass**

Run: `python3 -m unittest discover -s tests -v`
Expected: all pass.

- [ ] **Step 5: Commit**

```bash
git add bin/render tests/test_render.py
git commit -m "render: render the register as grouped lists"
```

---

### Task 3: Page, avatar, build and CLI

**Files:**
- Create: `site/index.html.template`, `site/avatar.jpg`
- Modify: `bin/render`, `tests/test_render.py`

**Interfaces:**
- Consumes: `parse`, `render_register`, `RegisterError`.
- Produces:
  - `OUTPUT_FILES = ("index.html", "avatar.jpg", "projects.toml")`
  - `class OutputError(Exception)`
  - `def render_page(template: str, projects: list[Project]) -> str`: `string.Template(template).substitute(register=render_register(projects))`. `$register` is the only placeholder; a literal `$` in the template is written `$$`.
  - `def build(root: Path, out: Path) -> int`: reads `root/projects.toml` and `root/site/index.html.template`, copies `root/site/avatar.jpg` and `root/projects.toml` byte for byte, writes `out/index.html`, returns the number of projects rendered. It reads and parses `projects.toml` first, so a broken register is reported even when other files are missing. It parses and renders everything before touching `out`. If `out` exists and contains anything not in `OUTPUT_FILES`, or any of those names is not a regular file, it raises `OutputError` naming the entry and writes nothing. Otherwise it creates `out` if needed and writes the three files.
  - `def main(argv: list[str] | None = None) -> int`: `bin/render [--out DIR]`, root being the parent of the script's directory and `DIR` defaulting to `<root>/public`. On success it prints `rendered {n} projects to {out}` and returns 0. On `RegisterError` or `OutputError` it prints each problem to stderr and returns 1.

The template, in this order (the builder writes the CSS and the paragraph):
- `<!doctype html>`, `<html lang="en">`, `<meta charset="utf-8">`, a viewport meta, `<title>pentaxis93</title>`, `<meta name="description" content="pentaxis93's calling card, and the register of every project, wherever it lives.">`, `<link rel="icon" type="image/jpeg" href="/avatar.jpg">`, the alternate link from Global Constraints, and one `<style>` element.
- CSS: `color-scheme: light dark`, colours for both schemes through `prefers-color-scheme`, readable at 360px wide. Entries with class `attic` or `retired` are set back, at lower contrast but still readable and still linked.
- `<img src="/avatar.jpg" width="385" height="385" alt="pentaxis93's avatar">`, displayed smaller with CSS (`height: auto`).
- `<h1>pentaxis93</h1>`, then the line, verbatim, in its own element.
- One paragraph of hacker identity, drawn from the former GitHub README ("Building agent infrastructure, discipline before code") and from WeForge: an open-source forge on Radicle with no accounts, where every issue, patch and review is signed by the key that made it, and an agent-staffed newspaper reports on what is built there. It links to `https://weforge.build` and to `https://weforge.build/rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr`. Fetch the old README to draw from it: `curl -sL https://raw.githubusercontent.com/pentaxis93/pentaxis93/main/README.md` (try `master` if `main` 404s).
- `$register`.
- No `<script>`.

- [ ] **Step 1: Fetch the avatar**

Run `curl -sL -o site/avatar.jpg 'https://avatars.githubusercontent.com/u/13393192?v=4&s=460'`, then check it with the following. `file` may not be installed.

```sh
python3 - site/avatar.jpg <<'EOF'
import sys
d = open(sys.argv[1], "rb").read()
assert d[:2] == b"\xff\xd8", "not a JPEG"
i = 2
while d[i] == 0xFF and d[i + 1] not in (0xC0, 0xC1, 0xC2):
    i += 2 + int.from_bytes(d[i + 2:i + 4], "big")
print(f"JPEG {int.from_bytes(d[i + 7:i + 9], 'big')}x{int.from_bytes(d[i + 5:i + 7], 'big')}")
EOF
```

Expected: `JPEG 385x385`. Stop and report if it prints anything else.

- [ ] **Step 2: Write the failing tests** in `tests/test_render.py`. Use a helper that makes a temporary root containing `projects.toml` (the Task 1 `VALID` entry plus one `homes = []` entry with a note), `site/index.html.template` copied from the repository, and `site/avatar.jpg` holding `b"\xff\xd8jpeg"`.

Class `PageTest`, against the real template:
- `test_head`: the page contains `<title>pentaxis93</title>`, `<meta name="description"`, `<link rel="icon" type="image/jpeg" href="/avatar.jpg">` and the alternate link, all before `</head>`.
- `test_body`: it contains `width="385" height="385"`, the line verbatim, `href="https://weforge.build"`, `href="https://weforge.build/rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr"` and the rendered register.
- `test_no_script`: no `<script` in the page.
- `test_no_placeholder_left`: no `$register` in the page.

Class `BuildTest`:
- `test_outputs`: `build(root, out)` returns 1 and leaves exactly `OUTPUT_FILES` in `out`, with `avatar.jpg` and `projects.toml` byte-equal to their sources.
- `test_deterministic`: two builds into two directories give byte-equal `index.html`.
- `test_rebuild_over_previous_output`: building twice into the same `out` succeeds.
- `test_invalid_register_writes_nothing` (Review Focus 3): with `projects.toml` set to `[[project]\n`, `build` raises `RegisterError` and `out` does not exist; with a previous good build in `out`, the files are unchanged.
- `test_stray_file_refused` (Review Focus 5): with `out/favicon.ico` present, `build` raises `OutputError` whose message contains `favicon.ico`, and `out/favicon.ico` still exists.

Class `CliTest`, running `bin/render` by subprocess with `sys.executable`:
- `test_cli_from_other_directory` (Review Focus 4): with `cwd` a fresh temporary directory and `--out` pointing at another one, the exit code is 0, stdout matches `rendered \d+ projects to `, and `index.html` exists. This runs against the real repository, so `projects.toml` must exist: until Task 4 adds it, create it in this task with only the `pentaxis93.dev` entry (`group = "pentaxis93"`, `status = "active"`, `homes = [{ kind = "site", url = "https://pentaxis93.dev" }]`, a `line` of your choosing).
- `test_cli_reports_problems`: with a temporary root made by copying `bin/render` into `<tmp>/bin/` alongside a broken `projects.toml`, the exit code is 1, stderr contains `not valid TOML`, and stderr contains no `Traceback`.

- [ ] **Step 3: Run to verify they fail**

Run: `python3 -m unittest discover -s tests -v`
Expected: FAIL, `render_page`/`build` not defined.

- [ ] **Step 4: Write `site/index.html.template` and implement `render_page`, `build`, `main`**

Parse `--out` with `argparse`. Write files with `Path.write_text(..., encoding="utf-8", newline="\n")` and `write_bytes`.

- [ ] **Step 5: Run to verify they pass**

Run: `python3 -m unittest discover -s tests -v`
Expected: all pass.

- [ ] **Step 6: Look at it**

Run: `bin/render && python3 -m http.server -d public 8093`. Open `http://localhost:8093/` at desktop and phone width, in light and dark. Check that the avatar has its aspect, no layout shift, and that set-back entries are visibly secondary but readable. Stop the server.

- [ ] **Step 7: Commit**

```bash
git add site/ bin/render tests/test_render.py projects.toml
git commit -m "render: build the page, avatar and served register"
```

---

### Task 4: Seed the register

**Files:**
- Modify: `projects.toml`

**Interfaces:**
- Consumes: the register format of Task 1; `bin/render`.

The list of entries, their groups, statuses and homes is the spec's **Seed content**. Copy the RIDs from there. This task decides only how each entry is written:

- Order within each group: the spec's order. The `[[project]]` blocks are grouped under one comment line per group, `# WeForge`, `# pentaxis93`, `# Tesserine` and `# Earlier`, in that order.
- **`line`**:
  - WeForge repositories: the repository's description from `rad inspect <rid> --payload`. Private ones you hold locally under `/var/home/core/src/<name>` can use `rad inspect --payload` run in that checkout.
  - GitHub repositories: the description from `curl -s 'https://api.github.com/users/pentaxis93/repos?per_page=100&type=owner'`, and for Tesserine from the Tesserine organisation's repository list. Find the organisation's exact name from the archived repositories' URLs or the former README.
  - Where there is no description, write one plain sentence from the repository's README. Never leave a `line` empty.
- **Homes:**
  - Public WeForge: `{ kind = "weforge", url = "https://weforge.build/rad:<rid>" }`.
  - GitHub: `{ kind = "github", url = "https://github.com/<owner>/<repo>" }`.
  - Sites as full `https://` URLs: `https://weforge.build`, `https://gazette.weforge.build`, `https://aiandi.dev`, `https://5th-avegallery.vercel.app`, `https://pentaxis93.dev`.
- **Private and local:**
  - Private WeForge repositories get `homes = []` and `note = "private on WeForge"`.
  - vane gets `homes = []` and `note = "local only, no remote yet"`.
  - Retired entries keep the spec's retirement note, for example `note = "retired 2026-10-22"` or `"retired 2026-10-27, replaced by weforge-commons ADRs"`. They prefix it with `private on WeForge; ` when they have no homes.
- **Status:**
  - Archived GitHub repositories are `retired`, with no note.
  - The two forks are `attic` with `note = "fork"`.
  - Everything else in Earlier is `active`.
  - pentaxis93.dev has only its `site` home; unit 2 adds the `weforge` home.

Whether something is public was checked on 2026-10-29. Re-check any WeForge entry you mark public with `git ls-remote https://seed.weforge.build/<rid>.git HEAD`. Re-check any GitHub entry you mark archived with the API's `archived` field. Where today's state differs from the spec, follow today's state and list each difference in the commit message.

- [ ] **Step 1: Write `projects.toml`**

- [ ] **Step 2: Render it**

Run: `bin/render`
Expected: exit 0 and `rendered N projects to .../public`, where N is the number of entries with homes. Fix any problem it names.

- [ ] **Step 3: Check the page against the spec**

Serve `public/` as in Task 3 Step 6. Expect:
- groups in the order WeForge, pentaxis93, Tesserine, Earlier;
- no private repository and no vane on the page;
- every link opens.

Spot-check five links with `curl -sI -o /dev/null -w '%{http_code}\n' <url>`. Expect `200` or a redirect.

- [ ] **Step 4: Run the tests**

Run: `python3 -m unittest discover -s tests -v`
Expected: all pass.

- [ ] **Step 5: Commit**

```bash
git add projects.toml
git commit -m "Seed the register from the 2026-10-29 reconnaissance"
```

---

### Task 5: The check and the repository's documents

**Files:**
- Create: `checks/check.py` (executable), `tests/test_check.py`
- Create: `README.md` (replace the empty file), `AGENTS.md`, `CLAUDE.md`

**Interfaces:**
- Consumes: `bin/render`'s CLI (`--out DIR`, exit codes from Task 3).
- Produces: `def bad_links(page: str) -> list[str]` in `checks/check.py`. It returns one message per `<a>` element whose `href` is missing, empty after `strip()`, or has no scheme by `urllib.parse.urlsplit`. Each message quotes the offending `href`, or says `missing href`. `<link>` elements are not scanned. It also provides `def main() -> int`.

`main` runs, in order, stopping at the first failure and printing what failed:
1. `python3 -m unittest discover -s tests` from the repository root;
2. `bin/render --out <tmp>`;
3. `bad_links` over `<tmp>/index.html`;
4. `git diff --check`.

It prints `check passed` and returns 0 when all pass.

- [ ] **Step 1: Write the failing tests** in `tests/test_check.py`, loading the module with `support.load_check()`:
- `test_good_links`: `<a href="https://weforge.build">x</a>` gives `[]`.
- `test_empty_href`: `<a href="">x</a>` and `<a href="  ">x</a>` each give one message.
- `test_missing_href`: `<a>x</a>` gives one message containing `missing href`.
- `test_schemeless_href`: `<a href="weforge.build">x</a>` and `<a href="/projects.toml">x</a>` each give one message containing the href.
- `test_link_elements_ignored`: `<link rel="alternate" href="/projects.toml">` gives `[]`.

- [ ] **Step 2: Run to verify they fail**

Run: `python3 -m unittest tests.test_check -v`
Expected: FAIL, `checks/check.py` does not exist.

- [ ] **Step 3: Implement `checks/check.py`**

Use `html.parser.HTMLParser`, and render into a `tempfile.TemporaryDirectory`.

- [ ] **Step 4: Run the full check**

Run: `python3 checks/check.py`
Expected: `check passed`, exit 0. Then break it on purpose and confirm each failure:
- Put `<a href="weforge.build">` into the template and expect a non-zero exit that quotes the href.
- Add `stars = 1` to an entry in `projects.toml` and expect a non-zero exit that names the entry.

Revert both.

- [ ] **Step 5: Write the documents**

Follow pentaxis93-library and pentaxis93-commons. `CLAUDE.md` is the single line `@AGENTS.md`.

`README.md` says:
- what the site is;
- that `projects.toml` is the source of truth;
- the register's fields, with a link to the spec;
- that an entry without homes stays off the page;
- how to render (`bin/render`), preview (`python3 -m http.server -d public`) and check (`python3 checks/check.py`);
- that publishing is unit 2's.

`AGENTS.md` holds the rules for working here:
- the register wins over the forges, and the build never corrects it;
- standard library only, Python 3.11 floor;
- the check command;
- private entries keep their `note`.

- [ ] **Step 6: Run the full check again**

Run: `python3 checks/check.py`
Expected: `check passed`.

- [ ] **Step 7: Commit**

```bash
git add checks/ tests/test_check.py README.md AGENTS.md CLAUDE.md
git commit -m "Add the check and the repository's documents"
```

---

### Task 6: Hand the register to pentaxis93

Unit 1 is done when pentaxis93 has pruned the register.

- [ ] **Step 1:** Render and serve the page. Send pentaxis93 the local URL and the path to `projects.toml`, and say which entries are left off the page and why.
- [ ] **Step 2:** Apply pentaxis93's edits, run `python3 checks/check.py`, and commit with the message `Prune the register`.

---

## Added 2026-10-29: descriptions from the repositories

pentaxis93 asked during Task 6 for each project's own description on the
page, sourced from the repository. The spec's section "Descriptions come from
the repositories" is the authority. Three tasks; Task 6's pruning continues
after them.

### Task 7: `description`, `rid` and the project heading

**Files:** Modify `bin/render`, `tests/test_register.py`, `tests/test_render.py`, `projects.toml`.

- `Project.line` becomes `Project.description`; the TOML field `line` becomes `description`, required, a non-empty string. `line` is then an unknown field.
- `rid` is an optional field: a string matching `^rad:z[1-9A-HJ-NP-Za-km-z]+$`; `Project.rid: str | None`. An entry with a `weforge` home may not also have `rid` (problem `rid repeats the RID of its weforge home`).
- The fragment's `li` becomes `<li class="{status}"><h3>{name}</h3><p><span class="description">{description}</span> <span class="homes">{links}</span>[ <span class="note">{note}</span>]</p></li>`.
- Tests first: rename everywhere; `test_rid_format`, `test_rid_with_weforge_home`, `test_rid_is_kept`; `test_shape` against the new `li`; escaping covers `description`.
- `projects.toml`: rename `line` to `description`; give each private WeForge entry its `rid`.

### Task 8: `bin/descriptions`

**Files:** Create `bin/descriptions` (executable), `tests/test_descriptions.py`; extend `tests/support.py` with `load_descriptions()`.

- Loads `bin/render` by path for `parse`. Pure functions, each tested with fakes before it is written: `toml_string(s)`; `source(project)` returning `("rad", rid)`, `("github", "owner/repo")` or `None`; `rewrite(text, {index: description})` replacing only the `description =` line of the given 0-based `[[project]]`, refusing an entry whose description is not one line, and checked by re-parsing; `report(...)` lines for changed, unreadable, by hand, name differs, not in the register.
- Fetchers, not unit-tested: `rad inspect <rid> --payload`; `rad ls` scanned for RIDs; `https://api.github.com/users/<owner>/repos` (falling back to `orgs/<owner>/repos`) once per owner.
- CLI: `bin/descriptions` writes `projects.toml` and prints the report; exit 0 unless the register is invalid.

### Task 9: documents

**Files:** Modify `README.md`, `AGENTS.md`.

- README: the `description` and `rid` fields, the voice, `bin/descriptions` and how a new project enters the register.
- AGENTS: descriptions are changed in the repository, never by hand in `projects.toml`, except for an entry with no repository to read.
