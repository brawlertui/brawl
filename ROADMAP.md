# Roadmap

The one plan for Brawl. A box is ticked when the thing works, or the decision is made.

## Decided

- [x] Written in Rust, on Bruiser, with its own implementation and API
- [x] Widgets are drawn afresh each frame. The application owns the state and the input
- [x] Foundations belong in Bruiser and are not copied here
- [x] Themes are optional
- [x] Useful without any other BrawlerTUI project except Bruiser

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

Not verified yet: a compile on Rust 1.85, any other terminal, and how Japanese text looks, because the test laptop has no Japanese font. Its width and wrapping were checked.

## Dependency updates

- [x] Bruiser `bfa91bc` to `6c81fdb`, on 31 December 2026. Bruiser now leaves out the 12 invisible characters that change text direction, so every widget does too. Its only other changes are to its tests and documentation. Brawl's own code is unchanged

Checked with `rustc 1.100.1`: formatting, Clippy, 34 tests in debug and release builds, and the example build. In a pseudo-terminal with scripted keys, the showcase sent exactly the same output before and after: all three themes, every topic and border, progress, resizing, the small-window message and quitting. It was not looked at again in foot or Ruckus.

- [x] Bruiser's address, from the `jupitermission` organisation to `brawlertui`, on 31 December 2026. The commit is the same, `6c81fdb`. An application that also names Bruiser must use the same address as Brawl, or Cargo treats them as two different libraries

## Later

Added when a real application needs them, not before.

- [ ] Tables, tabs and text input
- [ ] Mouse support, such as finding the item under the pointer
- [ ] More themes, each with its source and licence checked

## Not planned

- Depending on another terminal UI framework, or matching its API
- Reading input or running the application's main loop
- Requiring MoonPie, Ruckus, Rumble or Blutto
