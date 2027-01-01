//! Colourful showcase of Brawl's `TimeSeriesChart` and `DataPalette`.
//!
//! Demonstrates all three chart modes (`Line`, `Area`, and `Mirrored`),
//! arbitrary application-defined colours, negative values, and missing-data
//! gaps.
//!
//! Interactive mode:
//!   `cargo run --example charts`
//!
//! Headless visual snapshot (writes ANSI text or SVG without opening a window):
//!   `cargo run --example charts -- --svg <path> [--size 120x36]`
//!
//! Release performance measurement:
//!   `cargo run --release --example charts -- --bench`

use std::env;
use std::f64::consts::PI;
use std::fs;
use std::io;
use std::time::Instant;

use brawl::{
    Alignment, Border, ChartMode, DataPalette, Line, Panel, Paragraph, Series, Span, Theme,
    TimeSeriesChart,
};
use bruiser::{Buffer, Color, Event, Frame, KeyCode, KeyEvent, Rect, Terminal, Widget};

struct Preset {
    name: &'static str,
    theme: Theme,
    palette: DataPalette,
    channel_a: Color,
    channel_b: Color,
}

fn presets() -> [Preset; 4] {
    let workstation_theme = Theme {
        base: DataPalette::WORKSTATION.background,
        muted: DataPalette::WORKSTATION.label,
        accent: DataPalette::WORKSTATION
            .background
            .fg(Color::Rgb(0, 229, 255)),
        border: DataPalette::WORKSTATION.axis,
        title: DataPalette::WORKSTATION
            .background
            .fg(Color::Rgb(226, 232, 240))
            .bold(),
        ..Theme::TOKYO_NIGHT
    };
    [
        Preset {
            name: "Workstation",
            theme: workstation_theme,
            palette: DataPalette::WORKSTATION,
            channel_a: Color::Rgb(255, 123, 137),
            channel_b: Color::Rgb(250, 204, 21),
        },
        Preset {
            name: "Tokyo Night",
            theme: Theme::TOKYO_NIGHT,
            palette: DataPalette::TOKYO_NIGHT,
            channel_a: Color::Rgb(255, 123, 137),
            channel_b: Color::Rgb(250, 204, 21),
        },
        Preset {
            name: "Catppuccin Latte",
            theme: Theme::CATPPUCCIN_LATTE,
            palette: DataPalette::CATPPUCCIN_LATTE,
            channel_a: Color::Rgb(210, 15, 57),
            channel_b: Color::Rgb(166, 95, 0),
        },
        Preset {
            name: "Terminal",
            theme: Theme::TERMINAL,
            palette: DataPalette::TERMINAL,
            channel_a: Color::Rgb(255, 123, 137),
            channel_b: Color::Rgb(250, 204, 21),
        },
    ]
}

struct DemoData {
    cpu: Vec<Option<f64>>,
    net_down: Vec<Option<f64>>,
    net_up: Vec<Option<f64>>,
    disk_read: Vec<Option<f64>>,
    disk_write: Vec<Option<f64>>,
    signal_a: Vec<Option<f64>>,
    signal_b: Vec<Option<f64>>,
}

impl DemoData {
    fn new(points: usize) -> Self {
        let mut cpu = Vec::with_capacity(points);
        let mut net_down = Vec::with_capacity(points);
        let mut net_up = Vec::with_capacity(points);
        let mut disk_read = Vec::with_capacity(points);
        let mut disk_write = Vec::with_capacity(points);
        let mut signal_a = Vec::with_capacity(points);
        let mut signal_b = Vec::with_capacity(points);

        for i in 0..points {
            let t = i as f64 / points.max(1) as f64;
            // Deterministic waveforms with an intentional missing-data gap.
            let is_gap = points >= 20 && i >= points * 42 / 100 && i < points * 48 / 100;

            let cpu_v = (48.0
                + 22.0 * (t * 6.0 * PI).sin()
                + 12.0 * (t * 17.0 * PI).cos()
                + 6.0 * (t * 31.0 * PI).sin())
            .clamp(5.0, 96.0);
            cpu.push(Some(cpu_v));

            let down = (14.0 + 10.0 * (t * 5.0 * PI).sin() + 6.0 * (t * 13.0 * PI).cos().abs())
                .clamp(0.5, 30.0);
            let up = (5.0 + 4.5 * (t * 7.0 * PI + 1.0).sin() + 3.0 * (t * 19.0 * PI).cos().abs())
                .clamp(0.2, 18.0);
            net_down.push(Some(down));
            net_up.push(Some(up));

            let read =
                (140.0 + 130.0 * (t * 9.0 * PI).sin().abs() + 90.0 * (t * 23.0 * PI).cos().abs())
                    .clamp(10.0, 480.0);
            let write = (45.0 + 55.0 * (t * 11.0 * PI + 0.5).cos().abs()).clamp(5.0, 180.0);
            disk_read.push(Some(read));
            disk_write.push(Some(write));

            if is_gap {
                signal_a.push(None);
                signal_b.push(None);
            } else {
                signal_a.push(Some(
                    18.0 * (t * 4.0 * PI).sin() + 4.0 * (t * 15.0 * PI).cos(),
                ));
                signal_b.push(Some(14.0 * (t * 4.0 * PI + 1.2).cos() - 3.0));
            }
        }

        Self {
            cpu,
            net_down,
            net_up,
            disk_read,
            disk_write,
            signal_a,
            signal_b,
        }
    }
}

