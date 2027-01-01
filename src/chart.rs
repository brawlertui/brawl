use std::borrow::Cow;

use bruiser::{Buffer, Color, Rect, Style, Widget};

use crate::draw::{draw_pieces, fill, pieces, width_of};
use crate::{DataPalette, Theme};

/// Braille dot bitmask for a 2×4 cell grid: `[col][row]`.
///
/// ```text
/// col 0   col 1
/// 0x01    0x08   row 0
/// 0x02    0x10   row 1
/// 0x04    0x20   row 2
/// 0x40    0x80   row 3
/// ```
const BRAILLE_BITS: [[u8; 4]; 2] = [[0x01, 0x02, 0x04, 0x40], [0x08, 0x10, 0x20, 0x80]];
const BRAILLE_BASE: u32 = 0x2800;

/// Rendering mode for [`TimeSeriesChart`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChartMode {
    /// Sub-cell Braille line connecting consecutive finite samples.
    ///
    /// Missing (`None`) or non-finite (`NaN`, `±inf`) samples break the line
    /// and leave visible gaps.
    #[default]
    Line,
    /// Filled sub-cell Braille area between each finite sample and the
    /// baseline (`0.0` clamped to the active Y-axis range).
    Area,
    /// Dual-series mirrored area around a shared centre zero axis.
    ///
    /// Even-indexed series (`0, 2, ...`) plot upward from the centre baseline
    /// and odd-indexed series (`1, 3, ...`) plot downward from it, using each
    /// finite sample's magnitude (`value.abs()`).
    Mirrored,
}

/// One data series for [`TimeSeriesChart`].
///
/// `Series` borrows its samples directly and holds no history buffer or metric
/// collector. `None` and non-finite values (`NaN`, `±inf`) are treated
/// identically as missing samples and rendered as gaps.
///
/// Each series is mapped independently across the full plot width according to
/// its own slice length. To align shorter or late-starting series onto a shared
/// timeline, pad them with leading `None` samples so all series share the same
/// length (see [`TimeSeriesChart`]).
#[derive(Clone, Debug)]
pub struct Series<'a> {
    name: Cow<'a, str>,
    samples: &'a [Option<f64>],
    color: Option<Color>,
}

impl<'a> Series<'a> {
    /// Create an unnamed series from a slice of optional samples.
    pub fn new(samples: &'a [Option<f64>]) -> Self {
        Self {
            name: Cow::Borrowed(""),
            samples,
            color: None,
        }
    }

    /// Set the series name shown in the chart legend.
    pub fn name(mut self, name: impl Into<Cow<'a, str>>) -> Self {
        self.name = name.into();
        self
    }

    /// Set an explicit foreground [`Color`] for this series, overriding the
    /// chart's [`DataPalette`].
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// The series label, or `""` when unnamed.
    pub fn label(&self) -> &str {
        &self.name
    }

    /// The borrowed sample slice.
    pub fn samples(&self) -> &'a [Option<f64>] {
        self.samples
    }

    /// The explicit series colour, if set.
    pub fn explicit_color(&self) -> Option<Color> {
        self.color
    }
}

/// A reusable, general-purpose time-series chart rendered with Unicode Braille
/// (`2 × 4` sub-cell dots per terminal cell).
///
/// Suitable for system telemetry, audio waveforms and spectra, financial
/// series (including negative values), and any ordered sequence of optional
/// measurements. Rendering is completely independent of how data is collected
/// or stored.
///
/// # Cell Aspect Ratio
///
/// Typical monospace terminal cells are roughly twice as tall as they are wide
/// (~1:2 aspect ratio). Because each Braille character divides a cell into
/// 2 columns by 4 rows, individual dots are close to square. When the chart
/// area becomes very narrow or short, optional chrome (legend, X-axis labels,
/// Y-axis labels) is progressively omitted so the plot area remains usable
/// without panicking.
///
/// # Multicolour Braille Limitation & Deterministic Overlap
///
/// A terminal cell holds only **one foreground colour** and **one background
/// colour**. When two or more series plot dots inside the same terminal cell,
/// the terminal cannot display two distinct foreground colours in that cell.
///
/// `TimeSeriesChart` resolves overlap deterministically in **painter's order**:
///
/// - Series are drawn in slice order (`0`, `1`, ..., `n - 1`).
/// - Braille dot bits within a cell are bitwise-ORed together, so no series'
///   geometry is erased by an overlapping series.
/// - The cell's foreground colour is taken from the **last series that plots
///   at least one dot in that cell** (last-series-wins).
/// - In [`ChartMode::Area`], filled regions also follow painter's order: a
///   later series's fill overwrites the foreground colour of overlapping cells
///   from earlier series while preserving their OR-ed dots. Place the larger
///   (background) series first and smaller (foreground) series after it so
///   both remain clearly visible.
/// - In [`ChartMode::Mirrored`], even-height plot areas give upper and lower
///   series disjoint cell rows so their colours never collide; on odd-height
///   plot areas, only the shared centre row can contain dots from both halves,
///   where last-series-wins applies.
///
/// # Series Length & Time Alignment
///
/// Each series is mapped across the full horizontal plot width (`0..dot_w`)
/// using its own `samples.len()` (a 1-sample series is placed at the right
/// edge). Passing series of different lengths stretches each series across the
/// full width rather than right-aligning shorter ones.
///
/// When plotting multiple series on a shared time axis where one series started
/// later, pad the shorter series with leading `None` samples so every series
/// has the same length:
///
/// ```
/// use brawl::{Series, TimeSeriesChart};
/// use bruiser::Terminal;
///
/// # fn main() -> std::io::Result<()> {
/// let total = [Some(20.0), Some(30.0), Some(40.0), Some(50.0)];
/// // Started halfway through the window: pad with leading `None` samples.
/// let late = [None, None, Some(15.0), Some(25.0)];
///
/// let chart = TimeSeriesChart::new(vec![
///     Series::new(&total).name("Total"),
///     Series::new(&late).name("Late"),
/// ]);
/// let mut terminal = Terminal::test(24, 6)?;
/// terminal.draw(|frame| frame.render_widget(chart, frame.area()))?;
/// # Ok(())
/// # }
/// ```
///
/// # Downsampling, Gaps & Out-of-Range Clipping
///
/// - When `samples.len()` exceeds the plot's horizontal dot resolution
///   (`plot.width * 2`), each dot column aggregates a contiguous bucket of
///   samples in `O(N)` time:
///   - In [`ChartMode::Line`], each bucket draws a vertical min–max envelope
///     preserving both peaks and troughs. Missing (`None` or non-finite) samples
///     at the start or end of a bucket break the connecting segment to the
///     adjacent column, and an all-missing bucket leaves a blank column. An
///     isolated missing sample strictly inside a bucket that also contains
///     finite samples does not split that single dot column.
///   - In [`ChartMode::Area`] and [`ChartMode::Mirrored`], a bucket is left
///     blank only when every sample in that bucket is missing or non-finite.
/// - When explicit [`Self::y_bounds`] are set, finite samples outside
///   `[min, max]` are clamped to the top or bottom edge of the plot area so
///   they never overflow outside the widget's bounds.
///
/// # Missing, Constant, Negative and Non-Finite Data
///
/// - `None`, `NaN`, `+∞`, and `-∞` are treated as missing readings: they never
///   affect auto-scaling, are never coerced to `0.0`, and leave gaps.
/// - Empty or all-missing datasets draw axes and chrome cleanly with an empty
///   plot area.
/// - Constant datasets (`min == max`) expand their auto-scaled Y range
///   symmetrically around the constant value so division by zero cannot occur.
/// - Very small floating-point differences (`min < max`, including spans
///   smaller than `f64::EPSILON` such as `1e-20..2e-20` or values differing
///   only in the lowest `f64` digits) are treated as distinct and auto-scaled
///   across the full plot height, with adaptive axis label precision. Pass
///   explicit [`Self::y_bounds`] when you want a fixed scale that does not
///   magnify tiny floating-point noise.
/// - Negative values are supported natively in [`ChartMode::Line`] and
///   [`ChartMode::Area`].
#[derive(Clone, Debug)]
pub struct TimeSeriesChart<'a> {
    series: Vec<Series<'a>>,
    mode: ChartMode,
    palette: DataPalette,
    y_bounds: Option<(f64, f64)>,
    y_unit: Option<Cow<'a, str>>,
    x_labels: Vec<Cow<'a, str>>,
    show_axes: bool,
    show_legend: Option<bool>,
    show_zero_line: Option<bool>,
}

