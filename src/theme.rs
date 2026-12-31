use bruiser::{Color, Style};

/// A set of styles for a whole screen.
///
/// Themes are optional. Give one to a widget's `theme` method, or set its
/// styles one by one. The fields are public, so an application can make its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme {
    /// Ordinary text and the background.
    pub base: Style,
    /// Less important text, and the empty part of a progress bar.
    pub muted: Style,
    /// Text that should stand out, and the filled part of a progress bar.
    pub accent: Style,
    pub border: Style,
    pub title: Style,
    /// The selected row of a list.
    pub selected: Style,
    /// The filled part of a gauge.
    pub filled: Style,
    /// The empty part of a gauge.
    pub unfilled: Style,
    pub success: Style,
    pub warning: Style,
    pub error: Style,
}

impl Default for Theme {
    fn default() -> Self {
        Self::TERMINAL
    }
}

impl Theme {
    /// The terminal's own colours. Widgets start with this one.
    pub const TERMINAL: Self = Self {
        base: Style::new(),
        muted: Style::new().fg(Color::BrightBlack),
        accent: Style::new().fg(Color::Cyan),
        border: Style::new().fg(Color::BrightBlack),
        title: Style::new().bold(),
        selected: Style::new().fg(Color::Black).bg(Color::Cyan),
        filled: Style::new().fg(Color::Black).bg(Color::Cyan),
        unfilled: Style::new().fg(Color::BrightWhite).bg(Color::BrightBlack),
        success: Style::new().fg(Color::Green),
        warning: Style::new().fg(Color::Yellow),
        error: Style::new().fg(Color::Red),
    };

    /// Colours from Tokyo Night, copyright (c) 2018-present Enkia, used under
    /// the MIT licence. See `THEMES.md`.
    pub const TOKYO_NIGHT: Self = {
        let base = Style::new().fg(rgb(0xc0caf5)).bg(rgb(0x1a1b26));
        Self {
            base,
            muted: base.fg(rgb(0x9aa5ce)),
            accent: base.fg(rgb(0x7aa2f7)),
            border: base.fg(rgb(0x363b54)),
            title: base.bold(),
            selected: base.bg(rgb(0x29355a)),
            filled: Style::new().fg(rgb(0x16161e)).bg(rgb(0x7aa2f7)),
            unfilled: base.bg(rgb(0x292e42)),
            success: base.fg(rgb(0x9ece6a)),
            warning: base.fg(rgb(0xe0af68)),
            error: base.fg(rgb(0xf7768e)),
        }
    };

    /// Colours from Catppuccin Latte, copyright (c) 2021 Catppuccin, used under
    /// the MIT licence. See `THEMES.md`.
    pub const CATPPUCCIN_LATTE: Self = {
        let base = Style::new().fg(rgb(0x4c4f69)).bg(rgb(0xeff1f5));
        Self {
            base,
            muted: base.fg(rgb(0x5c5f77)),
            accent: base.fg(rgb(0x8839ef)),
            border: base.fg(rgb(0xbcc0cc)),
            title: base.bold(),
            selected: base.bg(rgb(0xdce0e8)),
            filled: Style::new().fg(rgb(0xeff1f5)).bg(rgb(0x8839ef)),
            unfilled: base.bg(rgb(0xdce0e8)),
            success: base.fg(rgb(0x40a02b)),
            warning: base.fg(rgb(0xfe640b)),
            error: base.fg(rgb(0xd20f39)),
        }
    };
}

const fn rgb(hex: u32) -> Color {
    Color::Rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}