struct App {
    presets: [Preset; 4],
    preset: usize,
    data: DemoData,
}

impl App {
    fn new() -> Self {
        Self {
            presets: presets(),
            preset: 0,
            data: DemoData::new(120),
        }
    }

    fn key(&mut self, key: KeyEvent) -> bool {
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => return false,
            KeyCode::Char('c') if key.modifiers.ctrl => return false,
            KeyCode::Char('p') | KeyCode::Char('t') | KeyCode::Right => {
                self.preset = (self.preset + 1) % self.presets.len();
            }
            KeyCode::Left => {
                self.preset = (self.preset + self.presets.len() - 1) % self.presets.len();
            }
            _ => {}
        }
        true
    }

    fn draw(&self, frame: &mut Frame<'_>) {
        let preset = &self.presets[self.preset];
        let theme = &preset.theme;
        let palette = &preset.palette;
        let area = frame.area();

        if area.width < 48 || area.height < 16 {
            let note = "Brawl charts showcase\nNeeds at least 48x16 cells. Press q to quit.";
            frame.render_widget(Paragraph::new(note).wrap().theme(theme), area);
            return;
        }

        let (header, rest) = area.split_top(1);
        let (body, footer) = rest.split_top(rest.height - 1);
        let (top_row, bot_row) = body.split_top(body.height / 2);
        let (top_left, top_right) = top_row.split_left(top_row.width / 2);
        let (bot_left, bot_right) = bot_row.split_left(bot_row.width / 2);

        // Header
        let (title_area, palette_area) = header.split_left(header.width / 2);
        frame.render_widget(
            Paragraph::from_lines(vec![
                Span::styled(" BRAWL CHARTS SHOWCASE", theme.title).into(),
            ])
            .theme(theme),
            title_area,
        );
        frame.render_widget(
            Paragraph::new(format!("Palette: {} ", preset.name))
                .style(theme.muted)
                .alignment(Alignment::Right),
            palette_area,
        );

        // 1. Area mode: single-series CPU load (0–100%)
        let inner = draw_panel(frame, top_left, "Area — CPU Utilisation", theme);
        let cpu_chart = TimeSeriesChart::new(vec![Series::new(&self.data.cpu).name("Total CPU")])
            .mode(ChartMode::Area)
            .palette(palette)
            .y_bounds(0.0, 100.0)
            .y_unit("%")
            .x_labels(["-60s", "-40s", "-20s", "0s"]);
        frame.render_widget(cpu_chart, inner);

        // 2. Line mode: dual-series bipolar signal with missing-data gap & custom RGB colour
        let inner = draw_panel(frame, top_right, "Line — Bipolar Signal (with gap)", theme);
        let line_chart = TimeSeriesChart::new(vec![
            Series::new(&self.data.signal_a)
                .name("Channel A")
                .color(preset.channel_a),
            Series::new(&self.data.signal_b)
                .name("Channel B")
                .color(preset.channel_b),
        ])
        .mode(ChartMode::Line)
        .palette(palette)
        .y_unit("dB")
        .x_labels(["-60s", "-30s", "0s"]);
        frame.render_widget(line_chart, inner);

        // 3. Mirrored mode: Network Down (upward) & Up (downward)
        let inner = draw_panel(frame, bot_left, "Mirrored — Network Throughput", theme);
        let net_chart = TimeSeriesChart::new(vec![
            Series::new(&self.data.net_down)
                .name("↓ Down")
                .color(palette.color(2)),
            Series::new(&self.data.net_up)
                .name("↑ Up")
                .color(palette.color(5)),
        ])
        .mode(ChartMode::Mirrored)
        .palette(palette)
        .y_unit("M")
        .x_labels(["-60s", "-40s", "-20s", "0s"]);
        frame.render_widget(net_chart, inner);

        // 4. Multi-series Area mode: Disk Read & Write
        let inner = draw_panel(frame, bot_right, "Area — Disk Read / Write", theme);
        let disk_chart = TimeSeriesChart::new(vec![
            Series::new(&self.data.disk_read)
                .name("Read")
                .color(palette.color(6)),
            Series::new(&self.data.disk_write)
                .name("Write")
                .color(palette.color(3)),
        ])
        .mode(ChartMode::Area)
        .palette(palette)
        .y_bounds(0.0, 512.0)
        .y_unit("M")
        .x_labels(["-60s", "-30s", "0s"]);
        frame.render_widget(disk_chart, inner);

        // Footer
        let key = |k: &'static str| Span::styled(k, theme.accent);
        let hints = Line::new(vec![
            key(" [p/t]"),
            Span::new(" Palette  "),
            key("[←/→]"),
            Span::new(" Cycle  "),
            key("[q]"),
            Span::new(" Quit"),
        ]);
        frame.render_widget(
            Paragraph::from_lines(vec![hints]).style(theme.muted),
            footer,
        );
    }
}

