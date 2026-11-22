# pentaxis93.dev: the arc

Date: 2026-10-29. Status: approved by pentaxis93 as the arc. Each unit is
designed and planned in its turn, from its own spec. Revised 2026-10-30,
when unit 3 went live, with the terms it settled, again the same day,
when Pages moved to publishing what a repository declares, and once more
when units 2 and 4 were done. Revised 2026-10-31, when pentaxis93 chose
the label `pentaxis93`, served as pentaxis93.weforge.page, as unit 6.
Revised 2026-11-22, when unit 5 began, to declare the domain before its
records exist, and again when it was done, with what it taught: setting
the records first is faster.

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
- Live once its declaration and its `pages` branch are canonical, first at
  the derived `weforge.page` address, then at `pentaxis93.weforge.page` and
  pentaxis93.dev.

## Non-goals

- No writing, blog, feed, or second page.
- No generation from GitHub or Radicle APIs. The forges are not consulted at
  build time.
- No analytics, no JavaScript, no framework, no CSS toolchain.
- No third name of our own. The site's names are pentaxis93.dev and
  `pentaxis93.weforge.page`, the label it claims. Pages also serves the
  same tree at the derived address,
  `https://z4zdkdzcl752p8qzzrqxuuen1yc8k.weforge.page/`, which is where the
  site first goes live; the page does not link to it.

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
   metal-1. It publishes what a repository declares, from its canonical
   `pages` branch, at a derived address and at any declared domain whose DNS
   names the repository. It polls the seed rather than waiting to be told,
   so it works with Radicle, which has no webhooks. Radicle Garden runs its
   Pages service on git-pages serving a canonical `pages` branch, which is
   the reference this arc follows. Chosen because it
   builds the thing WeForge actually wants from the beginning and nothing is
   thrown away.

## Units

| Unit | Where | Depends on | Done when |
|---|---|---|---|
| 1. Register and page | this repository | nothing | `projects.toml` is seeded and pruned by pentaxis93; `register render` produces the page and the served register; the check passes locally |
| 2. Repository and publish | this repository | 1 | the repository is public on WeForge with the `pages` rule in its identity; `cargo run -- publish` commits, pushes and confirms the ref; the seed serves `pages` to an anonymous clone |
| 3. WeForge Pages | weforge-infra | nothing here | a git-pages tenant on metal-1 honours the contracts below |
| 4. Go-live at the derived address | this repository | 2 and 3 | the derived address serves the page and `/projects.toml` |
| 5. pentaxis93.dev | this repository, and DNS | 4 | the DNS records exist, `.weforge/pages.toml` declares the domain, and `https://pentaxis93.dev/` serves the page and `/projects.toml` |
| 6. pentaxis93.weforge.page | this repository | 4, and chosen labels in weforge-infra | `.weforge/pages.toml` declares the label, and `https://pentaxis93.weforge.page/` serves the page and `/projects.toml` |

Unit 1 stands alone: the register is the truth whether or not anything serves
it. Unit 3 was designed under WeForge Method in weforge-infra; the contracts
below were its brief from this side and now record what it settled.

- **1. Register and page:**
  [2026-10-29-register-and-page-design.md](2026-10-29-register-and-page-design.md).
- **2. Repository and publish:**
  [2026-10-29-repository-and-publish-design.md](2026-10-29-repository-and-publish-design.md),
  carried forward from the arc's first draft and designed in its turn.
  Done on 2026-10-30.
- **3. WeForge Pages:** designed and planned in weforge-infra. It covers the
  git-pages tenant on metal-1, edge routing, the VM test and backup, and
  follows Garden's model.
- **4. Go-live at the derived address:** below. It is short, but it is the
  first time the two repositories meet, so it is a unit of its own. Done on
  2026-10-30.
- **5. pentaxis93.dev:** below. It adds the domain, where this repository
  and DNS meet.
- **6. pentaxis93.weforge.page:** below. It claims a label under
  `weforge.page`, which needs no DNS of ours and does not wait for unit 5.

## Contracts between units

These bind units 2 to 6. A change to one changes this document first.

