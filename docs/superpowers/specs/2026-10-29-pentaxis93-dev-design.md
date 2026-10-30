# pentaxis93.dev: the arc

Date: 2026-10-29. Status: approved by pentaxis93 as the arc. Each unit is
designed and planned in its turn, from its own spec. Revised 2026-10-30,
when unit 3 went live, with the terms it settled.

## Intent

pentaxis93.dev is a one-screen calling card for pentaxis93's public hacker
identity, and the canonical register of every project and code repository
pentaxis93 has, wherever it lives. The register is hand-maintained because the
forges drift: GitHub still shows a README that points at projects that have
moved and been archived, and the Radicle repositories have attics and retired
members of their own. When the forges disagree, this file is the truth.

This is the MVP. The domain is expected to grow, probably toward a lab
notebook, over months and years. Nothing in this arc prepares for that beyond
not getting in its way.

It is also the first tenant of WeForge Pages, the git-pages service that a
separate unit stood up in weforge-infra. The site does not depend on
that unit to be built, only to be served.

## Goals

- One page that says who pentaxis93 is, as a hacker, and lists every project.
- A register a person or an agent can edit by hand in one file, and that an
  agent can read to answer "what projects exist and where are they".
- Retired and archived projects stay in the register, visibly set back, because
  they are part of the body of work.
- Publishable to a `pages` branch before Pages exists; live the moment it does.

## Non-goals

- No writing, blog, feed, or second page.
- No generation from GitHub or Radicle APIs. The forges are not consulted at
  build time.
- No analytics, no JavaScript, no framework, no CSS toolchain.
- No forge-provided subdomains; the site has one name, pentaxis93.dev.

## Anti-goals

- A page that lies about what pentaxis93 considers a project. If the register
  and a forge disagree, the register wins; the build never "corrects" it.
- A build that needs anything installed beyond the Rust toolchain pinned in
  `rust-toolchain.toml` and git.
- Scaffolding for the future lab notebook. Nothing speculative lands.

## Serving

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
   combination, which is the reference this arc follows. Chosen because it
   builds the thing WeForge actually wants from the beginning and nothing is
   thrown away.

## Units

| Unit | Where | Depends on | Done when |
|---|---|---|---|
| 1. Register and page | this repository | nothing | `projects.toml` is seeded and pruned by pentaxis93; `register render` produces the page and the served register; the check passes locally |
| 2. Repository and publish | this repository | 1 | the repository is public on WeForge with the `pages` rule in its identity; `bin/publish` commits, pushes and confirms the ref; the seed serves `pages` to an anonymous clone |
| 3. WeForge Pages | weforge-infra | nothing here | a git-pages tenant on metal-1 honours the contracts below |
| 4. Go-live | both, and DNS | 2 and 3 | the DNS records exist, the first deploy has landed over plain HTTP, a certificate is issued, and `https://pentaxis93.dev/` serves the page |

Unit 1 stands alone: the register is the truth whether or not anything serves
it. Unit 3 was designed under WeForge Method in weforge-infra; the contracts
below were its brief from this side and now record what it settled.

- **1. Register and page:**
  [2026-10-29-register-and-page-design.md](2026-10-29-register-and-page-design.md).
- **2. Repository and publish:**
  [2026-10-29-repository-and-publish-design.md](2026-10-29-repository-and-publish-design.md),
  carried forward from the arc's first draft and designed in its turn.
- **3. WeForge Pages:** designed and planned in weforge-infra. It covers the
  git-pages tenant on metal-1, edge routing, the VM test and backup, and
  follows Garden's model.
- **4. Go-live:** below. It is short, but it is where the two repositories
  and DNS meet, so it is a unit of its own.

## Contracts between units

These bind units 2, 3 and 4. A change to one changes this document first.

