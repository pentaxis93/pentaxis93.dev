# pentaxis93.dev unit 2: repository and publish

Date: 2026-10-29. Status: carried forward from the arc's first draft, where
it was reviewed. Designed in its turn, after unit 1; not yet approved for
planning.

Unit 2 of the [arc](2026-10-29-pentaxis93-dev-design.md). It puts the
repository on WeForge and publishes what unit 1 renders to a canonical
`pages` branch, then asks Pages to redeploy. It honours the arc's contracts
between units.

## Constraints

- The repository lives on WeForge, added with `weforge init`, as the
  pentaxis93 repositories do, and is named `pentaxis93-pentaxis93.dev`
  (pentaxis93's decision, 2026-10-29), following the owner prefix of the
  other pentaxis93 repositories. Its canonical branch is `main`. It must be
  public: Pages clones it from the seed with no credential.
- The `pages` rule is added once, by a delegate, and takes effect when the
  proposal reaches quorum, which with one delegate is immediately:

  ```sh
  rad id update --title "Configure pages canonical branch" \
    --payload xyz.radicle.crefs rules '{ "refs/heads/pages": { "allow": "delegates", "threshold": 1 } }'
  rad sync
  ```

- Once the repository has a RID, the `pentaxis93-pentaxis93.dev` entry in
  `projects.toml` gains its `weforge` home, and `register descriptions` reads its
  description from the repository from then on.

## Build and publish

- `bin/publish` builds with unit 1's `register render`, then commits the output
  tree as the next commit on `refs/heads/pages`, a history that continues
  from the previous `pages` commit (an orphan root the first time), using
  plumbing or a temporary worktree rather than checking `pages` out in the
  working tree, so an interrupted publish never strands the checkout or
  touches uncommitted work on `main`. A failed render leaves `pages`
  untouched. When the rendered tree equals the current `pages` tree it
  commits nothing and says so. Then it pushes `pages` to WeForge. The
  `pages` branch holds only the served files. It is never merged into
  `main`. It is what Pages serves, and the signed record of what was
  published, as Gazette's `pages` branch is for its site.
- The builder adds the `pages` rule as the first step of setting the
  repository up on WeForge, after `weforge init`. The seed exposes
  `refs/heads/pages` only after the first push to it, so `bin/publish`
  checks the rule, not the ref, before pushing: it reads
  `rad inspect --identity` and refuses with a message that names the rule
  when `xyz.radicle.crefs` has no entry for `refs/heads/pages`. After pushing
  it confirms with `git ls-remote rad refs/heads/pages` that the seed
  materialised the ref, and fails if it did not.
- After pushing, `bin/publish` sends the arc's redeploy `PUT`, body
  `https://seed.weforge.build/<rid>.git`. The site root is
  `https://pentaxis93.dev/` by default and overridable, scheme included, for
  the first deploy over plain HTTP. No credential is involved. The script
  distinguishes nothing answering from a refusal: on a DNS failure,
  connection refused or timeout it says the branch is published and that
  Pages' poll will deploy it if the site already exists, and exits zero;
  on any HTTP response other than success it prints the status and body
  and exits non-zero. A first deploy needs the `PUT` to answer: the poll
  visits only sites that exist.

## Left to the builder

- How `bin/publish` builds the commit: plumbing or a temporary worktree.
- How the publish path is tested without a live seed or Pages.
