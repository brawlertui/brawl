use std::borrow::Cow;

use bruiser::Style;

use crate::draw::{Piece, pieces, width_of};

/// Where text sits between the left and right edges.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Alignment {
    #[default]
    Left,
    Center,
    Right,
}

impl Alignment {
    /// Columns to leave before text of this width. Text that is too wide
    /// starts at the left, so its beginning is what shows.
    pub(crate) fn offset(self, available: u16, width: u16) -> u16 {
        let spare = available.saturating_sub(width);
        match self {
            Self::Left => 0,
            Self::Center => spare / 2,
            Self::Right => spare,
        }
    }
}

/// A piece of text in one style.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Span<'a> {
    pub(crate) content: Cow<'a, str>,
    pub(crate) style: Option<Style>,
}

impl<'a> Span<'a> {
    /// Text that takes the style of the widget it is drawn in.
    pub fn new(content: impl Into<Cow<'a, str>>) -> Self {
        Self {
            content: content.into(),
            style: None,
        }
    }

    /// Text with its own complete style, including its background.
    pub fn styled(content: impl Into<Cow<'a, str>>, style: Style) -> Self {
        Self {
            content: content.into(),
            style: Some(style),
        }
    }
}

/// One line of text, made of spans. Line breaks inside a span are left out.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Line<'a> {
    pub(crate) spans: Vec<Span<'a>>,
}

impl<'a> Line<'a> {
    pub fn new(spans: Vec<Span<'a>>) -> Self {
        Self { spans }
    }

    /// Columns this line takes when drawn, as Bruiser measures them.
    pub fn width(&self) -> u16 {
        width_of(&self.pieces())
    }

    pub(crate) fn pieces(&self) -> Vec<Piece<'_>> {
        self.spans
            .iter()
            .flat_map(|span| pieces(&span.content, span.style))
            .collect()
    }
}

impl<'a> From<&'a str> for Line<'a> {
    fn from(text: &'a str) -> Self {
        Span::new(text).into()
    }
}

impl From<String> for Line<'_> {
    fn from(text: String) -> Self {
        Span::new(text).into()
    }
}

impl<'a> From<Span<'a>> for Line<'a> {
    fn from(span: Span<'a>) -> Self {
        Self::new(vec![span])
    }
}