impl<'a> TimeSeriesChart<'a> {
    /// Create a new chart in [`ChartMode::Line`] with [`DataPalette::TERMINAL`].
    pub fn new(series: impl Into<Vec<Series<'a>>>) -> Self {
        Self {
            series: series.into(),
            mode: ChartMode::Line,
            palette: DataPalette::TERMINAL,
            y_bounds: None,
            y_unit: None,
            x_labels: Vec::new(),
            show_axes: true,
            show_legend: None,
            show_zero_line: None,
        }
    }

    /// Select the rendering mode ([`ChartMode::Line`], [`ChartMode::Area`], or
    /// [`ChartMode::Mirrored`]).
    pub fn mode(mut self, mode: ChartMode) -> Self {
        self.mode = mode;
        self
    }

    /// Set the [`DataPalette`] used for series colours, background, axes and
    /// labels.
    pub fn palette(mut self, palette: &DataPalette) -> Self {
        self.palette = palette.clone();
        self
    }

    /// Apply a [`Theme`]'s background, border and muted styles to the chart's
    /// palette while keeping its series colours.
    pub fn theme(mut self, theme: &Theme) -> Self {
        self.palette = self.palette.with_theme(theme);
        self
    }

    /// Fix the Y-axis bounds to `[min, max]`.
    ///
    /// If either bound is non-finite or `min >= max`, the chart falls back to
    /// automatic scaling. In [`ChartMode::Mirrored`], the symmetric half-span
    /// is `min.abs().max(max.abs())`.
    pub fn y_bounds(mut self, min: f64, max: f64) -> Self {
        if min.is_finite() && max.is_finite() && min < max {
            self.y_bounds = Some((min, max));
        } else {
            self.y_bounds = None;
        }
        self
    }

    /// Append a short unit suffix to Y-axis tick labels (for example `"%"` or
    /// `"M"`).
    pub fn y_unit(mut self, unit: impl Into<Cow<'a, str>>) -> Self {
        self.y_unit = Some(unit.into());
        self
    }

    /// Provide evenly spaced X-axis labels (for example `["-60s", "-30s", "0s"]`).
    pub fn x_labels(mut self, labels: impl IntoIterator<Item = impl Into<Cow<'a, str>>>) -> Self {
        self.x_labels = labels.into_iter().map(Into::into).collect();
        self
    }

    /// Show or hide the Y-axis and X-axis chrome. Enabled by default.
    pub fn axes(mut self, show: bool) -> Self {
        self.show_axes = show;
        self
    }

    /// Show or hide the legend row. By default, the legend is shown when at
    /// least one series has a non-empty name and space permits.
    pub fn legend(mut self, show: bool) -> Self {
        self.show_legend = Some(show);
        self
    }

    /// Show or hide a subtle horizontal baseline at `0.0` when `0.0` lies
    /// strictly inside the Y-axis range (or at the centre of [`ChartMode::Mirrored`]).
    pub fn zero_line(mut self, show: bool) -> Self {
        self.show_zero_line = Some(show);
        self
    }