fn draw_panel(frame: &mut Frame<'_>, area: Rect, title: &str, theme: &Theme) -> Rect {
    let panel = Panel::new()
        .title(title)
        .border(Border::Rounded)
        .theme(theme);
    let inner = panel.inner(area);
    frame.render_widget(panel, area);
    inner
}

fn parse_size(s: &str) -> Option<(u16, u16)> {
    let (w, h) = s.split_once('x')?;
    Some((w.parse().ok()?, h.parse().ok()?))
}

fn color_to_hex(color: Color, fallback: &str) -> String {
    match color {
        Color::Rgb(r, g, b) => format!("#{r:02x}{g:02x}{b:02x}"),
        Color::Black => "#000000".into(),
        Color::Red => "#e06c75".into(),
        Color::Green => "#98c379".into(),
        Color::Yellow => "#e5c07b".into(),
        Color::Blue => "#61afef".into(),
        Color::Magenta => "#c678dd".into(),
        Color::Cyan => "#56b6c2".into(),
        Color::White => "#dcdfe4".into(),
        Color::BrightBlack => "#5c6370".into(),
        Color::BrightRed => "#ff7b89".into(),
        Color::BrightGreen => "#4ade80".into(),
        Color::BrightYellow => "#facc15".into(),
        Color::BrightBlue => "#38bdf8".into(),
        Color::BrightMagenta => "#f472b6".into(),
        Color::BrightCyan => "#00e5ff".into(),
        Color::BrightWhite => "#ffffff".into(),
        _ => fallback.into(),
    }
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Render a Bruiser `Buffer` to a standalone SVG snapshot without opening a
/// window or touching the desktop.
fn buffer_to_svg(buf: &Buffer, default_bg: &str, default_fg: &str) -> String {
    let cell_w = 9usize;
    let cell_h = 18usize;
    let width = usize::from(buf.width()) * cell_w;
    let height = usize::from(buf.height()) * cell_h;

    let mut out = String::with_capacity(width * height / 4);
    out.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\">\n"
    ));
    out.push_str(&format!(
        "<rect width=\"100%\" height=\"100%\" fill=\"{default_bg}\"/>\n"
    ));
    out.push_str(
        "<g font-family=\"JetBrains Mono, DejaVu Sans Mono, monospace\" font-size=\"14\">\n",
    );

    for y in 0..buf.height() {
        let py = usize::from(y) * cell_h;
        for x in 0..buf.width() {
            let Some(cell) = buf.get(x, y) else {
                continue;
            };
            if cell.is_continuation() {
                continue;
            }
            let px = usize::from(x) * cell_w;
            let style = cell.style();
            if style.bg != Color::Reset {
                let hex = color_to_hex(style.bg, default_bg);
                if hex != default_bg {
                    out.push_str(&format!(
                        "<rect x=\"{px}\" y=\"{py}\" width=\"{cell_w}\" height=\"{cell_h}\" fill=\"{hex}\"/>\n"
                    ));
                }
            }
            let sym = cell.symbol();
            if sym != " " && !sym.is_empty() {
                let fg = color_to_hex(style.fg, default_fg);
                let weight = if style.bold {
                    " font-weight=\"bold\""
                } else {
                    ""
                };
                let ty = py + 14;
                out.push_str(&format!(
                    "<text x=\"{px}\" y=\"{ty}\" fill=\"{fg}\"{weight}>{}</text>\n",
                    escape_xml(sym)
                ));
            }
        }
    }

    out.push_str("</g>\n</svg>\n");
    out
}