- **Source.** Pages serves the tree of `refs/heads/pages`, shallow cloned
  from `https://seed.weforge.build/<rid>.git` with no credential. The seed
  exposes a branch there, at the top level, only when it is canonical; by
  default only the default branch is. A canonical reference rule for
  `refs/heads/pages` in the repository's identity makes the seed compute and
  expose it from the delegates' pushes. WeForge's own repository already
  carries such a rule for `refs/tags/*`, and the seed serves those tags at
  the top level. Verified 2026-10-29. This is the model Radicle Garden's
  Pages service documents and runs on.
- **Authorization.** The repository's declaration, under weforge-commons
  ADR 0009 and ADR 0010: at the canonical head of `main`,
  `.weforge/config.toml` names the seed (`[forge]`,
  `seed = "seed.weforge.build"`) and `.weforge/pages.toml` holds
  `enabled = true`. With those two files Pages serves the derived address.
  A domain is served as well when `pages.toml` lists it in `domains` and its
  TXT record `_git-pages-repository.<domain>` is the clone URL above, with
  the RID's case kept. No request and no secret is involved: only delegates
  can move the canonical `main` and `pages`, and the domain owner names the
  repository. A label under `weforge.page` is served as well when
  `pages.toml` declares it in `label` and no other repository holds it;
  unit 6 has the terms. `enabled = false`, a missing `enabled` key or
  removing `pages.toml` turns the site off, and releases the label with it.
- **Redeploy.** Pages' poll alone. It runs five minutes after its previous
  run ends, reads the two files at the canonical default head, and
  redeploys a site whose canonical `pages` tip moved. A push to the seed is
  all a publish does.
- **Address.** The domain points at WeForge's public addresses, which edge
  answers: for the apex pentaxis93.dev, `A 65.109.66.251` and
  `AAAA 2a01:4f9:5a:434a::10`; a subdomain would instead carry a `CNAME` to
  `pages.weforge.build`. Edge sends every name outside `weforge.build` that
  no WeForge tenant declares to Pages, on ports 80 and 443, so the domain
  needs no change in WeForge's configuration.
- **First deploy.** The poll creates the site once the declaration and a
  canonical `pages` exist. A first fetch that outlasts git-pages'
  three-second reply is recorded by the next run. A domain's certificate
  is issued as soon as its site exists, since Caddy's on-demand TLS asks
  git-pages whether it serves the domain.

Unit 3 settled the address terms in weforge-infra's WeForge Pages design,
and its operator gate on 2026-10-30 proved the live routing. Pages has
since moved to publishing by declaration, which replaced the publish
request the first contracts relied on. Units 4 to 6 are this
repository's uses of it.

## Unit 4: go-live at the derived address

When unit 3 is running and unit 2 has published:

1. Confirm that `main`, carrying the two `.weforge` files, and `pages` are
   canonical:
   `git ls-remote https://seed.weforge.build/<rid>.git refs/heads/main refs/heads/pages`
   lists both at the commits last pushed, `pages` at the one
   `cargo run -- publish` last confirmed.
2. Wait for one poll, or ask WeForge's operator to start it. A first fetch
   that outlasts git-pages' three-second reply is recorded only by the
   second poll, so allow two before concluding the deploy failed.
3. Confirm that `https://z4zdkdzcl752p8qzzrqxuuen1yc8k.weforge.page/` serves
   the page and `https://z4zdkdzcl752p8qzzrqxuuen1yc8k.weforge.page/projects.toml`
   serves the register.

Done on 2026-10-30. The seed listed `main` at 9b7787b and `pages` at
50af39b, the first publish. Pages deployed it on its next poll, and the
derived address serves the page, the avatar and `/projects.toml`, the last
byte for byte the register on `main` at 9b7787b.

## Unit 5: pentaxis93.dev

pentaxis93 owns the records. When unit 4 is done:

1. Add `domains = ["pentaxis93.dev"]` to `.weforge/pages.toml`, merge it
   to `main` and confirm with `git ls-remote` as in unit 4 that the seed
   serves the merge as `main`'s canonical head. The declaration goes first
   because it is safe alone: until the TXT record exists, Pages skips the
   domain with `no _git-pages-repository record` and serves the derived
   address and the label as before. The status document shows the domain
   as `skipped` with that reason, which confirms the declaration was read.
   This is the order unit 5 took; the lessons below explain why the
   records first is faster for the next domain.
2. Add the TXT record `_git-pages-repository.pentaxis93.dev` with the value
   `https://seed.weforge.build/z4ZDkDzcL752P8qzZrQXuUen1Yc8K.git`, keeping
   the RID's case: a lowercased value can name a different repository.