    fn resolve_bounds(&self) -> (f64, f64) {
        match self.mode {
            ChartMode::Mirrored => {
                if let Some((min, max)) = self.y_bounds {
                    let span = min.abs().max(max.abs());
                    if span > 0.0 && span.is_finite() {
                        return (-span, span);
                    }
                }
                let mut max_mag = 0.0_f64;
                let mut any = false;
                for s in &self.series {
                    for &sample in s.samples {
                        if let Some(v) = finite(sample) {
                            any = true;
                            let mag = v.abs();
                            if mag > max_mag {
                                max_mag = mag;
                            }
                        }
                    }
                }
                if !any || max_mag == 0.0 {
                    (-1.0, 1.0)
                } else {
                    (-max_mag, max_mag)
                }
            }
            ChartMode::Line | ChartMode::Area => {
                if let Some((min, max)) = self.y_bounds {
                    return (min, max);
                }
                let mut min_v = f64::INFINITY;
                let mut max_v = f64::NEG_INFINITY;
                for s in &self.series {
                    for &sample in s.samples {
                        if let Some(v) = finite(sample) {
                            if v < min_v {
                                min_v = v;
                            }
                            if v > max_v {
                                max_v = v;
                            }
                        }
                    }
                }
                if !min_v.is_finite() || !max_v.is_finite() {
                    return (0.0, 1.0);
                }
                if self.mode == ChartMode::Area {
                    if min_v > 0.0 {
                        min_v = 0.0;
                    } else if max_v < 0.0 {
                        max_v = 0.0;
                    }
                }
                if min_v == max_v {
                    if min_v == 0.0 {
                        (-1.0, 1.0)
                    } else {
                        let pad = (min_v.abs() * 0.1).max(f64::MIN_POSITIVE);
                        let lo = (min_v - pad).max(-f64::MAX);
                        let hi = (max_v + pad).min(f64::MAX);
                        if lo < hi {
                            (lo, hi)
                        } else if min_v > 0.0 {
                            (0.0, min_v)
                        } else {
                            (min_v, 0.0)
                        }
                    }
                } else {
                    (min_v, max_v)
                }
            }
        }
    }

    fn series_color(&self, index: usize) -> Color {
        self.series[index]
            .color
            .unwrap_or_else(|| self.palette.color(index))
    }

    fn has_legend(&self) -> bool {
        let want = self
            .show_legend
            .unwrap_or_else(|| self.series.iter().any(|s| !s.name.is_empty()));
        want && self.series.iter().any(|s| !s.name.is_empty())
    }
}

impl Widget for TimeSeriesChart<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.is_empty() {
            return;
        }
        let visible = area.intersection(buf.area());
        if visible.is_empty() {
            return;
        }

        // Paint the full visible area first so nothing older shows through.
        fill(buf, visible, " ", self.palette.background);

        let bg = self.palette.background.bg;
        let axis_style = Style {
            bg,
            ..self.palette.axis
        };
        let label_style = Style {
            bg,
            ..self.palette.label
        };

        let (y_min, y_max) = self.resolve_bounds();
        let unit = self.y_unit.as_deref().unwrap_or("");

        // Compute Y-axis labels so we know how much horizontal space they need.
        let (y_top_label, y_mid_label, y_bot_label) =
            format_axis_labels(y_min, y_max, self.mode, unit);
        let label_cols = [
            text_width(&y_top_label),
            text_width(&y_mid_label),
            text_width(&y_bot_label),
        ]
        .into_iter()
        .max()
        .unwrap_or(0);

        // Progressively allocate chrome in `area` coordinates (clipping happens
        // when writing to `buf`, so off-screen areas keep their exact shape).
        let mut remaining = area;

        // 1. Optional legend row at the top (only if at least 3 rows remain below).
        let legend_area = if self.has_legend() && remaining.height >= 4 {
            let (top, rest) = remaining.split_top(1);
            remaining = rest;
            Some(top)
        } else {
            None
        };

        // 2. Optional X-axis row at the bottom (only if at least 2 plot rows remain).
        let show_x_axis = self.show_axes && !self.x_labels.is_empty() && remaining.height >= 3;
        let x_axis_area = if show_x_axis {
            let (top, bottom) = remaining.split_top(remaining.height - 1);
            remaining = top;
            Some(bottom)
        } else {
            None
        };

        // 3. Optional Y-axis on the left (labels + 1-col border `│`), only when
        //    at least 4 columns remain for the plot itself.
        let y_axis_width = label_cols.saturating_add(1);
        let (y_axis_area, plot_area) = if self.show_axes
            && remaining.height >= 2
            && remaining.width.saturating_sub(4) >= y_axis_width
        {
            let (left, right) = remaining.split_left(y_axis_width);
            (Some(left), right)
        } else {
            (None, remaining)
        };

        if let Some(legend) = legend_area {
            self.render_legend(legend, visible, buf, label_style);
        }

        if let Some(y_axis) = y_axis_area {
            render_y_axis(
                y_axis,
                visible,
                buf,
                &y_top_label,
                &y_mid_label,
                &y_bot_label,
                axis_style,
                label_style,
            );
        }

        if let Some(x_axis) = x_axis_area {
            let x_start = plot_area.x;
            let x_width = plot_area.width;
            render_x_axis(
                Rect::new(x_start, x_axis.y, x_width, 1),
                y_axis_area.map(|y| y.right().saturating_sub(1)),
                visible,
                buf,
                &self.x_labels,
                axis_style,
                label_style,
            );
        }

        if plot_area.is_empty() {
            return;
        }

        self.render_plot(plot_area, visible, buf, y_min, y_max);
    }
}