fn run_bench() {
    let cases: [(&str, usize, u16, u16, ChartMode, usize); 6] = [
        (
            "realistic_line_60pts_1s_80x12",
            60,
            80,
            12,
            ChartMode::Line,
            1,
        ),
        (
            "realistic_area_120pts_2s_80x12",
            120,
            80,
            12,
            ChartMode::Area,
            2,
        ),
        (
            "realistic_mirrored_120pts_2s_80x12",
            120,
            80,
            12,
            ChartMode::Mirrored,
            2,
        ),
        (
            "dense_line_10k_3s_120x30",
            10_000,
            120,
            30,
            ChartMode::Line,
            3,
        ),
        (
            "large_area_100k_2s_200x50",
            100_000,
            200,
            50,
            ChartMode::Area,
            2,
        ),
        (
            "large_mirrored_100k_2s_200x50",
            100_000,
            200,
            50,
            ChartMode::Mirrored,
            2,
        ),
    ];

    let runs = 5usize;
    let iterations = 200u32;
    println!(
        "Brawl TimeSeriesChart benchmark (median of {runs} runs × {iterations} iterations per case):"
    );
    for (name, points, w, h, mode, series_count) in cases {
        let data: Vec<Vec<Option<f64>>> = (0..series_count)
            .map(|s| {
                (0..points)
                    .map(|i| {
                        if i % 97 == 50 {
                            None
                        } else {
                            let t = i as f64 / points as f64;
                            Some(50.0 + 40.0 * (t * (5.0 + s as f64) * PI).sin())
                        }
                    })
                    .collect()
            })
            .collect();
        let mut buf = Buffer::empty(w, h);
        let area = Rect::new(0, 0, w, h);

        // Warm-up
        let make_chart = || {
            let s: Vec<Series<'_>> = data
                .iter()
                .enumerate()
                .map(|(i, d)| Series::new(d).name(format!("S{i}")))
                .collect();
            TimeSeriesChart::new(s)
                .mode(mode)
                .palette(&DataPalette::WORKSTATION)
                .x_labels(["-60s", "-30s", "0s"])
        };
        make_chart().render(area, &mut buf);

        let mut samples = Vec::with_capacity(runs);
        for _ in 0..runs {
            let start = Instant::now();
            for _ in 0..iterations {
                make_chart().render(area, &mut buf);
            }
            let elapsed = start.elapsed();
            samples.push(elapsed.as_secs_f64() * 1_000_000.0 / f64::from(iterations));
        }
        samples.sort_by(|a, b| a.total_cmp(b));
        let median = samples[runs / 2];
        let min = samples[0];
        let max = samples[runs - 1];
        println!("  {name:<36} {median:>8.1} µs/frame  (min {min:.1}, max {max:.1})");
    }
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.iter().any(|a| a == "--bench") {
        run_bench();
        return Ok(());
    }
    if let Some(pos) = args.iter().position(|a| a == "--svg") {
        let path = args
            .get(pos + 1)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "missing --svg path"))?;
        let (w, h) = args
            .iter()
            .position(|a| a == "--size")
            .and_then(|p| args.get(p + 1))
            .and_then(|s| parse_size(s))
            .unwrap_or((120, 36));
        let preset_idx = args
            .iter()
            .position(|a| a == "--preset")
            .and_then(|p| args.get(p + 1))
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(0);
        let mut app = App::new();
        app.preset = preset_idx % app.presets.len();
        let mut terminal = Terminal::test(w, h)?;
        terminal.draw(|frame| app.draw(frame))?;
        let bg = color_to_hex(app.presets[app.preset].palette.background.bg, "#0b0e14");
        let fg = color_to_hex(app.presets[app.preset].palette.background.fg, "#e2e8f0");
        let svg = buffer_to_svg(terminal.backend().buffer(), &bg, &fg);
        fs::write(path, svg)?;
        return Ok(());
    }

    bruiser::run(|terminal| {
        let mut app = App::new();
        loop {
            terminal.draw(|frame| app.draw(frame))?;
            if let Event::Key(key) = terminal.read_event()? {
                if !app.key(key) {
                    return Ok(());
                }
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_cleanly_at_every_size_and_preset() {
        let mut app = App::new();
        for preset in 0..app.presets.len() {
            app.preset = preset;
            for (w, h) in [(0, 0), (1, 1), (20, 8), (48, 16), (80, 24), (120, 36)] {
                let mut terminal = Terminal::test(w, h).unwrap();
                terminal.draw(|frame| app.draw(frame)).unwrap();
            }
        }
    }

    #[test]
    fn svg_snapshot_is_valid_and_non_empty() {
        let app = App::new();
        let mut terminal = Terminal::test(100, 30).unwrap();
        terminal.draw(|frame| app.draw(frame)).unwrap();
        let buf = terminal.backend().buffer();
        let text: String = (0..buf.height())
            .flat_map(|y| (0..buf.width()).map(move |x| buf.get(x, y).unwrap().symbol()))
            .collect();
        assert!(text.contains("BRAWL CHARTS SHOWCASE"));
        let svg = buffer_to_svg(buf, "#0b0e14", "#e2e8f0");
        assert!(svg.starts_with("<svg "));
        assert!(svg.ends_with("</svg>\n"));
        assert!(svg.contains("<text "));
        assert!(svg.chars().any(|c| ('\u{2801}'..='\u{28ff}').contains(&c)));
    }
}
