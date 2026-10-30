# Project instructions

pentaxis93.dev renders pentaxis93's calling card and project register from
`projects.toml`. What the register holds and how to render it are in
[README.md](README.md). Five things hold for every change:

- A project's description belongs to its repository. Change it there and run
  `cargo run -- descriptions`; never edit a `description` in `projects.toml`
  by hand, except for an entry `cargo run -- descriptions` reports as kept by
  hand. An entry it reports as having no description is fixed in its
  repository, not here.
- Everything else in the register is decided in the register.
  `cargo run -- render` reports problems and never corrects the data.
- The tooling is Rust, following weforge-docket's conventions, with no
  network library: it reads Radicle by running `rad` and `git`, and GitHub
  by running `curl`. The page has no JavaScript and no build toolchain.
- An entry with no homes keeps its `note`, saying why it has none, such as
  "private on WeForge". That note is what keeps the file a complete answer
  while the page shows only what can be reached.
- `public/` is output. Never commit it.

Checks: `bin/check`. They read no forge: `cargo run -- descriptions` reads
Radicle and GitHub, and `cargo run -- publish` reads and pushes to the seed.