impl TimeSeriesChart<'_> {
    fn render_legend(&self, legend: Rect, visible: Rect, buf: &mut Buffer, label_style: Style) {
        if legend.y < visible.y || legend.y >= visible.bottom() {
            return;
        }
        let mut x = legend.x;
        let right = legend.right().min(visible.right());
        let bg = self.palette.background.bg;
        for (i, series) in self.series.iter().enumerate() {
            if series.name.is_empty() {
                continue;
            }
            if x >= right {
                break;
            }
            let swatch_style = Style {
                fg: self.series_color(i),
                bg,
                ..Style::new()
            };
            if x >= visible.x {
                buf.set_string_until(x, legend.y, right, "■", swatch_style);
            }
            x = x.saturating_add(1);
            if x >= right {
                break;
            }
            if x >= visible.x {
                buf.set_string_until(x, legend.y, right, " ", label_style);
            }
            x = x.saturating_add(1);

            let name_pieces: Vec<_> = pieces(&series.name, None).collect();
            draw_clipped_pieces(
                buf,
                x,
                legend.y,
                visible.x,
                right,
                &name_pieces,
                label_style,
            );
            x = x.saturating_add(width_of(&name_pieces)).saturating_add(2);
        }
    }

    fn render_plot(&self, plot: Rect, visible: Rect, buf: &mut Buffer, y_min: f64, y_max: f64) {
        let cell_w = usize::from(plot.width);
        let cell_h = usize::from(plot.height);
        let dot_w = cell_w * 2;
        let dot_h = cell_h * 4;
        if dot_w == 0 || dot_h == 0 {
            return;
        }

        // Only store cells that intersect `visible`, keeping memory bounded to
        // the visible plot region even when `plot` is huge.
        let vis_plot = plot.intersection(visible);
        if vis_plot.is_empty() {
            return;
        }
        let vis_x0 = usize::from(vis_plot.x - plot.x);
        let vis_y0 = usize::from(vis_plot.y - plot.y);
        let vis_w = usize::from(vis_plot.width);
        let vis_h = usize::from(vis_plot.height);

        let mut grid = BrailleGrid::new(vis_x0, vis_y0, vis_w, vis_h);

        // Optional subtle zero reference line drawn before series so series
        // always take precedence in painter's order.
        let want_zero = self
            .show_zero_line
            .unwrap_or_else(|| self.mode == ChartMode::Mirrored || (y_min < 0.0 && y_max > 0.0));
        if want_zero && y_min < 0.0 && y_max > 0.0 {
            let zero_y = match self.mode {
                ChartMode::Mirrored => mirrored_zero_dot(cell_h),
                ChartMode::Line | ChartMode::Area => value_to_dot_y(0.0, y_min, y_max, dot_h),
            };
            let zero_color = self.palette.grid.fg;
            // Draw a dotted horizontal guide (every other dot column),
            // clamped to the visible dot range.
            let x_start = grid.vis_dot_x0();
            let x_end = grid.vis_dot_x1().min(dot_w);
            let mut dx = if x_start % 2 == 0 {
                x_start
            } else {
                x_start + 1
            };
            while dx < x_end {
                grid.set(dx, zero_y, zero_color);
                dx += 2;
            }
        }

        // Render series in deterministic painter's order (0..N).
        for (idx, series) in self.series.iter().enumerate() {
            let color = self.series_color(idx);
            match self.mode {
                ChartMode::Line => {
                    render_line_series(
                        &mut grid,
                        series.samples,
                        dot_w,
                        dot_h,
                        y_min,
                        y_max,
                        color,
                    );
                }
                ChartMode::Area => {
                    let baseline_v = 0.0_f64.clamp(y_min, y_max);
                    let baseline_y = value_to_dot_y(baseline_v, y_min, y_max, dot_h);
                    render_area_series(
                        &mut grid,
                        series.samples,
                        dot_w,
                        dot_h,
                        y_min,
                        y_max,
                        baseline_y,
                        color,
                    );
                }
                ChartMode::Mirrored => {
                    let upward = idx % 2 == 0;
                    render_mirrored_series(
                        &mut grid,
                        series.samples,
                        dot_w,
                        cell_h,
                        y_max,
                        upward,
                        color,
                    );
                }
            }
        }

        // Flush populated Braille cells into Bruiser's buffer.
        let bg = self.palette.background.bg;
        let mut ch_buf = [0u8; 4];
        for ry in 0..vis_h {
            let by = vis_plot.y + ry as u16;
            for rx in 0..vis_w {
                let (mask, color) = grid.cell(rx, ry);
                if mask == 0 {
                    continue;
                }
                let bx = vis_plot.x + rx as u16;
                let ch = char::from_u32(BRAILLE_BASE + u32::from(mask)).unwrap_or(' ');
                let sym = ch.encode_utf8(&mut ch_buf);
                let style = Style {
                    fg: color.unwrap_or(Color::Reset),
                    bg,
                    ..Style::new()
                };
                buf.set_string_until(bx, by, vis_plot.right(), sym, style);
            }
        }
    }
}

/// Compact Braille framebuffer covering only the visible slice of the plot.
struct BrailleGrid {
    x0: usize,
    y0: usize,
    w: usize,
    h: usize,
    masks: Vec<u8>,
    colors: Vec<Option<Color>>,
}

impl BrailleGrid {
    fn new(x0: usize, y0: usize, w: usize, h: usize) -> Self {
        let len = w.saturating_mul(h);
        Self {
            x0,
            y0,
            w,
            h,
            masks: vec![0; len],
            colors: vec![None; len],
        }
    }

    #[inline]
    fn vis_dot_x0(&self) -> usize {
        self.x0 * 2
    }

    #[inline]
    fn vis_dot_x1(&self) -> usize {
        (self.x0 + self.w) * 2
    }

    #[inline]
    fn vis_dot_y0(&self) -> usize {
        self.y0 * 4
    }

    #[inline]
    fn vis_dot_y1(&self) -> usize {
        (self.y0 + self.h) * 4
    }

    #[inline]
    fn set(&mut self, dot_x: usize, dot_y: usize, color: Color) {
        let cx = dot_x / 2;
        let cy = dot_y / 4;
        if cx < self.x0 || cy < self.y0 {
            return;
        }
        let rx = cx - self.x0;
        let ry = cy - self.y0;
        if rx >= self.w || ry >= self.h {
            return;
        }
        let idx = ry * self.w + rx;
        self.masks[idx] |= BRAILLE_BITS[dot_x % 2][dot_y % 4];
        self.colors[idx] = Some(color);
    }

