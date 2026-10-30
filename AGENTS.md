# Project instructions

pentaxis93.dev renders pentaxis93's calling card and project register from
`projects.toml`. What the register holds and how to render it are in
[README.md](README.md). Four things hold for every change:

- What the register says is decided in the register.
  `cargo run -- render` reports problems and never corrects the data.
- The tooling is Rust, following weforge-docket's conventions, with no
  network library. The page has no JavaScript and no build toolchain.
- An entry with no homes keeps its `note`, saying why it has none, such as
  "private on WeForge". That note is what keeps the file a complete answer
  while the page shows only what can be reached.
- `public/` is output. Never commit it.

Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and
`cargo test`.
