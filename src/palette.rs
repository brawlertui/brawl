use std::borrow::Cow;

use bruiser::{Color, Style};

use crate::Theme;

const TERMINAL_COLORS: [Color; 8] = [
    Color::Cyan,
    Color::Green,
    Color::Magenta,
    Color::Yellow,
    Color::Blue,
    Color::Red,
    Color::BrightCyan,
    Color::BrightGreen,
];

const WORKSTATION_COLORS: [Color; 8] = [
    rgb(0x00e5ff), // Cyan
    rgb(0xff7b89), // Coral
    rgb(0x4ade80), // Mint green
    rgb(0xa78bfa), // Violet
    rgb(0xfacc15), // Amber
    rgb(0x38bdf8), // Sky blue
    rgb(0xfb923c), // Orange
    rgb(0xf472b6), // Rose
];

const TOKYO_NIGHT_COLORS: [Color; 8] = [
    rgb(0x7aa2f7),
    rgb(0x9ece6a),
    rgb(0xbb9af7),
    rgb(0xe0af68),
    rgb(0x7dcfff),
    rgb(0xf7768e),
    rgb(0x73daca),
    rgb(0xff9e64),
];

const CATPPUCCIN_LATTE_COLORS: [Color; 8] = [
    rgb(0x1e66f5),
    rgb(0x40a02b),
    rgb(0x8839ef),
    rgb(0xfe640b),
    rgb(0x04a5e5),
    rgb(0xd20f39),
    rgb(0x179299),
    rgb(0xdf8e1d),
];

/// A standalone colour palette for data-visualisation widgets.
///
/// `DataPalette` is separate from [`Theme`] so applications can mix any UI
/// theme with any data colour scheme—or supply arbitrary colours of their own—
/// without altering [`Theme`].
///
/// Presets are provided for the terminal's own colours ([`Self::TERMINAL`]),
/// a high-contrast workstation look ([`Self::WORKSTATION`]), and Brawl's
/// built-in themes ([`Self::TOKYO_NIGHT`] and [`Self::CATPPUCCIN_LATTE`]).
/// Applications can also build a palette from any list of [`Color`] values
/// with [`Self::new`] or [`Self::with_colors`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataPalette {
    series: Cow<'static, [Color]>,
    /// Background painted across the chart area.
    pub background: Style,
    /// Style for axis lines and tick marks.
    pub axis: Style,
    /// Style for reference lines such as the zero baseline.
    pub grid: Style,
    /// Style for axis values, time labels and legend text.
    pub label: Style,
}

impl Default for DataPalette {
    fn default() -> Self {
        Self::TERMINAL
    }
}

impl DataPalette {
    /// The terminal's own 16-colour palette. Charts start with this one.
    pub const TERMINAL: Self = Self {
        series: Cow::Borrowed(&TERMINAL_COLORS),
        background: Style::new(),
        axis: Style::new().fg(Color::BrightBlack),
        grid: Style::new().fg(Color::BrightBlack),
        label: Style::new(),
    };

    /// A vivid true-colour palette on a dark canvas, suited to dense telemetry
    /// and multi-series dashboards.
    pub const WORKSTATION: Self = {
        let bg = Style::new().fg(rgb(0xe2e8f0)).bg(rgb(0x0b0e14));
        Self {
            series: Cow::Borrowed(&WORKSTATION_COLORS),
            background: bg,
            axis: bg.fg(rgb(0x64748b)),
            grid: bg.fg(rgb(0x334155)),
            label: bg.fg(rgb(0xcbd5e1)),
        }
    };

    /// Data colours matched to [`Theme::TOKYO_NIGHT`] (Tokyo Night, copyright
    /// (c) 2018-present Enkia, MIT licence; see `THEMES.md`).
    pub const TOKYO_NIGHT: Self = {
        let bg = Style::new().fg(rgb(0xc0caf5)).bg(rgb(0x1a1b26));
        Self {
            series: Cow::Borrowed(&TOKYO_NIGHT_COLORS),
            background: bg,
            axis: bg.fg(rgb(0x565f89)),
            grid: bg.fg(rgb(0x3b4261)),
            label: bg.fg(rgb(0xa9b1d6)),
        }
    };

    /// Data colours matched to [`Theme::CATPPUCCIN_LATTE`] (Catppuccin Latte,
    /// copyright (c) 2021 Catppuccin, MIT licence; see `THEMES.md`).
    pub const CATPPUCCIN_LATTE: Self = {
        let bg = Style::new().fg(rgb(0x4c4f69)).bg(rgb(0xeff1f5));
        Self {
            series: Cow::Borrowed(&CATPPUCCIN_LATTE_COLORS),
            background: bg,
            axis: bg.fg(rgb(0x8c8fa1)),
            grid: bg.fg(rgb(0xbcc0cc)),
            label: bg.fg(rgb(0x4c4f69)),
        }
    };

    /// Build a palette from arbitrary application-defined series colours.
    ///
    /// Axis, grid, label and background styles default to [`Self::TERMINAL`]
    /// and can be adjusted with the builder methods or [`Self::with_theme`].
    pub fn new(colors: impl Into<Vec<Color>>) -> Self {
        Self {
            series: Cow::Owned(colors.into()),
            ..Self::TERMINAL
        }
    }

    /// Replace the series colours with an arbitrary application-defined list.
    pub fn with_colors(mut self, colors: impl Into<Vec<Color>>) -> Self {
        self.series = Cow::Owned(colors.into());
        self
    }

    /// Adopt a [`Theme`]'s background, border and muted styles while keeping
    /// this palette's series colours.
    pub fn with_theme(mut self, theme: &Theme) -> Self {
        self.background = theme.base;
        self.axis = theme.border;
        self.grid = theme.border;
        self.label = theme.muted;
        self
    }

    /// Set the chart background style, updating axis, grid and label
    /// backgrounds to match so the chart has a uniform background.
    pub fn background(mut self, style: Style) -> Self {
        self.background = style;
        self.axis.bg = style.bg;
        self.grid.bg = style.bg;
        self.label.bg = style.bg;
        self
    }

    /// Set the axis line style.
    pub fn axis_style(mut self, style: Style) -> Self {
        self.axis = style;
        self
    }

    /// Set the reference/baseline grid style.
    pub fn grid_style(mut self, style: Style) -> Self {
        self.grid = style;
        self
    }

    /// Set the axis and legend label style.
    pub fn label_style(mut self, style: Style) -> Self {
        self.label = style;
        self
    }

    /// All configured series colours in order.
    pub fn colors(&self) -> &[Color] {
        &self.series
    }

    /// Return the colour for series `index`, cycling through [`Self::colors`].
    ///
    /// If the palette has no series colours, returns [`Color::Reset`].
    pub fn color(&self, index: usize) -> Color {
        if self.series.is_empty() {
            Color::Reset
        } else {
            self.series[index % self.series.len()]
        }
    }
}

const fn rgb(hex: u32) -> Color {
    Color::Rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}