3. Set pentaxis93.dev's address records to `A 65.109.66.251` and
   `AAAA 2a01:4f9:5a:434a::10`, replacing any it has.
4. Once the records resolve publicly (for example with `dig @1.1.1.1`), wait
   for one poll, or ask WeForge's operator to start it. The status document
   then lists `pentaxis93.dev` as `serving`.
5. Confirm that `https://pentaxis93.dev/` serves the page with a valid
   certificate and `https://pentaxis93.dev/projects.toml` serves the
   register.

Done on 2026-11-22: pentaxis93.dev was the first custom domain WeForge
Pages served. The declaration merged as c66f7ff, and Pages' next run
skipped the domain for want of its record while the derived address and
the label went on serving. pentaxis93 set the three records by 06:35Z. Pages
deployed the domain in its run of 07:19:48Z, at `pages` 3cfc3b5.
`https://pentaxis93.dev/` and `/projects.toml` answered 200 over IPv4 and
IPv6, with the register byte for byte the one on `main` at 82a82cd. The
certificate is Let's Encrypt's for pentaxis93.dev, valid until 2027-02-20,
and plain HTTP redirects to HTTPS with 308.

What the step taught, for the next domain:

- **Records first, if speed matters.** Either order is safe. A declared
  domain with no record is only skipped, and Pages looks up only declared
  domains, so a record set before the declaration waits unread. The order
  matters for speed: every poll between 06:39Z and 07:14Z skipped the
  domain with `no _git-pages-repository record` although the record was
  public at 06:35Z, and the 07:19:48Z run deployed it. That fits resolvers
  holding the record's absence, which Pages had asked about on every poll
  since the declaration, for the zone's negative-caching time, the last
  field of its SOA record: 3601 seconds at this registrar. The poller's
  resolver was not inspected, so the cause is probable, not proven. Set
  the records before the declaration, and query the TXT name from your own
  resolver only once it should exist; the next poll then deploys the
  domain.
- **The certificate is no extra step.** Caddy obtained it on demand at
  the first HTTPS request after the deploy, at about 07:21:48Z: Let's
  Encrypt dates a certificate an hour early, so its `notBefore` reads
  06:21:48Z. The `.dev` zone is HSTS-preloaded, so browsers always ask
  for HTTPS and the site shows nothing until the certificate exists.
- **The registrar's host field is relative.** It takes `@` for the apex
  and `_git-pages-repository` for the TXT name, and appends the domain.
  The apex's existing TXT records, for mail and site verification, stay
  beside the new one.
- **Check through DNS over HTTPS when `dig` is missing.**
  `curl -H 'accept: application/dns-json'
  'https://dns.google/resolve?name=<name>&type=TXT'` answers like
  `dig @8.8.8.8`; `type=SOA` on the domain gives its negative-caching
  time. Two resolvers can disagree for up to that time.

## Unit 6: pentaxis93.weforge.page

Chosen labels are weforge-infra issue 221a219, designed in
`docs/superpowers/specs/2026-10-30-chosen-labels-design.md` there and live
on metal-1 since 2026-10-31: a repository that declares `label = "<label>"`
beside `enabled = true` in `.weforge/pages.toml` is also served at
`https://<label>.weforge.page/`, another name for the same site. Labels
are first come, first served, and released at once when the holder stops
declaring them. `pentaxis93` is valid, not reserved and, on 2026-10-31,
unclaimed. The claim is the commit: Pages grants the label on its first
poll after the declaration is canonical, and its status document for the
repository says whether it did.

1. Add `label = "pentaxis93"` to `.weforge/pages.toml` and merge it to
   `main`.
2. Wait for one poll, or ask WeForge's operator to start it.
   `https://pages.weforge.build/status/rad:z4ZDkDzcL752P8qzZrQXuUen1Yc8K.json`
   lists every name the repository asks for, with whether it serves and,
   if not, why; `weforge status`, from a weforge release that carries it,
   reads the same document.
3. Confirm that `https://pentaxis93.weforge.page/` serves the page and
   `https://pentaxis93.weforge.page/projects.toml` serves the register.

## Not this arc

- Anything the domain becomes after this page.

The derived `weforge.page` address exists and serves the same tree; it is
not a name the site promotes.
