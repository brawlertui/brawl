# Roadmap

> **Active roadmap moved:** Brawl development and planning now live in the [BrawlerTUI workspace roadmap](https://github.com/brawlertui/brawlertui/blob/main/ROADMAP.md). This file is kept as the pre-switch record through release 0.1.1.

The one plan for Brawl. A box is ticked when the thing works, or the decision is made.

## Decided

- [x] Written in Rust, on Bruiser, with its own implementation and API
- [x] Widgets are drawn afresh each frame. The application owns the state and the input
- [x] Foundations belong in Bruiser and are not copied here
- [x] Themes are optional
- [x] Useful without any other BrawlerTUI project except Bruiser
- [x] The crates.io package is `brawlertui-brawl`. The repository, the library name and `use brawl::...` stay as they are

## Phase 1: First widgets

- [x] Borders and panels
- [x] Paragraphs and styled text
- [x] Lists and selection
- [x] Gauges and progress bars
- [x] Basic themes
- [x] Interactive showcase
- [x] Bruiser pinned to a commit on its `main` branch

## Verified behaviour

Checked on 31 December 2026 with `rustc 1.100.1`, offline:

- [x] `cargo fmt --check`
- [x] `cargo clippy --locked --all-targets -- -D warnings`
- [x] `cargo test --locked`: 34 tests passed, in debug and release builds
- [x] Each widget with awkward text in 720 areas: empty, tiny, huge, and partly or wholly off the screen
- [x] The showcase in foot 1.29.0 and in a release build of Ruckus `14d5074`, on Hyprland, with scripted keys: selection, progress, all three themes, a border change, resizing, the small-window message and quitting
- [x] No other terminal UI library in `cargo tree`

Not verified yet: any other terminal, and how Japanese text looks, because the test laptop has no Japanese font. Its width and wrapping were checked.

## Dependency updates

- [x] Bruiser `bfa91bc` to `6c81fdb`, on 31 December 2026. Bruiser now leaves out the 12 invisible characters that change text direction, so every widget does too. Its only other changes are to its tests and documentation. Brawl's own code is unchanged

Checked with `rustc 1.100.1`: formatting, Clippy, 34 tests in debug and release builds, and the example build. In a pseudo-terminal with scripted keys, the showcase sent exactly the same output before and after: all three themes, every topic and border, progress, resizing, the small-window message and quitting. It was not looked at again in foot or Ruckus.

- [x] Bruiser's address, from the `jupitermission` organisation to `brawlertui`, on 31 December 2026. The commit is the same, `6c81fdb`. An application that also names Bruiser must use the same address as Brawl, or Cargo treats them as two different libraries

## Release 0.1.0

The first release, [published on crates.io](https://crates.io/crates/brawlertui-brawl/0.1.0) as `brawlertui-brawl` on 1 January 2027, after `brawlertui-bruiser` 0.1.0. No widget code changed for it.

- [x] Package name, metadata and a short list of packaged files: source, the showcase, README, licence and `THEMES.md`
- [x] Rust 1.85.0 and 1.100.1: Clippy, 34 tests in debug and release builds, and the example build. Formatting, and documentation with no warnings, on 1.100.1
- [x] The package builds and its tests pass against Bruiser's package files, standing in for crates.io
- [x] `brawlertui-bruiser` 0.1.0 is on crates.io, since 1 January 2027
- [x] The Bruiser dependency comes from crates.io, and `cargo tree` shows one Bruiser
- [x] Checked again with the published Bruiser on Rust 1.85.0 and 1.101.0: Clippy, 34 tests in debug and release builds, and the example build. Formatting and documentation on 1.101.0
- [x] `cargo publish --dry-run`
- [x] Finn's approval, every check repeated on merged `main`, then `cargo publish` from commit `d2115b52a4d7c72b18a1bc8f0ac18f625bc132f3`
- [x] The published package matches the commit. Its SHA-256 checksum is `3637f83aaf76addfe60ad20347aca87746f16d7faf2a4e21444897149fd73846`
- [x] A new project using both published packages builds, and passes the showcase's 3 tests, on Rust 1.85.0 and 1.101.0
- [x] The [API documentation](https://docs.rs/brawlertui-brawl/0.1.0/brawl/) is on docs.rs
- [x] Annotated tag `v0.1.0` on that commit

## Release 0.1.1

[Published on crates.io](https://crates.io/crates/brawlertui-brawl/0.1.1) as `brawlertui-brawl` on 1 January 2027. Additive data-visualisation widgets built on Brawl 0.1.x with zero breaking changes to `Theme` or existing widgets, zero new dependencies, and preserved Rust 1.85.0 compatibility:

- [x] Standalone `DataPalette` (`TERMINAL`, `WORKSTATION`, `TOKYO_NIGHT`, `CATPPUCCIN_LATTE`, plus arbitrary application-defined colours, consistent background overrides, and `.with_theme(&theme)` integration; `THEMES.md` updated to attribute the data palettes)
- [x] General-purpose `TimeSeriesChart` (`ChartMode::Line`, `ChartMode::Area`, `ChartMode::Mirrored`) and `Series`, decoupled from metric collection and history storage
- [x] Multicolour Braille single-foreground-per-cell limitation, deterministic painter's-order overlap (`last-series-wins`, bitwise-ORed dots, overlapping `Area` guidance, disjoint cell rows for even-height mirrored plots), unequal series-length semantics (with leading `None` time alignment), downsampled gap resolution, and out-of-range clipping documented and tested
- [x] Edge-case handling: adaptive range/tick-spacing axis label precision with scientific notation, overflow-safe extreme finite normalisation without collapsing tiny non-zero ranges, long unit-label overflow guard, empty/constant/negative/missing (`None`)/non-finite (`NaN`, `±inf`) datasets, narrow/tiny areas, clipping, resizing, and `u16::MAX` off-screen areas clamped to `O(visible)`
- [x] Colourful showcase example (`examples/charts.rs`) with improved preset contrast, headless SVG snapshot mode, and multi-run median release benchmark mode
- [x] Headless visual references generated without opening windows (`docs/screenshots/charts-workstation.png`, `charts-tokyo-night.png`, `charts-catppuccin-latte.png`); Finn visually approved the original chart showcase on 1 January 2027, and all three references were regenerated after the review contrast and readability refinements

Checked on 1 January 2027, on Arch Linux, against both `brawlertui-bruiser` 0.1.0 (minimum compatible dependency in `Cargo.toml`) and `brawlertui-bruiser` 0.1.1 (`Cargo.lock`):

- `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps`
- `cargo test --locked` (debug and release) on `rustc 1.100.1` and Rust `1.85.0`: **50 tests passed** (43 library tests including 720+ area-clipping fuzz cases and M1–M4/overflow regression tests, 2 `charts` example tests, 3 `showcase` example tests, 2 doc-tests)
- `cargo tree --locked --depth 1`: single dependency (`brawlertui-bruiser v0.1.1`), zero new crates
- Release rendering performance (`cargo run --locked --release --example charts -- --bench`, median of 5 runs × 200 iterations per case on ThinkPad T490s):
  - Realistic 60 pts, 1 series, Line (80×12): **55.0 µs/frame** (min 53.4, max 62.3)
  - Realistic 120 pts, 2 series, Area (80×12): **133.5 µs/frame** (min 132.7, max 138.2)
  - Realistic 120 pts, 2 series, Mirrored (80×12): **117.3 µs/frame** (min 114.5, max 139.9)
  - Dense 10,000 pts × 3 series, Line (120×30): **415.5 µs/frame** (min 410.0, max 444.8)
  - Large 100,000 pts × 2 series, Area (200×50): **2.02 ms/frame** (min 2.01, max 2.10)
  - Large 100,000 pts × 2 series, Mirrored (200×50): **1.87 ms/frame** (min 1.86, max 2.11)

Publication and verification:

- [x] Finn's approval, every check repeated on merged `main`, then `cargo publish --locked` from commit `eed0cfa6da695c481be93673be524180b6b8bf6d` ([PR #6](https://github.com/brawlertui/brawl/pull/6))
- [x] Annotated tag `v0.1.1` on that commit
- [x] The published package matches the commit. Its SHA-256 checksum is `e61771efa5ebd6e0b1faa46ce3b6b732f02a8611891b5b4e7051936c529c81b9` (owner: `sfinneganx`)
- [x] A fresh consumer project using `brawlertui-brawl = "=0.1.1"` and `brawlertui-bruiser = "0.1"` builds and passes its test on Rust 1.85.0 and 1.100.1, with a single `brawlertui-bruiser` in `cargo tree`
- [x] The [API documentation](https://docs.rs/brawlertui-brawl/0.1.1/brawl/) is live on docs.rs

## Later

Added when a real application needs them, not before.

- [ ] Tables, tabs and text input
- [ ] Mouse support, such as finding the item under the pointer
- [ ] More themes, each with its source and licence checked

## Not planned

- Depending on another terminal UI framework, or matching its API
- Reading input or running the application's main loop
- Requiring MoonPie, Ruckus, Rumble or Blutto