    fn draw_vline(&mut self, x: usize, y0: usize, y1: usize, color: Color) {
        if x < self.vis_dot_x0() || x >= self.vis_dot_x1() || self.h == 0 {
            return;
        }
        let (lo, hi) = if y0 <= y1 { (y0, y1) } else { (y1, y0) };
        let lo = lo.max(self.vis_dot_y0());
        let hi = hi.min(self.vis_dot_y1() - 1);
        if lo > hi {
            return;
        }
        for y in lo..=hi {
            self.set(x, y, color);
        }
    }

    fn draw_segment(&mut self, x0: usize, y0: usize, x1: usize, y1: usize, color: Color) {
        if self.w == 0 || self.h == 0 {
            return;
        }
        let vx0 = self.vis_dot_x0();
        let vx1 = self.vis_dot_x1() - 1;
        let vy0 = self.vis_dot_y0();
        let vy1 = self.vis_dot_y1() - 1;
        if (x0 < vx0 && x1 < vx0)
            || (x0 > vx1 && x1 > vx1)
            || (y0 < vy0 && y1 < vy0)
            || (y0 > vy1 && y1 > vy1)
        {
            return;
        }
        if x0 == x1 {
            self.draw_vline(x0, y0, y1, color);
            return;
        }
        // Clip segment parametrically to the visible dot box so even huge
        // off-screen areas execute in O(visible) time.
        let mut t0 = 0.0_f64;
        let mut t1 = 1.0_f64;
        let dx = x1 as f64 - x0 as f64;
        let dy = y1 as f64 - y0 as f64;
        let checks = [
            (-dx, x0 as f64 - vx0 as f64),
            (dx, vx1 as f64 - x0 as f64),
            (-dy, y0 as f64 - vy0 as f64),
            (dy, vy1 as f64 - y0 as f64),
        ];
        for (p, q) in checks {
            if p == 0.0 {
                if q < 0.0 {
                    return;
                }
            } else {
                let r = q / p;
                if p < 0.0 {
                    if r > t1 {
                        return;
                    }
                    if r > t0 {
                        t0 = r;
                    }
                } else {
                    if r < t0 {
                        return;
                    }
                    if r < t1 {
                        t1 = r;
                    }
                }
            }
        }
        let cx0 = (x0 as f64 + t0 * dx).round() as isize;
        let cy0 = (y0 as f64 + t0 * dy).round() as isize;
        let cx1 = (x0 as f64 + t1 * dx).round() as isize;
        let cy1 = (y0 as f64 + t1 * dy).round() as isize;

        let mut x = cx0;
        let mut y = cy0;
        let adx = (cx1 - x).abs();
        let ady = -(cy1 - y).abs();
        let sx = if x < cx1 { 1 } else { -1 };
        let sy = if y < cy1 { 1 } else { -1 };
        let mut err = adx + ady;
        loop {
            if x >= 0 && y >= 0 {
                self.set(x as usize, y as usize, color);
            }
            if x == cx1 && y == cy1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= ady {
                err += ady;
                x += sx;
            }
            if e2 <= adx {
                err += adx;
                y += sy;
            }
        }
    }

    #[inline]
    fn cell(&self, rx: usize, ry: usize) -> (u8, Option<Color>) {
        let idx = ry * self.w + rx;
        (self.masks[idx], self.colors[idx])
    }
}

#[inline]
fn finite(sample: Option<f64>) -> Option<f64> {
    sample.filter(|v| v.is_finite())
}

