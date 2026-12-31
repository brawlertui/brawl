//! Drawing shared by the widgets.

use bruiser::{Buffer, Rect, Style, graphemes};

/// One character as Bruiser draws it. Without a style, it takes the widget's.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Piece<'a> {
    pub text: &'a str,
    pub width: u16,
    pub style: Option<Style>,
}

pub(crate) fn pieces(text: &str, style: Option<Style>) -> impl Iterator<Item = Piece<'_>> {
    graphemes(text).map(move |(text, width)| Piece { text, width, style })
}

pub(crate) fn width_of(pieces: &[Piece<'_>]) -> u16 {
    pieces
        .iter()
        .fold(0, |total, piece| total.saturating_add(piece.width))
}

/// Paint every visible cell of `area` with `symbol`, one column wide.
pub(crate) fn fill(buf: &mut Buffer, area: Rect, symbol: &str, style: Style) {
    let area = area.intersection(buf.area());
    let row = symbol.repeat(usize::from(area.width));
    for y in area.y..area.bottom() {
        buf.set_string_until(area.x, y, area.right(), &row, style);
    }
}

/// Draw pieces from column `x`, stopping before `right`. `style` is given each
/// piece and the column it starts in.
///
/// Each character is drawn on its own, so characters that were measured apart
/// cannot join up and change width.
pub(crate) fn draw_pieces(
    buf: &mut Buffer,
    mut x: u16,
    y: u16,
    right: u16,
    pieces: &[Piece<'_>],
    style: impl Fn(&Piece<'_>, u16) -> Style,
) {
    let mut rest = pieces;
    while let [piece, tail @ ..] = rest {
        if x >= right {
            break;
        }
        // Bruiser attaches a zero-width character only within one draw.
        let marks = tail.iter().take_while(|next| next.width == 0).count();
        let mut joined = String::new();
        if marks > 0 {
            joined.push_str(piece.text);
            joined.extend(tail[..marks].iter().map(|mark| mark.text));
        }
        // Joined up, they may be a wider character than the one measured.
        let whole = marks > 0 && graphemes(&joined).map(|(_, w)| w).sum::<u16>() == piece.width;
        let text = if whole { &joined } else { piece.text };
        buf.set_string_until(x, y, right, text, style(piece, x));
        x = x.saturating_add(piece.width);
        rest = &tail[marks..];
    }
}
