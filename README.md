# Brawl

> **Active development has moved to [brawlertui/brawlertui](https://github.com/brawlertui/brawlertui).** Brawl remains an independent crate ([`brawlertui-brawl`](https://crates.io/crates/brawlertui-brawl) on crates.io); this repository, its tags (`v0.1.0`, `v0.1.1`) and published releases remain accessible.

Widgets, components and themes for terminal apps, built on [Bruiser](https://github.com/brawlertui/brawlertui/tree/main/bruiser).

Each widget is small, works on its own, and draws into a Bruiser buffer. Your application keeps the state and reads the keys. Combining Brawl with other BrawlerTUI projects is optional.

**Status: Phase 1.** The first widgets work. The API can still change. What comes next is in the [roadmap](ROADMAP.md).

## What works now

| Widget | What it does |
| --- | --- |
| `Panel` | A border in four styles, with a title and padding |
| `Paragraph` | Plain or styled text, with alignment, word wrap and scrolling |
| `List` | One item per row, with a selection that stays in view |
| `Gauge` | A filled block with a label |
| `ProgressBar` | A bar one row high |
| `TimeSeriesChart` | A Braille time-series chart with line, area and mirrored modes |

`Span` and `Line` hold styled text. `Theme` is a plain set of styles, and is optional. Three themes are included: the terminal's own colours, Tokyo Night and Catppuccin Latte. `DataPalette` holds series, axis and grid colours for data visualisations, with built-in presets (`TERMINAL`, `WORKSTATION`, `TOKYO_NIGHT`, `CATPPUCCIN_LATTE`) and custom colour support.

## Use it

The package is named `brawlertui-brawl`. In code, the library is `brawl`. It is built on Bruiser, which your application needs as well:

```toml
[dependencies]
brawlertui-brawl = "0.1"
brawlertui-bruiser = "0.1"
```

```rust
use brawl::{List, Panel, Theme};
use bruiser::Terminal;
```

Both must come from crates.io. Cargo treats a copy of Bruiser from Git as a different library, and the types will not match.

A panel with a list inside:

```rust
let panel = Panel::new().title("Drinks").theme(&theme);
let inner = panel.inner(area);
frame.render_widget(panel, area);
frame.render_widget(List::new(&items, &mut state).theme(&theme), inner);
```

It needs Rust 1.85 or later. The tests pass with Rust 1.85.0 and 1.100.1. It has been used in the foot and Ruckus terminals on Arch Linux, and not yet in others.

## Try it

From a copy of this repository:

```
cargo run --example showcase
```

Every Phase 1 widget on one screen. Up and Down choose a topic, Left and Right change the progress, `t` changes the theme, `b` changes the border, and `q` or Esc leaves.

To see the data-visualisation charts:

```
cargo run --example charts
```

## BrawlerTUI

Brawl is part of the core toolkit of [BrawlerTUI](https://github.com/brawlertui), a terminal-focused ecosystem.

| Name | Role |
| --- | --- |
| **Bruiser** | TUI core |
| **Brawl** | Widgets, components and themes (this crate) |
| **Blutto** | CLI framework (planned) |
| **Rumble** | Pixel graphics toolkit for Wayland |

## Licence

[MIT](LICENSE). Two themes use colours from other projects. Their notices are in [THEMES.md](THEMES.md).