- **Source.** Pages serves the tree of `refs/heads/pages`, shallow cloned
  from `https://seed.weforge.build/<rid>.git` with no credential. The seed
  exposes a branch there, at the top level, only when it is canonical; by
  default only the default branch is. A canonical reference rule for
  `refs/heads/pages` in the repository's identity makes the seed compute and
  expose it from the delegates' pushes. WeForge's own repository already
  carries such a rule for `refs/tags/*`, and the seed serves those tags at
  the top level. Verified 2026-10-29. This is the model Radicle Garden's
  Pages service documents and runs on.
- **Authorization.** git-pages' DNS allowlist, as Garden uses it: a TXT
  record at `_git-pages-repository.pentaxis93.dev` whose value is the clone
  URL above. A `PUT` to the site's root whose body is that clone URL is then
  authorized, for the `pages` branch only, with no secret: the content can
  only come from the repository the domain owner named, and only delegates
  can move its canonical `pages`. Verified in git-pages `src/auth.go`, which
  applies the allowlist to any domain's index site. (The alternative, a
  `_git-pages-challenge` record plus a token, exists for publishers that
  upload archives, and is not needed here.)
- **Redeploy.** Pages polls the seed every five minutes after its previous
  run ends and redeploys a site whose canonical `pages` tip moved, so for a
  site that already exists a push to the seed is enough; the first deploy
  needs the `PUT` (below). A `PUT` to the site's root with
  `Content-Type: application/x-www-form-urlencoded` and the clone URL as the
  body redeploys at once; git-pages reads the body as a clone URL only
  under that type. Unit 2's `PUT` is therefore the immediate path, not the
  only one.
- **Address.** The domain points at WeForge's public addresses, which edge
  answers: for the apex pentaxis93.dev, `A 65.109.66.251` and
  `AAAA 2a01:4f9:5a:434a::10`; a subdomain would instead carry a `CNAME` to
  `pages.weforge.build`. Edge sends every name outside `weforge.build` that
  no WeForge tenant declares to Pages, on ports 80 and 443, so the domain
  needs no change in WeForge's configuration.
- **First deploy.** Before the first deploy there is no certificate for
  pentaxis93.dev: Caddy's on-demand TLS asks git-pages whether it serves the
  domain, and git-pages (`src/proxy.go`) answers yes only once a site exists
  for it. So the first `PUT` goes to `http://pentaxis93.dev/`, over plain
  HTTP through edge, which Pages accepts; `.dev` being HSTS-preloaded binds
  browsers, not curl. Unit 2's publish script makes the site root
  overridable, scheme included.

Unit 3 settled the redeploy, address and first-deploy terms in
weforge-infra's WeForge Pages design, and its VM test proves them. Its
operator gate on 2026-10-30 proved the live routing: a plain-HTTP `PUT` for
an undeclared name reaches git-pages through edge. Unit 4 is their first
live use.

## Unit 4: go-live

pentaxis93 owns the records. When unit 3 is running and unit 2 has published:

1. Add the TXT record `_git-pages-repository.pentaxis93.dev` with the value
   `https://seed.weforge.build/<rid>.git`, keeping the RID's case: a
   lowercased value can name a different repository.
2. Set pentaxis93.dev's address records to `A 65.109.66.251` and
   `AAAA 2a01:4f9:5a:434a::10`, replacing any it has.
3. Once both resolve publicly (for example with `dig @1.1.1.1`), run
   `bin/publish` with the site root overridden to `http://pentaxis93.dev/`,
   and confirm its `PUT` answers 200. A `PUT` sent before the TXT record
   resolves is refused with 401.
4. Confirm a certificate is issued: `https://pentaxis93.dev/` serves the page
   and `https://pentaxis93.dev/projects.toml` serves the register.
5. Send the same `PUT` to `https://pentaxis93.dev/`, with `bin/publish` and
   the default site root, and confirm it answers 200, to prove the HTTPS
   path. Later redeploys need only the push: Pages' poll picks them up
   within one five-minute interval and the update's runtime.

## Not this arc

- Forge-provided subdomains on Pages.
- Anything the domain becomes after this page.
