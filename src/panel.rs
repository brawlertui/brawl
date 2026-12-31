use bruiser::{Buffer, Rect, Style, Widget};

use crate::draw::{Piece, draw_pieces, fill, width_of};
use crate::{Alignment, Line, Theme};

/// The lines around a [`Panel`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Border {
    #[default]
    Plain,
    Rounded,
    Double,
    Thick,
}

impl Border {
    /// Top left, top right, bottom left, bottom right, horizontal, vertical.
    const fn symbols(self) -> [&'static str; 6] {
        match self {
            Self::Plain => ["┌", "┐", "└", "┘", "─", "│"],
            Self::Rounded => ["╭", "╮", "╰", "╯", "─", "│"],
            Self::Double => ["╔", "╗", "╚", "╝", "═", "║"],
            Self::Thick => ["┏", "┓", "┗", "┛", "━", "┃"],
        }
    }
}

/// A bordered box with an optional title.
///
/// Draw the panel, then draw its content in [`Panel::inner`].
#[derive(Clone, Debug)]
pub struct Panel<'a> {
    title: Line<'a>,
    title_alignment: Alignment,
    border: Border,
    padding: (u16, u16),
    style: Style,
    border_style: Style,
    title_style: Style,
}

impl Default for Panel<'_> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> Panel<'a> {
    pub fn new() -> Self {
        Self {
            title: Line::default(),
            title_alignment: Alignment::Left,
            border: Border::Plain,
            padding: (0, 0),
            style: Style::new(),
            border_style: Style::new(),
            title_style: Style::new(),
        }
        .theme(&Theme::TERMINAL)
    }

    pub fn theme(mut self, theme: &Theme) -> Self {
        self.style = theme.base;
        self.border_style = theme.border;
        self.title_style = theme.title;
        self
    }

    pub fn title(mut self, title: impl Into<Line<'a>>) -> Self {
        self.title = title.into();
        self
    }

    pub fn title_alignment(mut self, alignment: Alignment) -> Self {
        self.title_alignment = alignment;
        self
    }

    pub fn border(mut self, border: Border) -> Self {
        self.border = border;
        self
    }

    /// Empty columns and rows between the border and the content, on each side.
    pub fn padding(mut self, columns: u16, rows: u16) -> Self {
        self.padding = (columns, rows);
        self
    }

    /// The background inside the border.
    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    pub fn border_style(mut self, style: Style) -> Self {
        self.border_style = style;
        self
    }

    pub fn title_style(mut self, style: Style) -> Self {
        self.title_style = style;
        self
    }

    /// Where the content goes when this panel is drawn in `area`. It is empty
    /// if there is no room.
    pub fn inner(&self, area: Rect) -> Rect {
        let columns = self.padding.0.saturating_add(1);
        let rows = self.padding.1.saturating_add(1);
        let width = area.width.saturating_sub(columns.saturating_mul(2));
        let height = area.height.saturating_sub(rows.saturating_mul(2));
        if width == 0 || height == 0 {
            return Rect::new(area.x, area.y, 0, 0);
        }
        Rect::new(
            area.x.saturating_add(columns),
            area.y.saturating_add(rows),
            width,
            height,
        )
    }
}

impl Widget for Panel<'_> {
    /// An area under two columns or rows has no room for a border, so it only
    /// gets the background.
    fn render(self, area: Rect, buf: &mut Buffer) {
        fill(buf, area, " ", self.style);
        if area.width < 2 || area.height < 2 {
            return;
        }

        let [
            top_left,
            top_right,
            bottom_left,
            bottom_right,
            horizontal,
            vertical,
        ] = self.border.symbols();
        let style = self.border_style;
        let (left, top) = (area.x, area.y);
        let (right, bottom) = (area.right() - 1, area.bottom() - 1);
        for y in [top, bottom] {
            fill(buf, Rect::new(left, y, area.width, 1), horizontal, style);
        }
        for x in [left, right] {
            fill(buf, Rect::new(x, top, 1, area.height), vertical, style);
        }
        buf.set_string(left, top, top_left, style);
        buf.set_string(right, top, top_right, style);
        buf.set_string(left, bottom, bottom_left, style);
        buf.set_string(right, bottom, bottom_right, style);

        let title = self.title.pieces();
        if title.is_empty() {
            return;
        }
        let space = Piece {
            text: " ",
            width: 1,
            style: None,
        };
        let title = [&[space], title.as_slice(), &[space]].concat();
        let offset = self
            .title_alignment
            .offset(area.width - 2, width_of(&title));
        draw_pieces(
            buf,
            left.saturating_add(1).saturating_add(offset),
            top,
            right,
            &title,
            |piece, _| piece.style.unwrap_or(self.title_style),
        );
    }
}
