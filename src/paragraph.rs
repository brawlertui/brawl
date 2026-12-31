use std::borrow::Cow;
use std::ops::Range;

use bruiser::{Buffer, Rect, Style, Widget};

use crate::draw::{Piece, draw_pieces, fill, width_of};
use crate::{Alignment, Line, Theme};

/// Lines of text, with optional word wrap and scrolling.
#[derive(Clone, Debug)]
pub struct Paragraph<'a> {
    lines: Vec<Line<'a>>,
    style: Style,
    alignment: Alignment,
    wrap: bool,
    scroll: usize,
}

impl<'a> Paragraph<'a> {
    /// Plain text, split at its line breaks.
    pub fn new(text: impl Into<Cow<'a, str>>) -> Self {
        Self::from_lines(match text.into() {
            Cow::Borrowed(text) => text.lines().map(Line::from).collect(),
            Cow::Owned(text) => text.lines().map(|l| Line::from(l.to_string())).collect(),
        })
    }

    pub fn from_lines(lines: Vec<Line<'a>>) -> Self {
        Self {
            lines,
            style: Theme::TERMINAL.base,
            alignment: Alignment::Left,
            wrap: false,
            scroll: 0,
        }
    }

    pub fn theme(self, theme: &Theme) -> Self {
        self.style(theme.base)
    }

    /// The background, and the style of spans without their own.
    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    pub fn alignment(mut self, alignment: Alignment) -> Self {
        self.alignment = alignment;
        self
    }

    /// Wrap long lines at spaces. A word wider than the area is broken.
    pub fn wrap(mut self) -> Self {
        self.wrap = true;
        self
    }

    /// Skip this many rows, counted after wrapping.
    pub fn scroll(mut self, rows: usize) -> Self {
        self.scroll = rows;
        self
    }

    /// Rows needed to show everything at this width. Use it to limit scrolling.
    pub fn line_count(&self, width: u16) -> usize {
        if width == 0 {
            0
        } else if self.wrap {
            self.lines
                .iter()
                .map(|line| wrap(&line.pieces(), width).len())
                .sum()
        } else {
            self.lines.len()
        }
    }
}

impl Widget for Paragraph<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let visible = area.intersection(buf.area());
        if visible.is_empty() {
            return;
        }
        fill(buf, area, " ", self.style);

        let mut rows = visible.y..visible.bottom();
        // Unwrapped, a row is a line, so the skipped ones need no measuring.
        let (skip_lines, mut skip_rows) = if self.wrap {
            (0, self.scroll)
        } else {
            (self.scroll, 0)
        };
        for line in self.lines.iter().skip(skip_lines) {
            let pieces = line.pieces();
            let ranges = if self.wrap {
                wrap(&pieces, area.width)
            } else {
                std::iter::once(0..pieces.len()).collect()
            };
            for range in ranges {
                if skip_rows > 0 {
                    skip_rows -= 1;
                    continue;
                }
                let Some(y) = rows.next() else {
                    return;
                };
                let row = &pieces[range];
                let offset = self.alignment.offset(area.width, width_of(row));
                draw_pieces(
                    buf,
                    area.x.saturating_add(offset),
                    y,
                    visible.right(),
                    row,
                    |piece, _| piece.style.unwrap_or(self.style),
                );
            }
        }
    }
}

/// Split a line into rows no wider than `width`, which must not be 0.
///
/// Spaces at a wrap are dropped; other spaces are kept. A character wider than
/// the whole area is left out, as Bruiser would.
fn wrap(pieces: &[Piece<'_>], width: u16) -> Vec<Range<usize>> {
    let is_space = |i: usize| pieces[i].text == " ";
    let mut rows = Vec::new();
    let mut start = 0;
    while start < pieces.len() {
        let mut end = start;
        let mut used: u16 = 0;
        let mut in_text = false;
        // The last space with text before it on this row.
        let mut last_space = None;
        while end < pieces.len() {
            let next = used.saturating_add(pieces[end].width);
            if next > width {
                break;
            }
            if !is_space(end) {
                in_text = true;
            } else if in_text {
                last_space = Some(end);
            }
            used = next;
            end += 1;
        }
        if end == pieces.len() {
            rows.push(start..end);
            break;
        }
        if end == start {
            start += 1;
            continue;
        }

        let cut = match last_space {
            Some(space) if !is_space(end) => space,
            _ => end,
        };
        let mut row_end = cut;
        while row_end > start && is_space(row_end - 1) {
            row_end -= 1;
        }
        rows.push(start..row_end);
        start = cut;
        while start < pieces.len() && is_space(start) {
            start += 1;
        }
    }
    if rows.is_empty() {
        rows.push(0..0);
    }
    rows
}
