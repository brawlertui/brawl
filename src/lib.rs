//! Widgets, components and themes for the [Bruiser](bruiser) terminal UI
//! library.
//!
//! Every widget here is a plain [`bruiser::Widget`]. Build one, draw it, and
//! let it go. The application keeps all lasting state and reads its own input.
//!
//! The package is named `brawlertui-brawl`. The library is `brawl`.
//!
//! Three rules hold for every widget:
//!
//! - It paints the whole area it is given, so nothing older shows through. To
//!   layer widgets, draw the one at the back first.
//! - An area partly outside the buffer is cut off at the edge, not squeezed in.
//!   A [`List`] still scrolls its selected item into the part that shows.
//! - An empty area draws nothing.
//!
//! ```
//! use brawl::{List, ListState, Panel, Theme};
//! use bruiser::Terminal;
//!
//! # fn main() -> std::io::Result<()> {
//! let theme = Theme::default();
//! let items = ["Tea".into(), "Coffee".into()];
//! let mut state = ListState::new(Some(0));
//!
//! let mut terminal = Terminal::test(20, 4)?; // Terminal::new() for a real one
//! terminal.draw(|frame| {
//!     let panel = Panel::new().title("Drinks").theme(&theme);
//!     let inner = panel.inner(frame.area());
//!     frame.render_widget(panel, frame.area());
//!     frame.render_widget(List::new(&items, &mut state).theme(&theme), inner);
//! })?;
//! # assert_eq!(terminal.backend().buffer().get(3, 1).unwrap().symbol(), "T");
//! # Ok(())
//! # }
//! ```

mod chart;
mod draw;
mod gauge;
mod list;
mod palette;
mod panel;
mod paragraph;
mod text;
mod theme;

pub use chart::{ChartMode, Series, TimeSeriesChart};
pub use gauge::{Gauge, ProgressBar};
pub use list::{List, ListState};
pub use palette::DataPalette;
pub use panel::{Border, Panel};
pub use paragraph::Paragraph;
pub use text::{Alignment, Line, Span};
pub use theme::Theme;

#[cfg(test)]
mod tests;