#[inline]
fn normalize_ratio(v: f64, y_min: f64, y_max: f64) -> f64 {
    if !v.is_finite() || !y_min.is_finite() || !y_max.is_finite() || y_max <= y_min {
        return 0.0;
    }
    if v <= y_min {
        return 0.0;
    }
    if v >= y_max {
        return 1.0;
    }
    let span = y_max - y_min;
    if span.is_finite() && span > 0.0 {
        let diff = v - y_min;
        if diff.is_finite() {
            return (diff / span).clamp(0.0, 1.0);
        }
    }
    // Overflow-safe fallback when `y_max - y_min` or `v - y_min` overflows f64.
    let half_min = y_min * 0.5;
    let half_max = y_max * 0.5;
    let half_span = half_max - half_min;
    if half_span.is_finite() && half_span > 0.0 {
        ((v * 0.5 - half_min) / half_span).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

#[inline]
fn value_to_dot_y(v: f64, y_min: f64, y_max: f64, dot_h: usize) -> usize {
    if dot_h <= 1 {
        return 0;
    }
    let ratio = normalize_ratio(v, y_min, y_max);
    let from_bottom = (ratio * (dot_h - 1) as f64).round() as usize;
    (dot_h - 1).saturating_sub(from_bottom)
}

/// For `ChartMode::Mirrored`, return the zero-axis dot row.
///
/// When `cell_h` is even (`2k`), upper series occupy dot rows `0..(4k)` (cell
/// rows `0..k`) and lower series occupy dot rows `(4k)..(8k)` (cell rows
/// `k..2k`), so the two halves live in disjoint terminal cells and never
/// collide in colour. When `cell_h` is odd (`2k + 1`), upper series occupy
/// `0..(4k + 2)` and lower series occupy `(4k + 2)..(8k + 4)`, meeting cleanly
/// at the middle of cell row `k`.
#[inline]
fn mirrored_zero_dot(cell_h: usize) -> usize {
    if cell_h % 2 == 0 {
        (cell_h / 2) * 4
    } else {
        (cell_h / 2) * 4 + 2
    }
}

#[inline]
fn mirrored_dot_y(mag: f64, max_mag: f64, cell_h: usize, upward: bool) -> usize {
    let dot_h = cell_h * 4;
    let ratio = if max_mag > 0.0 && max_mag.is_finite() {
        (mag / max_mag).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let split = mirrored_zero_dot(cell_h);
    if upward {
        // Upper half spans `0..split` (inclusive of `split - 1` at 0.0).
        let top_span = split.saturating_sub(1);
        let offset = (ratio * top_span as f64).round() as usize;
        top_span.saturating_sub(offset)
    } else {
        // Lower half spans `split..dot_h` (inclusive of `split` at 0.0).
        let bot_span = (dot_h - 1).saturating_sub(split);
        let offset = (ratio * bot_span as f64).round() as usize;
        (split + offset).min(dot_h - 1)
    }
}

fn render_line_series(
    grid: &mut BrailleGrid,
    samples: &[Option<f64>],
    dot_w: usize,
    dot_h: usize,
    y_min: f64,
    y_max: f64,
    color: Color,
) {
    let n = samples.len();
    if n == 0 {
        return;
    }
    if n <= dot_w {
        let mut prev: Option<(usize, usize)> = None;
        for (i, &sample) in samples.iter().enumerate() {
            let Some(v) = finite(sample) else {
                prev = None;
                continue;
            };
            let x = if n == 1 {
                dot_w - 1
            } else {
                (i * (dot_w - 1)) / (n - 1)
            };
            let y = value_to_dot_y(v, y_min, y_max, dot_h);
            if let Some((px, py)) = prev {
                grid.draw_segment(px, py, x, y, color);
            } else {
                grid.set(x, y, color);
            }
            prev = Some((x, y));
        }
    } else {
        // O(N) min/max envelope downsampling per visible dot column,
        // preserving peaks, troughs, and missing-data gaps without allocating
        // proportional to N.
        let col_start = grid.vis_dot_x0();
        let col_end = grid.vis_dot_x1().min(dot_w);
        let mut prev_end: Option<(usize, usize)> = None;
        for col in col_start..col_end {
            let start = (col * n) / dot_w;
            let end = ((col + 1) * n) / dot_w;
            let mut min_v = f64::INFINITY;
            let mut max_v = f64::NEG_INFINITY;
            let mut first_v: Option<f64> = None;
            let mut last_v: Option<f64> = None;
            let mut saw_gap_before_first = false;
            let mut trailing_gap = false;

            for &sample in &samples[start..end] {
                if let Some(v) = finite(sample) {
                    if first_v.is_none() {
                        first_v = Some(v);
                    }
                    last_v = Some(v);
                    trailing_gap = false;
                    if v < min_v {
                        min_v = v;
                    }
                    if v > max_v {
                        max_v = v;
                    }
                } else {
                    if first_v.is_none() {
                        saw_gap_before_first = true;
                    }
                    trailing_gap = true;
                }
            }

            if let (Some(fv), Some(lv)) = (first_v, last_v) {
                let y_top = value_to_dot_y(max_v, y_min, y_max, dot_h);
                let y_bot = value_to_dot_y(min_v, y_min, y_max, dot_h);
                let y_first = value_to_dot_y(fv, y_min, y_max, dot_h);
                let y_last = value_to_dot_y(lv, y_min, y_max, dot_h);

                if !saw_gap_before_first {
                    if let Some((px, py)) = prev_end {
                        grid.draw_segment(px, py, col, y_first, color);
                    }
                }
                grid.draw_vline(col, y_top, y_bot, color);
                prev_end = if trailing_gap {
                    None
                } else {
                    Some((col, y_last))
                };
            } else {
                prev_end = None;
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_area_series(
    grid: &mut BrailleGrid,
    samples: &[Option<f64>],
    dot_w: usize,
    dot_h: usize,
    y_min: f64,
    y_max: f64,
    baseline_y: usize,
    color: Color,
) {
    let n = samples.len();
    if n == 0 {
        return;
    }
    if n <= dot_w {
        let mut prev: Option<(usize, usize)> = None;
        for (i, &sample) in samples.iter().enumerate() {
            let Some(v) = finite(sample) else {
                prev = None;
                continue;
            };
            let x = if n == 1 {
                dot_w - 1
            } else {
                (i * (dot_w - 1)) / (n - 1)
            };
            let y = value_to_dot_y(v, y_min, y_max, dot_h);
            if let Some((px, py)) = prev {
                if x > px {
                    let dx = (x - px) as f64;
                    let cx_start = px.max(grid.vis_dot_x0());
                    let cx_end = x.min(grid.vis_dot_x1().saturating_sub(1));
                    for cx in cx_start..=cx_end {
                        let t = (cx - px) as f64 / dx;
                        let cy = (py as f64 + t * (y as f64 - py as f64)).round() as usize;
                        grid.draw_vline(cx, cy, baseline_y, color);
                    }
                } else {
                    grid.draw_vline(x, y, baseline_y, color);
                }
            } else {
                grid.draw_vline(x, y, baseline_y, color);
            }
            prev = Some((x, y));
        }
    } else {
        let col_start = grid.vis_dot_x0();
        let col_end = grid.vis_dot_x1().min(dot_w);
        for col in col_start..col_end {
            let start = (col * n) / dot_w;
            let end = ((col + 1) * n) / dot_w;
            let mut best_pos: Option<f64> = None;
            let mut best_neg: Option<f64> = None;
            let mut any = false;
            for &sample in &samples[start..end] {
                if let Some(v) = finite(sample) {
                    any = true;
                    if v >= 0.0 {
                        best_pos = Some(best_pos.map_or(v, |b| b.max(v)));
                    } else {
                        best_neg = Some(best_neg.map_or(v, |b| b.min(v)));
                    }
                }
            }
            if !any {
                continue;
            }
            if let Some(v) = best_pos {
                let y = value_to_dot_y(v, y_min, y_max, dot_h);
                grid.draw_vline(col, y, baseline_y, color);
            }
            if let Some(v) = best_neg {
                let y = value_to_dot_y(v, y_min, y_max, dot_h);
                grid.draw_vline(col, y, baseline_y, color);
            }
        }
    }
}

fn render_mirrored_series(
    grid: &mut BrailleGrid,
    samples: &[Option<f64>],
    dot_w: usize,
    cell_h: usize,
    max_mag: f64,
    upward: bool,
    color: Color,
) {
    let n = samples.len();
    if n == 0 {
        return;
    }
    let split = mirrored_zero_dot(cell_h);
    let base_y = if upward {
        split.saturating_sub(1)
    } else {
        split.min(cell_h * 4 - 1)
    };

    if n <= dot_w {
        let mut prev: Option<(usize, usize)> = None;
        for (i, &sample) in samples.iter().enumerate() {
            let Some(v) = finite(sample) else {
                prev = None;
                continue;
            };
            let x = if n == 1 {
                dot_w - 1
            } else {
                (i * (dot_w - 1)) / (n - 1)
            };
            let y = mirrored_dot_y(v.abs(), max_mag, cell_h, upward);
            if let Some((px, py)) = prev {
                if x > px {
                    let dx = (x - px) as f64;
                    let cx_start = px.max(grid.vis_dot_x0());
                    let cx_end = x.min(grid.vis_dot_x1().saturating_sub(1));
                    for cx in cx_start..=cx_end {
                        let t = (cx - px) as f64 / dx;
                        let cy = (py as f64 + t * (y as f64 - py as f64)).round() as usize;
                        grid.draw_vline(cx, cy, base_y, color);
                    }
                } else {
                    grid.draw_vline(x, y, base_y, color);
                }
            } else {
                grid.draw_vline(x, y, base_y, color);
            }
            prev = Some((x, y));
        }
    } else {
        let col_start = grid.vis_dot_x0();
        let col_end = grid.vis_dot_x1().min(dot_w);
        for col in col_start..col_end {
            let start = (col * n) / dot_w;
            let end = ((col + 1) * n) / dot_w;
            let mut max_v: Option<f64> = None;
            for &sample in &samples[start..end] {
                if let Some(v) = finite(sample) {
                    let mag = v.abs();
                    max_v = Some(max_v.map_or(mag, |m| m.max(mag)));
                }
            }
            if let Some(mag) = max_v {
                let y = mirrored_dot_y(mag, max_mag, cell_h, upward);
                grid.draw_vline(col, y, base_y, color);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_y_axis(
    y_axis: Rect,
    visible: Rect,
    buf: &mut Buffer,
    top_label: &str,
    mid_label: &str,
    bot_label: &str,
    axis_style: Style,
    label_style: Style,
) {
    let line_x = y_axis.right().saturating_sub(1);
    let label_width = y_axis.width.saturating_sub(1);

    // Draw the vertical axis rule `│`.
    if line_x >= visible.x && line_x < visible.right() {
        let y_start = y_axis.y.max(visible.y);
        let y_end = y_axis.bottom().min(visible.bottom());
        for y in y_start..y_end {
            buf.set_string_until(line_x, y, visible.right(), "│", axis_style);
        }
    }

    let draw_tick = |buf: &mut Buffer, row: u16, label: &str| {
        if row < visible.y || row >= visible.bottom() {
            return;
        }
        let ps: Vec<_> = pieces(label, None).collect();
        let w = width_of(&ps);
        let x = y_axis.x.saturating_add(label_width.saturating_sub(w));
        let right = line_x.min(visible.right());
        draw_clipped_pieces(buf, x, row, visible.x, right, &ps, label_style);
    };

    draw_tick(buf, y_axis.y, top_label);
    if y_axis.height >= 3 {
        draw_tick(buf, y_axis.y + y_axis.height / 2, mid_label);
    }
    if y_axis.height >= 2 {
        draw_tick(buf, y_axis.bottom() - 1, bot_label);
    }
}

fn render_x_axis(
    x_area: Rect,
    corner_x: Option<u16>,
    visible: Rect,
    buf: &mut Buffer,
    labels: &[Cow<'_, str>],
    axis_style: Style,
    label_style: Style,
) {
    if x_area.y < visible.y || x_area.y >= visible.bottom() {
        return;
    }
    if let Some(cx) = corner_x {
        if cx >= visible.x && cx < visible.right() {
            buf.set_string_until(cx, x_area.y, visible.right(), "└", axis_style);
        }
    }
    let count = labels.len();
    if count == 0 || x_area.width == 0 {
        return;
    }
    let right = x_area.right().min(visible.right());
    let mut last_end = x_area.x;
    for (i, label) in labels.iter().enumerate() {
        let ps: Vec<_> = pieces(label, None).collect();
        let w = width_of(&ps);
        if w == 0 {
            continue;
        }
        let x = if count == 1 {
            x_area.x
        } else if i == count - 1 {
            x_area.right().saturating_sub(w)
        } else {
            let offset =
                (usize::from(x_area.width.saturating_sub(w)) * i) / count.saturating_sub(1);
            x_area.x.saturating_add(offset as u16)
        };
        if i > 0 && x < last_end.saturating_add(1) {
            continue;
        }
        draw_clipped_pieces(buf, x, x_area.y, visible.x, right, &ps, label_style);
        last_end = x.saturating_add(w);
    }
}

fn draw_clipped_pieces(
    buf: &mut Buffer,
    mut x: u16,
    y: u16,
    vis_left: u16,
    vis_right: u16,
    pieces: &[crate::draw::Piece<'_>],
    style: Style,
) {
    if x >= vis_left {
        draw_pieces(buf, x, y, vis_right, pieces, |_, _| style);
        return;
    }
    // Advance past pieces that lie wholly to the left of `vis_left`.
    let mut rest = pieces;
    while let [piece, tail @ ..] = rest {
        let marks = tail.iter().take_while(|next| next.width == 0).count();
        let next_x = x.saturating_add(piece.width);
        if next_x > vis_left {
            if x >= vis_left {
                draw_pieces(buf, x, y, vis_right, rest, |_, _| style);
            } else {
                // Skip a wide character that would straddle `vis_left`.
                x = next_x;
                rest = &tail[marks..];
                draw_pieces(buf, x, y, vis_right, rest, |_, _| style);
            }
            return;
        }
        x = next_x;
        rest = &tail[marks..];
    }
}

fn text_width(s: &str) -> u16 {
    width_of(&pieces(s, None).collect::<Vec<_>>())
}

/// Maximum decimal places for fixed-point labels (`1e-3 * 1e-17 = 1e-20` covers
/// full `f64` precision across `[1e-3, 1e6)`).
const MAX_FIXED_DECIMALS: usize = 20;
/// Maximum mantissa decimal places for scientific-notation labels (17
/// significant digits total, covering full `f64` precision).
const MAX_SCI_PREC: usize = 16;

fn format_axis_labels(
    y_min: f64,
    y_max: f64,
    mode: ChartMode,
    unit: &str,
) -> (String, String, String) {
    let max_abs = y_min.abs().max(y_max.abs());
    let (top, mid, bot, tick_step) = match mode {
        ChartMode::Mirrored => (
            normalize_zero(y_max),
            0.0,
            normalize_zero(y_max),
            y_max.abs(),
        ),
        ChartMode::Line | ChartMode::Area => {
            let half_min = y_min * 0.5;
            let half_max = y_max * 0.5;
            let step = (half_max - half_min).abs();
            let mid = snap_near_zero(half_min + half_max, step);
            (normalize_zero(y_max), mid, normalize_zero(y_min), step)
        }
    };

    let mid_unit = if mode == ChartMode::Mirrored {
        ""
    } else {
        unit
    };

    let use_sci = max_abs >= 1e6 || (max_abs > 0.0 && max_abs < 1e-3);
    let (top_num, mid_num, bot_num) = if use_sci {
        let mut prec = if tick_step > 0.0 && tick_step.is_finite() && max_abs > 0.0 {
            let max_exp = max_abs.log10().floor();
            let step_exp = tick_step.log10().floor();
            let exp_diff = (max_exp - step_exp).max(0.0) as usize;
            if exp_diff < 6 {
                (exp_diff + 2).min(MAX_SCI_PREC)
            } else {
                (exp_diff + 1).min(MAX_SCI_PREC)
            }
        } else {
            2
        };
        let mut top_s = format_num_sci(top, prec);
        let mut mid_s = format_num_sci(mid, prec);
        let mut bot_s = format_num_sci(bot, prec);
        while prec < MAX_SCI_PREC && ticks_collide(top, mid, bot, &top_s, &mid_s, &bot_s, mode) {
            prec += 1;
            top_s = format_num_sci(top, prec);
            mid_s = format_num_sci(mid, prec);
            bot_s = format_num_sci(bot, prec);
        }
        (top_s, mid_s, bot_s)
    } else {
        let mut decimals = if tick_step >= 1.0 {
            2
        } else if tick_step > 0.0 {
            let step_order = (-tick_step.log10()).floor().max(0.0) as usize;
            if step_order < 6 {
                (step_order + 3).min(MAX_FIXED_DECIMALS)
            } else {
                (step_order + 1).min(MAX_FIXED_DECIMALS)
            }
        } else {
            2
        };
        let mut top_s = format_num_fixed(top, decimals);
        let mut mid_s = format_num_fixed(mid, decimals);
        let mut bot_s = format_num_fixed(bot, decimals);
        while decimals < MAX_FIXED_DECIMALS
            && ticks_collide(top, mid, bot, &top_s, &mid_s, &bot_s, mode)
        {
            decimals += 1;
            top_s = format_num_fixed(top, decimals);
            mid_s = format_num_fixed(mid, decimals);
            bot_s = format_num_fixed(bot, decimals);
        }
        (top_s, mid_s, bot_s)
    };

    (
        with_unit(top_num, unit),
        with_unit(mid_num, mid_unit),
        with_unit(bot_num, unit),
    )
}

fn ticks_collide(
    top: f64,
    mid: f64,
    bot: f64,
    top_s: &str,
    mid_s: &str,
    bot_s: &str,
    mode: ChartMode,
) -> bool {
    match mode {
        ChartMode::Mirrored => top != mid && top_s == mid_s,
        ChartMode::Line | ChartMode::Area => {
            (top != mid && top_s == mid_s)
                || (mid != bot && mid_s == bot_s)
                || (top != bot && top_s == bot_s)
        }
    }
}

fn normalize_zero(v: f64) -> f64 {
    if v == 0.0 { 0.0 } else { v }
}

fn snap_near_zero(v: f64, tick_step: f64) -> f64 {
    if v == 0.0 || (tick_step > 0.0 && v.abs() < tick_step * 1e-12) {
        0.0
    } else {
        v
    }
}

fn trim_decimal_zeros(s: &str) -> &str {
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.')
    } else {
        s
    }
}

fn with_unit(num: String, unit: &str) -> String {
    if unit.is_empty() {
        num
    } else {
        format!("{num}{unit}")
    }
}

fn format_num_fixed(v: f64, decimals: usize) -> String {
    let v = normalize_zero(v);
    let raw = format!("{v:.decimals$}");
    let mut trimmed = trim_decimal_zeros(&raw);
    if trimmed == "-0" {
        trimmed = "0";
    }
    trimmed.to_owned()
}

fn format_num_sci(v: f64, prec: usize) -> String {
    let v = normalize_zero(v);
    if v == 0.0 {
        return "0".to_owned();
    }
    let raw = format!("{v:.prec$e}");
    if let Some((mantissa, exp)) = raw.split_once('e') {
        let mut m = trim_decimal_zeros(mantissa);
        if m == "-0" {
            m = "0";
        }
        if m == "0" {
            "0".to_owned()
        } else {
            format!("{m}e{exp}")
        }
    } else {
        raw
    }
}
