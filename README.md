# Brawl

Widgets, components and themes for terminal apps, built on [Bruiser](https://github.com/brawlertui/bruiser).

Each widget is small, works on its own, and draws into a Bruiser buffer. Your application keeps the state and reads the keys. Combining Brawl with other BrawlerTUI projects is optional.

**Status: Phase 1.** The first widgets work. The API can still change, and nothing has been released. What comes next is in the [roadmap](ROADMAP.md).

## What works now

| Widget | What it does |
| --- | --- |
| `Panel` | A border in four styles, with a title and padding |
| `Paragraph` | Plain or styled text, with alignment, word wrap and scrolling |
| `List` | One item per row, with a selection that stays in view |
| `Gauge` | A filled block with a label |
| `ProgressBar` | A bar one row high |

`Span` and `Line` hold styled text. `Theme` is a plain set of styles, and is optional. Three themes are included: the terminal's own colours, Tokyo Night and Catppuccin Latte.

## Try it

```
cargo run --example showcase
```

Every widget on one screen. Up and Down choose a topic, Left and Right change the progress, `t` changes the theme, `b` changes the border, and `q` or Esc leaves.

Brawl is not on crates.io. To use it, depend on a commit of this repository. Use the same Bruiser commit that [`Cargo.toml`](Cargo.toml) names, or the types will not match.

```rust
let panel = Panel::new().title("Drinks").theme(&theme);
let inner = panel.inner(area);
frame.render_widget(panel, area);
frame.render_widget(List::new(&items, &mut state).theme(&theme), inner);
```

The declared minimum is Rust 1.85, but it has only been tested with Rust 1.100.1, in the foot and Ruckus terminals on Arch Linux.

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
