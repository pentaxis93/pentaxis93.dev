# Publish by declaration

Date: 2026-10-30. Status: short design, approved by pentaxis93.

Answers this repository's issues 8ca982d (publish pentaxis93.dev by
declaration instead of a `PUT`) and acca6a7 (enable the declared Pages site
explicitly), both sub-issues of weforge-infra issues.

## Intent

WeForge Pages no longer takes a publish request: the `PUT` the arc and unit 2
rely on now answers 405. Under weforge-commons ADR 0009 and ADR 0010 a
repository turns its site on by committing `.weforge/config.toml` and
`.weforge/pages.toml` to its canonical default branch, and Pages' poll does
the rest. This change brings the designs in line with that and commits the
two files.

pentaxis93 wants the site live first at its derived address,
`https://z4zdkdzcl752p8qzzrqxuuen1yc8k.weforge.page/`, and pentaxis93.dev
added soon after. The first publish is done by `bin/publish`, built properly
in unit 2, not by hand.

## Goals

- `.weforge/config.toml` and `.weforge/pages.toml` on `main`.
- The arc, unit 2 and unit 4 describe the declarative contract, with no
  `PUT`, no plain-HTTP first deploy and no site-root override left in them.
- Going live is split: unit 4 serves the derived address, a new unit 5 adds
  pentaxis93.dev.

## Non-goals

- Building `bin/publish` or adding the `pages` canonical reference rule.
  Both stay unit 2's, planned and built after this change.
- DNS. That is unit 5.
- The register entry's `site` home stays `https://pentaxis93.dev`, though
  it leads nowhere until unit 5 (pentaxis93's decision: the domain follows
  soon).

## Approaches

1. **One change (chosen by pentaxis93).** The design revisions and both
   files land together, closing both issues, as 8ca982d suggests. The files
   do nothing until a canonical `pages` branch exists, so landing them early
   carries no risk, and the history shows why they appeared.
2. **Two changes, files first.** Closes acca6a7 a little sooner, for no
   practical gain, since the files are inert until unit 2 publishes, and
   splits one reason across two reviews.

## The files

```toml
# .weforge/config.toml
[forge]
seed = "seed.weforge.build"
```

```toml
# .weforge/pages.toml
enabled = true
```

`pages.toml` declares no domain, so Pages serves only the derived address
(weforge-infra's `docs/operations.md`, "Publish a site"). Unit 5 adds
`domains = ["pentaxis93.dev"]`. This departs from the `pages.toml` 8ca982d
shows, by pentaxis93's decision, and the report to its home says so.
`config.toml` is written by hand until weforge issue 1a00a38 makes
`weforge init` write it.

## The arc

- **Non-goals.** "No forge-provided subdomains; the site has one name,
  pentaxis93.dev" becomes: the site's name is pentaxis93.dev; Pages also
  serves the same tree at the derived `weforge.page` address, which is where
  the site first goes live.
- **Serving.** Option 3's "publishes from a clone URL with one HTTP request
  and authorizes custom domains by DNS" becomes: publishes what a repository
  declares, from its canonical `pages` branch, at a derived address and at
  any declared domain whose DNS names the repository.
- **Units.** Unit 4 becomes "Go-live at the derived address", depending on 2
  and 3, done when the derived address serves the page and `/projects.toml`.
  A new unit 5, "pentaxis93.dev", depends on 4, done when the DNS records
  exist, `pages.toml` declares the domain and `https://pentaxis93.dev/`
  serves the page and the register.
- **Contracts.** Source and Address stand. Authorization becomes the two
  files at the canonical default head, plus, for a domain, its entry in
  `domains` and the TXT record `_git-pages-repository.<domain>` naming the
  clone URL, case kept. Redeploy becomes the poll alone: five minutes after
  its previous run ends, it redeploys a site whose canonical `pages` tip
  moved. First deploy becomes the poll creating the site once the
  declaration and a canonical `pages` exist; a domain's certificate follows
  the site, so no plain-HTTP request is needed. The paragraph on what unit 3
  settled is revised to say Pages now publishes by declaration, and that
  units 4 and 5 are this repository's first use of it.
- **Unit 4 steps.** Once `bin/publish` has pushed and `pages` and the two
  files are canonical, wait for one poll, or ask WeForge's operator to start
  it; then confirm the derived address serves the page and `/projects.toml`.
- **Unit 5 steps.** Add the TXT record and `A 65.109.66.251`,
  `AAAA 2a01:4f9:5a:434a::10`; add the domain to `pages.toml` on `main`;
  once the records resolve publicly, wait for one poll and confirm
  `https://pentaxis93.dev/` and `https://pentaxis93.dev/projects.toml`.
- **Not this arc.** The bullet "Forge-provided subdomains on Pages" goes; a
  note says the derived address exists and serves the same tree.

## Unit 2

- `bin/publish` builds, commits to `pages`, pushes and confirms the ref. It
  sends no request to Pages; the site-root override and the `PUT`'s outcomes
  go.
- The repository carries the two files on `main` (landed by this change)
  and the canonical reference rule for `refs/heads/pages`.
- "With one delegate" becomes the repository's actual state: three
  delegates, threshold 1, so the rule still takes effect at once.

## README and AGENTS.md

The README's "Publishing" section says the site is declared in `.weforge/`,
that `bin/publish` (unit 2, not built yet) puts the page on `pages`, and that
it goes live at the derived address first and at pentaxis93.dev after.
AGENTS.md and the plans never describe the `PUT`, so they do not change.

## Closing the issues

After the merge: report the merge commit to each issue's home (weforge-infra
issues bc8a7a1 and aa29d7b), including that `pages.toml` declares no domain
until unit 5, then close 8ca982d and acca6a7. The live result of units 4 and
5 is reported to bc8a7a1 when they run.

## Left to the builder (my calls, open to change)

- `bin/publish` confirms the ref against the seed's clone URL,
  `git ls-remote https://seed.weforge.build/<rid>.git refs/heads/pages`,
  since that is the top-level branch Pages reads, rather than through the
  `rad` remote. Unit 2's spec says this.
- Exact wording of every revised section.
