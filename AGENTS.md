# AGENTS.md

GitHub is the engineering source of truth for this repository.
[`ROADMAP.md`](ROADMAP.md) is the authoritative development plan. [`ARCHITECTURE.md`](ARCHITECTURE.md) explains the design.

## This product

Brawl is the independent widget, component and theme library for BrawlerTUI, written in Rust and built on Bruiser. BrawlerTUI is a terminal-focused ecosystem, and Bruiser, Brawl, Rumble and Blutto are the toolkit at its core.

- Brawl has its own implementation and API. Do not depend on, wrap, extend or fork another terminal UI framework, directly or through another crate.
- Bruiser owns the foundations: buffer, text width, geometry, style, input. If one is missing, propose it to Bruiser. Do not copy it here.
- The application owns state and input. Widgets do not read keys.
- Brawl must not require MoonPie, Rumble, Ruckus or Blutto.
- The crates.io package is `brawlertui-brawl`. Keep the library name `brawl`, so code says `use brawl::...`.
- Depend on the published `brawlertui-bruiser`. For unreleased Bruiser work, pin a full commit, which must be on Bruiser's `main` before merging. A Git dependency must be gone before a release.
- `THEMES.md` holds the licence notices for the themes. It must stay in the package.
- 0.1.0 is published on crates.io. Do not describe Brawl as finished.

## Rules

- Prefer simple, idiomatic, maintainable Rust. Keep dependencies few and justified.
- Add a widget when a real application needs it. Avoid speculative abstractions.
- Test each widget against a Bruiser buffer, including tiny, empty and off-screen areas and wide characters.
- A theme with colours from another project needs its source and licence checked, and its notice in [`THEMES.md`](THEMES.md).
- Run engineering checks locally. Do not add or trigger GitHub Actions unless Finn asks.
- Distinguish implemented, verified, unverified and planned functionality.
- Do not publish private handovers or retired strategic ideas as current direction.
- Obtain Finn's explicit approval before merging, publishing crates, changing visibility, or expanding scope.

## Local checks

```
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --examples
```
