use std::borrow::Cow;

use bruiser::{Buffer, Rect, Style, Widget};

use crate::draw::{draw_pieces, fill, pieces, width_of};
use crate::{Alignment, Theme};

/// How much of `whole` a ratio covers, to the nearest part. Only a finished
/// ratio covers all of it. Anything that is not a number counts as 0.
fn share(ratio: f64, whole: u16) -> u16 {
    if ratio >= 1.0 {
        return whole;
    }
    // The cast turns NaN and negative numbers into 0.
    let part = (ratio * f64::from(whole)).round() as u16;
    part.min(whole.saturating_sub(1))
}

/// A filled block with a label in the middle.
#[derive(Clone, Debug)]
pub struct Gauge<'a> {
    ratio: f64,
    label: Option<Cow<'a, str>>,
    filled: Style,
    unfilled: Style,
}

impl<'a> Gauge<'a> {
    /// `ratio` runs from 0.0 to 1.0. Values outside that are brought inside it.
    pub fn new(ratio: f64) -> Self {
        Self {
            ratio,
            label: None,
            filled: Theme::TERMINAL.filled,
            unfilled: Theme::TERMINAL.unfilled,
        }
    }

    pub fn theme(self, theme: &Theme) -> Self {
        self.filled_style(theme.filled)
            .unfilled_style(theme.unfilled)
    }

    /// Replace the percentage. An empty label shows nothing.
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The filled part. Its background is what makes it visible.
    pub fn filled_style(mut self, style: Style) -> Self {
        self.filled = style;
        self
    }

    pub fn unfilled_style(mut self, style: Style) -> Self {
        self.unfilled = style;
        self
    }
}

impl Widget for Gauge<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.is_empty() {
            return;
        }
        let (filled, unfilled) = area.split_left(share(self.ratio, area.width));
        fill(buf, filled, " ", self.filled);
        fill(buf, unfilled, " ", self.unfilled);

        let label = self
            .label
            .unwrap_or_else(|| format!("{}%", share(self.ratio, 100)).into());
        let label: Vec<_> = pieces(&label, None).collect();
        let offset = Alignment::Center.offset(area.width, width_of(&label));
        draw_pieces(
            buf,
            area.x.saturating_add(offset),
            area.y.saturating_add((area.height - 1) / 2),
            area.right(),
            &label,
            |_, x| {
                if x < filled.right() {
                    self.filled
                } else {
                    self.unfilled
                }
            },
        );
    }
}

/// A bar one row high. The filled part is also a heavier line, so it does not
/// rely on colour.
#[derive(Clone, Debug)]
pub struct ProgressBar {
    ratio: f64,
    filled: Style,
    unfilled: Style,
}

impl ProgressBar {
    /// `ratio` runs from 0.0 to 1.0. Values outside that are brought inside it.
    pub fn new(ratio: f64) -> Self {
        Self {
            ratio,
            filled: Theme::TERMINAL.accent,
            unfilled: Theme::TERMINAL.muted,
        }
    }

    pub fn theme(self, theme: &Theme) -> Self {
        self.filled_style(theme.accent).unfilled_style(theme.muted)
    }

    pub fn filled_style(mut self, style: Style) -> Self {
        self.filled = style;
        self
    }

    pub fn unfilled_style(mut self, style: Style) -> Self {
        self.unfilled = style;
        self
    }
}

impl Widget for ProgressBar {
    /// The bar is the first row of `area`. Any rows below it are left empty, in
    /// the unfilled style.
    fn render(self, area: Rect, buf: &mut Buffer) {
        let (row, below) = area.split_top(1);
        let (filled, unfilled) = row.split_left(share(self.ratio, row.width));
        fill(buf, filled, "━", self.filled);
        fill(buf, unfilled, "─", self.unfilled);
        fill(buf, below, " ", self.unfilled);
    }
}
