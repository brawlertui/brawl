use bruiser::{Buffer, Rect, Style, Widget};

use crate::draw::{draw_pieces, fill, pieces, width_of};
use crate::{Line, Theme};

/// Which item of a [`List`] is selected, and how far it has scrolled.
///
/// The application owns this and changes the selection. Drawing the list only
/// moves the scroll position, to keep the selected item in view.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ListState {
    selected: Option<usize>,
    offset: usize,
}

impl ListState {
    pub fn new(selected: Option<usize>) -> Self {
        Self {
            selected,
            offset: 0,
        }
    }

    pub fn selected(&self) -> Option<usize> {
        self.selected
    }

    pub fn select(&mut self, item: Option<usize>) {
        self.selected = item;
    }

    /// The first item in view when the list was last drawn.
    pub fn offset(&self) -> usize {
        self.offset
    }

    /// Select the next of `len` items, stopping at the last. With nothing
    /// selected, this selects the first.
    pub fn select_next(&mut self, len: usize) {
        self.selected = len.checked_sub(1).map(|last| match self.selected {
            Some(item) => item.saturating_add(1).min(last),
            None => 0,
        });
    }

    /// Select the previous of `len` items, stopping at the first. With nothing
    /// selected, this selects the last.
    pub fn select_previous(&mut self, len: usize) {
        self.selected = len.checked_sub(1).map(|last| match self.selected {
            Some(item) => item.saturating_sub(1).min(last),
            None => last,
        });
    }

    fn scroll_into_view(&mut self, len: usize, height: usize) {
        self.offset = self.offset.min(len.saturating_sub(height));
        if let Some(item) = self.selected.filter(|&item| item < len) {
            if item < self.offset {
                self.offset = item;
            } else if item - self.offset >= height {
                self.offset = item + 1 - height;
            }
        }
    }
}

/// Items on one row each, with one of them selected.
#[derive(Debug)]
pub struct List<'a> {
    items: &'a [Line<'a>],
    state: &'a mut ListState,
    marker: &'a str,
    style: Style,
    selected_style: Style,
}

impl<'a> List<'a> {
    pub fn new(items: &'a [Line<'a>], state: &'a mut ListState) -> Self {
        Self {
            items,
            state,
            marker: "> ",
            style: Theme::TERMINAL.base,
            selected_style: Theme::TERMINAL.selected,
        }
    }

    pub fn theme(self, theme: &Theme) -> Self {
        self.style(theme.base).selected_style(theme.selected)
    }

    /// Text before the selected item. Other items are indented to match.
    pub fn marker(mut self, marker: &'a str) -> Self {
        self.marker = marker;
        self
    }

    /// The background, and the style of spans without their own.
    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    /// The style of the whole selected row. It replaces the styles of its spans.
    pub fn selected_style(mut self, style: Style) -> Self {
        self.selected_style = style;
        self
    }
}

impl Widget for List<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let visible = area.intersection(buf.area());
        if visible.is_empty() {
            return;
        }
        fill(buf, area, " ", self.style);
        self.state
            .scroll_into_view(self.items.len(), usize::from(visible.height));

        let marker: Vec<_> = pieces(self.marker, None).collect();
        let text_x = area.x.saturating_add(width_of(&marker));
        let items = self.items.iter().enumerate().skip(self.state.offset);
        for (y, (index, item)) in (visible.y..visible.bottom()).zip(items) {
            let selected = self.state.selected == Some(index);
            if selected {
                let row = Rect::new(area.x, y, area.width, 1);
                fill(buf, row, " ", self.selected_style);
                draw_pieces(buf, area.x, y, visible.right(), &marker, |_, _| {
                    self.selected_style
                });
            }
            draw_pieces(
                buf,
                text_x,
                y,
                visible.right(),
                &item.pieces(),
                |piece, _| match piece.style {
                    _ if selected => self.selected_style,
                    Some(style) => style,
                    None => self.style,
                },
            );
        }
    }
}
