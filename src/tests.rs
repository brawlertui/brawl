//! Widget tests, drawn into Bruiser's own buffer.

use bruiser::{Buffer, Color, Rect, Style, Terminal, Widget};

use crate::*;

const RED: Style = Style::new().fg(Color::Red);
const BLUE: Style = Style::new().bg(Color::Blue);

/// Text that is awkward to measure, wrap or cut.
const AWKWARD: [&str; 9] = [
    "",
    " ",
    "plain words here",
    "日本語 のテキスト",
    "e\u{301}a\u{301} cafe\u{301}",
    "👩‍👩‍👧 family 🇬🇧",
    "\u{301}starts with a mark",
    "tab\there\u{7}\r\nand there",
    "averylongwordthatcannotfit",
];

fn draw(width: u16, height: u16, area: Rect, widget: impl Widget) -> Buffer {
    let mut buf = Buffer::empty(width, height);
    widget.render(area, &mut buf);
    buf
}

/// Draw over the whole buffer and return its rows as text.
fn rows(width: u16, height: u16, widget: impl Widget) -> Vec<String> {
    text(&draw(width, height, Rect::new(0, 0, width, height), widget))
}

fn text(buf: &Buffer) -> Vec<String> {
    (0..buf.height())
        .map(|y| {
            (0..buf.width())
                .map(|x| buf.get(x, y).unwrap().symbol())
                .collect()
        })
        .collect()
}

fn style(buf: &Buffer, x: u16, y: u16) -> Style {
    buf.get(x, y).unwrap().style()
}

/// Each lead cell of a wide character is followed by its other half.
fn assert_whole_characters(buf: &Buffer) {
    for y in 0..buf.height() {
        let mut x = 0;
        while x < buf.width() {
            let width = buf.get(x, y).unwrap().width();
            assert_ne!(width, 0, "stray half at {x},{y}");
            if width == 2 {
                assert!(buf.get(x + 1, y).is_some_and(|c| c.is_continuation()));
            }
            x += u16::from(width);
        }
    }
}

/// Draw one of every widget, for tests that must hold for all of them.
fn draw_each(text: &str, area: Rect, buf: &mut Buffer, mut check: impl FnMut(&Buffer)) {
    let line = || Line::new(vec![Span::new(text), Span::styled(text, RED)]);
    for alignment in [Alignment::Left, Alignment::Center, Alignment::Right] {
        Paragraph::from_lines(vec![line(), line()])
            .alignment(alignment)
            .render(area, buf);
        check(buf);
        Paragraph::new(text)
            .wrap()
            .scroll(1)
            .alignment(alignment)
            .render(area, buf);
        check(buf);
        Panel::new()
            .title(line())
            .title_alignment(alignment)
            .render(area, buf);
        check(buf);
    }
    let items = [line(), line(), line()];
    let mut state = ListState::new(Some(2));
    List::new(&items, &mut state).marker(text).render(area, buf);
    check(buf);
    Gauge::new(0.5).label(text).render(area, buf);
    check(buf);
    ProgressBar::new(0.5).render(area, buf);
    check(buf);
    let samples = [Some(1.0), None, Some(f64::NAN), Some(-2.5), Some(3.0)];
    for mode in [ChartMode::Line, ChartMode::Area, ChartMode::Mirrored] {
        TimeSeriesChart::new(vec![
            Series::new(&samples).name(text),
            Series::new(&samples)
                .name(text)
                .color(Color::Rgb(10, 200, 150)),
        ])
        .mode(mode)
        .x_labels([text, text])
        .render(area, buf);
        check(buf);
    }
}

#[test]
fn widgets_stay_inside_any_area() {
    let sizes = [0, 1, 2, 3, 7, u16::MAX];
    for content in AWKWARD {
        for x in [0, 4, 9, 10, u16::MAX] {
            for y in [0, 2, 4, u16::MAX] {
                for width in sizes {
                    for height in sizes {
                        let area = Rect::new(x, y, width, height);
                        let mut buf = Buffer::empty(10, 4);
                        buf.fill("#", Style::new());
                        draw_each(content, area, &mut buf, |buf| {
                            assert_whole_characters(buf);
                            for y in 0..4 {
                                for x in 0..10 {
                                    if !area.contains(x, y) {
                                        assert_eq!(buf.get(x, y).unwrap().symbol(), "#");
                                    }
                                }
                            }
                        });
                    }
                }
            }
        }
    }
}

#[test]
fn widgets_accept_an_empty_buffer() {
    let mut buf = Buffer::empty(0, 0);
    draw_each("text", Rect::new(0, 0, 5, 5), &mut buf, |_| {});
}

#[test]
fn widgets_replace_what_was_there() {
    let area = Rect::new(0, 0, 9, 3);
    let widgets: [fn(Rect, &mut Buffer); 6] = [
        |area, buf| Paragraph::new("a").render(area, buf),
        |area, buf| Panel::new().render(area, buf),
        |area, buf| List::new(&[], &mut ListState::default()).render(area, buf),
        |area, buf| Gauge::new(0.5).render(area, buf),
        |area, buf| ProgressBar::new(0.5).render(area, buf),
        |area, buf| {
            TimeSeriesChart::new(vec![Series::new(&[Some(1.0), Some(2.0)])]).render(area, buf)
        },
    ];
    for render in widgets {
        let mut buf = Buffer::empty(9, 3);
        for y in 0..3 {
            buf.set_string(0, y, "日日日日", BLUE);
        }
        render(area, &mut buf);
        assert!(!text(&buf).concat().contains('日'));
    }
}

#[test]
fn widgets_follow_a_resize() {
    let mut terminal = Terminal::test(12, 3).unwrap();
    for (width, height) in [(12, 3), (5, 2), (0, 0), (1, 1), (20, 4)] {
        terminal.backend_mut().resize(width, height);
        terminal
            .draw(|frame| frame.render_widget(Panel::new(), frame.area()))
            .unwrap();
        let shown = terminal.backend().buffer();
        if width > 1 && height > 1 {
            assert_eq!(shown.get(width - 1, height - 1).unwrap().symbol(), "┘");
        }
    }
}

// Text

#[test]
fn line_width_matches_what_is_drawn() {
    for content in AWKWARD {
        let line = Line::new(vec![Span::new(content), Span::new(content)]);
        let width = line.width();
        let buf = draw(
            80,
            1,
            Rect::new(0, 0, 80, 1),
            Paragraph::from_lines(vec![Line::new(vec![
                Span::styled(content, BLUE),
                Span::styled(content, BLUE),
            ])]),
        );
        let drawn = (0..80).filter(|&x| style(&buf, x, 0) == BLUE).count();
        assert_eq!(usize::from(width), drawn, "{content:?}");
    }
}

#[test]
fn characters_measured_apart_stay_apart() {
    // Joined, these would be one flag, and a heart twice as wide.
    for (a, b) in [("🇬", "🇧"), ("❤", "\u{fe0f}")] {
        let line = Line::new(vec![Span::new(a), Span::new(b), Span::new("|")]);
        let width = line.width();
        let buf = draw(
            8,
            1,
            Rect::new(0, 0, 8, 1),
            Paragraph::from_lines(vec![line]),
        );
        assert_whole_characters(&buf);
        assert_eq!(buf.get(width - 1, 0).unwrap().symbol(), "|");
        assert_eq!(buf.get(0, 0).unwrap().symbol(), a);
    }
}

#[test]
fn a_combining_mark_joins_across_spans() {
    let line = Line::new(vec![Span::new("e"), Span::new("\u{301}x")]);
    assert_eq!(
        rows(3, 1, Paragraph::from_lines(vec![line])),
        ["e\u{301}x "]
    );
}

#[test]
fn spans_inherit_or_replace_the_style() {
    let line = Line::new(vec![Span::new("a"), Span::styled("b", RED)]);
    let buf = draw(
        3,
        1,
        Rect::new(0, 0, 3, 1),
        Paragraph::from_lines(vec![line]).style(BLUE),
    );
    assert_eq!(style(&buf, 0, 0), BLUE);
    assert_eq!(style(&buf, 1, 0), RED);
    assert_eq!(style(&buf, 2, 0), BLUE);
}

// Paragraph

#[test]
fn paragraph_cuts_or_wraps_long_lines() {
    let content = "one two three\n\nfour";
    assert_eq!(
        rows(7, 4, Paragraph::new(content)),
        ["one two", "       ", "four   ", "       "]
    );
    assert_eq!(
        rows(7, 4, Paragraph::new(content).wrap()),
        ["one two", "three  ", "       ", "four   "]
    );
}

#[test]
fn wrapping_handles_spaces_long_words_and_wide_text() {
    let wrapped = |width, content: &str| {
        let count = Paragraph::new(content).wrap().line_count(width) as u16;
        rows(width, count, Paragraph::new(content).wrap())
    };
    assert_eq!(wrapped(4, "ab   cd"), ["ab  ", "cd  "]);
    assert_eq!(wrapped(4, "  ab cd"), ["  ab", "cd  "]);
    assert_eq!(wrapped(4, "abcd   "), ["abcd"]);
    assert_eq!(wrapped(4, "abcdefghi j"), ["abcd", "efgh", "i j "]);
    assert_eq!(wrapped(5, "日本語"), ["日本 ", "語   "]);
    assert_eq!(wrapped(1, "日a"), ["a"]);
    assert_eq!(wrapped(1, "日"), [" "]);
    assert_eq!(wrapped(3, "cafe\u{301}s"), ["caf", "e\u{301}s "]);
}

#[test]
fn line_count_matches_the_mode_and_width() {
    let paragraph = Paragraph::new("one two\nthree");
    assert_eq!(paragraph.line_count(3), 2);
    assert_eq!(paragraph.line_count(0), 0);
    assert_eq!(paragraph.wrap().line_count(3), 4);
    assert_eq!(Paragraph::new("").line_count(9), 0);
}

#[test]
fn paragraph_scrolls_by_rows_and_past_the_end() {
    let wrapped = || Paragraph::new("one two\nthree").wrap();
    assert_eq!(rows(5, 2, wrapped().scroll(1)), ["two  ", "three"]);
    assert_eq!(rows(5, 2, wrapped().scroll(usize::MAX)), ["     "; 2]);
    let plain = Paragraph::new("one two\nthree").scroll(1);
    assert_eq!(rows(5, 2, plain), ["three", "     "]);
}

#[test]
fn paragraph_aligns_each_row() {
    let content = String::from("ab\n日本語");
    let aligned = |alignment| Paragraph::new(content.clone()).alignment(alignment);
    assert_eq!(rows(6, 2, aligned(Alignment::Right)), ["    ab", "日本語"]);
    assert_eq!(rows(6, 2, aligned(Alignment::Center)), ["  ab  ", "日本語"]);
    // Too wide: the beginning is what shows.
    assert_eq!(rows(3, 2, aligned(Alignment::Right)), [" ab", "日 "]);
}

// Panel

#[test]
fn panel_draws_each_border() {
    let corners = |border| rows(3, 3, Panel::new().border(border));
    assert_eq!(corners(Border::Plain), ["┌─┐", "│ │", "└─┘"]);
    assert_eq!(corners(Border::Rounded), ["╭─╮", "│ │", "╰─╯"]);
    assert_eq!(corners(Border::Double), ["╔═╗", "║ ║", "╚═╝"]);
    assert_eq!(corners(Border::Thick), ["┏━┓", "┃ ┃", "┗━┛"]);
}

#[test]
fn panel_title_is_placed_and_cut_inside_the_corners() {
    let top = |width, title: &'static str, alignment| {
        let panel = Panel::new().title(title).title_alignment(alignment);
        rows(width, 2, panel).swap_remove(0)
    };
    assert_eq!(top(9, "Hi", Alignment::Left), "┌ Hi ───┐");
    assert_eq!(top(9, "Hi", Alignment::Center), "┌─ Hi ──┐");
    assert_eq!(top(9, "Hi", Alignment::Right), "┌─── Hi ┐");
    assert_eq!(top(5, "Hello", Alignment::Right), "┌ He┐");
    assert_eq!(top(5, "a日本", Alignment::Left), "┌ a─┐");
    assert_eq!(top(2, "Hi", Alignment::Left), "┌┐");
}

#[test]
fn panel_inner_is_what_the_border_leaves() {
    let area = Rect::new(2, 1, 10, 6);
    assert_eq!(Panel::new().inner(area), Rect::new(3, 2, 8, 4));
    let padded = Panel::new().padding(2, 1);
    assert_eq!(padded.inner(area), Rect::new(5, 3, 4, 2));
    assert!(padded.inner(Rect::new(0, 0, 6, 9)).is_empty());
    let huge = Panel::new().padding(u16::MAX, u16::MAX);
    assert!(huge.inner(area).is_empty());
}

#[test]
fn a_panel_cut_by_the_screen_keeps_its_shape() {
    let area = Rect::new(1, 0, 9, 5);
    let panel = Panel::new();
    let inner = panel.inner(area);
    let mut buf = draw(5, 3, area, panel);
    Paragraph::new("abcdef").render(inner, &mut buf);
    assert_eq!(text(&buf), [" ┌───", " │abc", " │   "]);
}

#[test]
fn a_panel_too_small_for_a_border_is_plain() {
    assert_eq!(rows(3, 1, Panel::new().title("x")), ["   "]);
    assert_eq!(rows(1, 2, Panel::new().title("x")), [" "; 2]);
}

// List

fn items(count: usize) -> Vec<Line<'static>> {
    (0..count).map(|i| Line::from(format!("i{i}"))).collect()
}

#[test]
fn list_marks_and_styles_the_selected_row() {
    let items = [
        Line::from(Span::styled("a", RED)),
        Line::from(Span::styled("b", RED)),
    ];
    let mut state = ListState::new(Some(1));
    let list = List::new(&items, &mut state).selected_style(BLUE);
    let buf = draw(5, 3, Rect::new(0, 0, 5, 3), list);
    assert_eq!(text(&buf), ["  a  ", "> b  ", "     "]);
    assert_eq!(style(&buf, 2, 0), RED);
    assert!((0..5).all(|x| style(&buf, x, 1) == BLUE));
    assert_eq!(style(&buf, 0, 2), Style::new());
}

#[test]
fn list_scrolls_only_as_far_as_needed() {
    let items = items(6);
    let mut state = ListState::new(Some(0));
    let show = |state: &mut ListState| {
        rows(4, 3, List::new(&items, state));
        state.offset()
    };
    assert_eq!(show(&mut state), 0);
    state.select(Some(3));
    assert_eq!(show(&mut state), 1);
    state.select(Some(2));
    assert_eq!(show(&mut state), 1);
    state.select(Some(0));
    assert_eq!(show(&mut state), 0);
    state.select(Some(5));
    assert_eq!(show(&mut state), 3);
}

#[test]
fn a_list_cut_by_the_screen_keeps_its_selection_in_view() {
    let items = items(6);
    let mut state = ListState::new(Some(5));
    let mut buf = Buffer::empty(5, 3);
    buf.fill("#", RED);
    // Ten rows tall, but only two of them are on the screen.
    let area = Rect::new(1, 1, 4, 10);
    let mut show = |state: &mut ListState| {
        List::new(&items, state).render(area, &mut buf);
        text(&buf)
    };
    assert_eq!(show(&mut state), ["#####", "#  i4", "#> i5"]);
    assert_eq!(state.offset(), 4);
    state.select(Some(2));
    assert_eq!(show(&mut state), ["#####", "#> i2", "#  i3"]);
    state.select(Some(4));
    assert_eq!(show(&mut state), ["#####", "#  i3", "#> i4"]);
}

#[test]
fn list_copes_when_its_items_change() {
    let mut state = ListState::new(Some(5));
    rows(4, 2, List::new(&items(6), &mut state));
    assert_eq!(state.offset(), 4);
    // The application's selection is left alone, even though it is out of date.
    let shown = rows(4, 2, List::new(&items(3), &mut state));
    assert_eq!(shown, ["  i1", "  i2"]);
    assert_eq!(state.selected(), Some(5));
    assert_eq!(rows(4, 2, List::new(&[], &mut state)), ["    "; 2]);
    state.select(Some(usize::MAX));
    rows(4, 2, List::new(&items(3), &mut state));
}

#[test]
fn list_selection_stops_at_both_ends() {
    let mut state = ListState::default();
    state.select_next(2);
    assert_eq!(state.selected(), Some(0));
    state.select_next(2);
    state.select_next(2);
    assert_eq!(state.selected(), Some(1));
    state.select_previous(2);
    state.select_previous(2);
    assert_eq!(state.selected(), Some(0));
    state.select(None);
    state.select_previous(2);
    assert_eq!(state.selected(), Some(1));
    state.select(Some(9));
    state.select_previous(2);
    assert_eq!(state.selected(), Some(1));
    state.select_next(0);
    assert_eq!(state.selected(), None);
}

// Gauge and progress bar

fn filled_columns(ratio: f64) -> usize {
    let buf = draw(10, 1, Rect::new(0, 0, 10, 1), Gauge::new(ratio).label(""));
    (0..10)
        .filter(|&x| style(&buf, x, 0) == Theme::TERMINAL.filled)
        .count()
}

#[test]
fn only_a_finished_gauge_looks_full() {
    assert_eq!(filled_columns(0.0), 0);
    assert_eq!(filled_columns(0.29), 3);
    assert_eq!(filled_columns(0.999), 9);
    assert_eq!(filled_columns(1.0), 10);
}

#[test]
fn odd_ratios_are_brought_into_range() {
    for ratio in [-1.0, f64::NEG_INFINITY, f64::NAN] {
        assert_eq!(filled_columns(ratio), 0);
    }
    for ratio in [1.5, f64::INFINITY] {
        assert_eq!(filled_columns(ratio), 10);
    }
}

#[test]
fn gauge_label_is_centred_and_changes_style_at_the_edge() {
    let gauge = Gauge::new(0.5).filled_style(BLUE).unfilled_style(RED);
    let buf = draw(8, 3, Rect::new(0, 0, 8, 3), gauge);
    assert_eq!(text(&buf), ["        ", "  50%   ", "        "]);
    assert_eq!(style(&buf, 3, 1), BLUE);
    assert_eq!(style(&buf, 4, 1), RED);
    assert_eq!(rows(4, 1, Gauge::new(0.29)), ["29% "]);
    assert_eq!(rows(4, 1, Gauge::new(0.999)), ["99% "]);
}

#[test]
fn progress_bar_uses_one_row() {
    assert_eq!(rows(4, 2, ProgressBar::new(0.5)), ["━━──", "    "]);
    assert_eq!(rows(4, 1, ProgressBar::new(1.0)), ["━━━━"]);
}

#[test]
fn progress_bar_clears_the_rows_below_it() {
    let mut buf = Buffer::empty(6, 4);
    buf.fill("#", RED);
    ProgressBar::new(0.5)
        .unfilled_style(BLUE)
        .render(Rect::new(1, 0, 4, 3), &mut buf);
    assert_eq!(text(&buf), ["#━━──#", "#    #", "#    #", "######"]);
    for y in 1..3 {
        assert!((1..5).all(|x| style(&buf, x, y) == BLUE));
        assert_eq!(style(&buf, 0, y), RED);
        assert_eq!(style(&buf, 5, y), RED);
    }
}

// Themes

#[test]
fn themes_reach_every_widget() {
    let theme = Theme::TOKYO_NIGHT;
    let area = Rect::new(0, 0, 6, 3);
    let panel = draw(6, 3, area, Panel::new().title("T").theme(&theme));
    assert_eq!(style(&panel, 0, 0), theme.border);
    assert_eq!(style(&panel, 2, 0), theme.title);
    assert_eq!(style(&panel, 1, 1), theme.base);
    let paragraph = draw(6, 3, area, Paragraph::new("a").theme(&theme));
    assert_eq!(style(&paragraph, 0, 0), theme.base);
    let mut state = ListState::new(Some(0));
    let items = items(2);
    let list = draw(6, 3, area, List::new(&items, &mut state).theme(&theme));
    assert_eq!(style(&list, 0, 0), theme.selected);
    assert_eq!(style(&list, 0, 1), theme.base);
    let gauge = draw(6, 3, area, Gauge::new(0.5).theme(&theme));
    assert_eq!(style(&gauge, 0, 0), theme.filled);
    assert_eq!(style(&gauge, 5, 0), theme.unfilled);
    let bar = draw(6, 3, area, ProgressBar::new(0.5).theme(&theme));
    assert_eq!(style(&bar, 0, 0), theme.accent);
    assert_eq!(style(&bar, 5, 0), theme.muted);
}

#[test]
fn text_styles_share_the_theme_background() {
    for t in [Theme::TERMINAL, Theme::TOKYO_NIGHT, Theme::CATPPUCCIN_LATTE] {
        for style in [
            t.muted, t.accent, t.border, t.title, t.success, t.warning, t.error,
        ] {
            assert_eq!(style.bg, t.base.bg);
        }
    }
}

// DataPalette and TimeSeriesChart

fn is_braille(sym: &str) -> bool {
    let mut chars = sym.chars();
    matches!(
        (chars.next(), chars.next()),
        (Some('\u{2800}'..='\u{28ff}'), None)
    )
}

fn braille_mask(sym: &str) -> u8 {
    let ch = sym.chars().next().unwrap_or(' ');
    if ('\u{2800}'..='\u{28ff}').contains(&ch) {
        (ch as u32 - 0x2800) as u8
    } else {
        0
    }
}

#[test]
fn data_palette_supports_presets_cycling_and_arbitrary_colors() {
    assert_eq!(DataPalette::default(), DataPalette::TERMINAL);
    for palette in [
        DataPalette::TERMINAL,
        DataPalette::WORKSTATION,
        DataPalette::TOKYO_NIGHT,
        DataPalette::CATPPUCCIN_LATTE,
    ] {
        assert!(!palette.colors().is_empty());
        assert_eq!(palette.color(0), palette.color(palette.colors().len()));
    }

    let custom = DataPalette::new(vec![
        Color::Rgb(12, 34, 56),
        Color::Indexed(208),
        Color::BrightMagenta,
    ]);
    assert_eq!(custom.color(0), Color::Rgb(12, 34, 56));
    assert_eq!(custom.color(1), Color::Indexed(208));
    assert_eq!(custom.color(2), Color::BrightMagenta);
    assert_eq!(custom.color(3), Color::Rgb(12, 34, 56));

    // Empty palette falls back cleanly without panicking.
    let empty = DataPalette::new(Vec::new());
    assert_eq!(empty.color(0), Color::Reset);
    assert_eq!(empty.color(99), Color::Reset);

    // Tokyo Night axis and grid use verified Night theme colours (#545c7e, #42465d).
    assert_eq!(
        DataPalette::TOKYO_NIGHT.axis.fg,
        Color::Rgb(0x54, 0x5c, 0x7e)
    );
    assert_eq!(
        DataPalette::TOKYO_NIGHT.grid.fg,
        Color::Rgb(0x42, 0x46, 0x5d)
    );

    // Adopting a theme preserves series colours while matching UI chrome.
    let themed = custom.with_theme(&Theme::TOKYO_NIGHT);
    assert_eq!(themed.color(0), Color::Rgb(12, 34, 56));
    assert_eq!(themed.background, Theme::TOKYO_NIGHT.base);
    assert_eq!(themed.axis, Theme::TOKYO_NIGHT.border);
    assert_eq!(themed.label, Theme::TOKYO_NIGHT.muted);
}

#[test]
fn chart_handles_empty_constant_negative_missing_and_non_finite_data() {
    let cases: [&[Option<f64>]; 6] = [
        &[],
        &[None, None, None],
        &[Some(f64::NAN), Some(f64::INFINITY), Some(f64::NEG_INFINITY)],
        &[Some(42.0), Some(42.0), Some(42.0), Some(42.0)],
        &[Some(0.0), Some(0.0), Some(0.0)],
        &[Some(-50.0), Some(-25.0), Some(-10.0), Some(-40.0)],
    ];
    for mode in [ChartMode::Line, ChartMode::Area, ChartMode::Mirrored] {
        for data in cases {
            let chart = TimeSeriesChart::new(vec![Series::new(data).name("S")])
                .mode(mode)
                .palette(&DataPalette::WORKSTATION)
                .x_labels(["-60s", "0s"]);
            let buf = draw(30, 8, Rect::new(0, 0, 30, 8), chart);
            assert_whole_characters(&buf);
        }
    }

    // Invalid explicit y_bounds fall back cleanly to auto-scaling.
    for (lo, hi) in [
        (10.0, 10.0),
        (20.0, 10.0),
        (f64::NAN, 10.0),
        (0.0, f64::INFINITY),
    ] {
        let data = [Some(1.0), Some(5.0), Some(3.0)];
        let chart = TimeSeriesChart::new(vec![Series::new(&data)]).y_bounds(lo, hi);
        let buf = draw(20, 6, Rect::new(0, 0, 20, 6), chart);
        assert!(
            (0..6).any(|y| (0..20).any(|x| is_braille(buf.get(x, y).unwrap().symbol()))),
            "fallback auto-scaling should still render data for bounds ({lo}, {hi})"
        );
    }
}

#[test]
fn chart_leaves_visible_gaps_for_missing_and_non_finite_samples() {
    // 10 samples over a 10-column (20-dot) plot with no axes/legend.
    let data = [
        Some(10.0),
        Some(10.0),
        Some(10.0),
        None,
        Some(f64::NAN),
        Some(f64::INFINITY),
        Some(f64::NEG_INFINITY),
        Some(10.0),
        Some(10.0),
        Some(10.0),
    ];
    for mode in [ChartMode::Line, ChartMode::Area] {
        let chart = TimeSeriesChart::new(vec![Series::new(&data)])
            .mode(mode)
            .axes(false)
            .zero_line(false)
            .y_bounds(0.0, 20.0);
        let buf = draw(10, 4, Rect::new(0, 0, 10, 4), chart);

        // Middle columns (x = 4, 5) correspond to the missing/non-finite run
        // and must have zero Braille dots in any row.
        for x in [4u16, 5u16] {
            for y in 0..4 {
                assert_eq!(
                    braille_mask(buf.get(x, y).unwrap().symbol()),
                    0,
                    "mode {mode:?} bridged missing/non-finite gap at ({x}, {y})"
                );
            }
        }
        // Left and right segments must contain Braille dots.
        assert!((0..4).any(|y| braille_mask(buf.get(0, y).unwrap().symbol()) != 0));
        assert!((0..4).any(|y| braille_mask(buf.get(9, y).unwrap().symbol()) != 0));
    }
}

#[test]
fn chart_overlap_is_deterministic_last_series_wins_and_preserves_dots() {
    let color_a = Color::Rgb(0, 229, 255);
    let color_b = Color::Rgb(255, 123, 137);
    // Series A sits at the top of row 0 (100.0); Series B sits lower in the
    // same cell row (80.0 in a 1-row, 4-dot-tall chart with bounds 0..100).
    let a = [Some(100.0), Some(100.0)];
    let b = [Some(0.0), Some(0.0)];

    // Draw A alone to capture its dot mask at (0, 0).
    let only_a = draw(
        4,
        1,
        Rect::new(0, 0, 4, 1),
        TimeSeriesChart::new(vec![Series::new(&a).color(color_a)])
            .axes(false)
            .zero_line(false)
            .y_bounds(0.0, 100.0),
    );
    let mask_a = braille_mask(only_a.get(0, 0).unwrap().symbol());
    assert_ne!(mask_a, 0);

    // Draw B alone to capture its dot mask at (0, 0).
    let only_b = draw(
        4,
        1,
        Rect::new(0, 0, 4, 1),
        TimeSeriesChart::new(vec![Series::new(&b).color(color_b)])
            .axes(false)
            .zero_line(false)
            .y_bounds(0.0, 100.0),
    );
    let mask_b = braille_mask(only_b.get(0, 0).unwrap().symbol());
    assert_ne!(mask_b, 0);
    assert_ne!(mask_a, mask_b);

    // Draw A then B: cell (0, 0) must combine both dot masks AND use B's colour.
    let both_ab = draw(
        4,
        1,
        Rect::new(0, 0, 4, 1),
        TimeSeriesChart::new(vec![
            Series::new(&a).color(color_a),
            Series::new(&b).color(color_b),
        ])
        .axes(false)
        .zero_line(false)
        .y_bounds(0.0, 100.0),
    );
    assert_eq!(
        braille_mask(both_ab.get(0, 0).unwrap().symbol()),
        mask_a | mask_b
    );
    assert_eq!(style(&both_ab, 0, 0).fg, color_b);

    // Reversing order (B then A) keeps the exact same dots, but A's colour wins.
    let both_ba = draw(
        4,
        1,
        Rect::new(0, 0, 4, 1),
        TimeSeriesChart::new(vec![
            Series::new(&b).color(color_b),
            Series::new(&a).color(color_a),
        ])
        .axes(false)
        .zero_line(false)
        .y_bounds(0.0, 100.0),
    );
    assert_eq!(
        braille_mask(both_ba.get(0, 0).unwrap().symbol()),
        mask_a | mask_b
    );
    assert_eq!(style(&both_ba, 0, 0).fg, color_a);
}

#[test]
fn mirrored_chart_separates_upper_and_lower_series_on_even_height() {
    let up_color = Color::Rgb(74, 222, 128);
    let down_color = Color::Rgb(56, 189, 248);
    let down = [Some(10.0), Some(20.0), Some(15.0), Some(20.0)];
    let up = [Some(8.0), Some(16.0), Some(12.0), Some(18.0)];

    // Height 6, no axes/legend/zero_line -> even plot height 6:
    // rows 0..3 belong strictly to series 0 (upward), rows 3..6 to series 1 (downward).
    let chart = TimeSeriesChart::new(vec![
        Series::new(&down).color(up_color),
        Series::new(&up).color(down_color),
    ])
    .mode(ChartMode::Mirrored)
    .axes(false)
    .zero_line(false);
    let buf = draw(10, 6, Rect::new(0, 0, 10, 6), chart);

    let mut upper_cells = 0;
    for y in 0..3 {
        for x in 0..10 {
            if braille_mask(buf.get(x, y).unwrap().symbol()) != 0 {
                assert_eq!(style(&buf, x, y).fg, up_color);
                upper_cells += 1;
            }
        }
    }
    let mut lower_cells = 0;
    for y in 3..6 {
        for x in 0..10 {
            if braille_mask(buf.get(x, y).unwrap().symbol()) != 0 {
                assert_eq!(style(&buf, x, y).fg, down_color);
                lower_cells += 1;
            }
        }
    }
    assert!(upper_cells > 0);
    assert!(lower_cells > 0);
}

#[test]
fn chart_handles_narrow_areas_axes_and_clipping() {
    let data = [Some(0.0), Some(50.0), Some(100.0)];
    // Progressive degradation on tiny areas: must not panic and must paint background.
    for (w, h) in [(1, 1), (2, 2), (4, 3), (8, 4), (16, 6)] {
        let chart = TimeSeriesChart::new(vec![Series::new(&data).name("CPU")])
            .mode(ChartMode::Area)
            .palette(&DataPalette::WORKSTATION)
            .y_bounds(0.0, 100.0)
            .y_unit("%")
            .x_labels(["-60s", "0s"]);
        let buf = draw(w, h, Rect::new(0, 0, w, h), chart);
        assert_whole_characters(&buf);
        for y in 0..h {
            for x in 0..w {
                assert_eq!(style(&buf, x, y).bg, DataPalette::WORKSTATION.background.bg);
            }
        }
    }

    // Full chart renders Y-axis labels, X-axis labels and legend.
    let chart = TimeSeriesChart::new(vec![Series::new(&data).name("CPU")])
        .mode(ChartMode::Area)
        .y_bounds(0.0, 100.0)
        .y_unit("%")
        .x_labels(["-60s", "0s"]);
    let screen = rows(30, 8, chart).join("\n");
    assert!(screen.contains("CPU"));
    assert!(screen.contains("100%"));
    assert!(screen.contains("0%"));
    assert!(screen.contains("-60s"));
    assert!(screen.contains("0s"));
    assert!(screen.contains('│'));
    assert!(screen.contains('└'));

    // Clipping: a chart extending beyond the buffer keeps its coordinates and
    // leaves cells outside `area` untouched.
    let mut buf = Buffer::empty(10, 5);
    buf.fill("#", RED);
    TimeSeriesChart::new(vec![Series::new(&data).name("CPU")])
        .mode(ChartMode::Line)
        .y_bounds(0.0, 100.0)
        .render(Rect::new(2, 1, 25, 10), &mut buf);
    assert_whole_characters(&buf);
    for y in 0..5 {
        for x in 0..2 {
            assert_eq!(buf.get(x, y).unwrap().symbol(), "#");
        }
    }
    for x in 0..10 {
        assert_eq!(buf.get(x, 0).unwrap().symbol(), "#");
    }
}

#[test]
fn chart_downsampling_preserves_peaks_troughs_and_gaps_on_large_datasets() {
    // 500 points into a 20-column (40-dot) plot: each bucket spans 12 or 13
    // samples (`start = col * 500 / 40`, `end = (col + 1) * 500 / 40`).
    // Place peaks and troughs strictly inside buckets (away from `start`,
    // `end - 1`, and the bucket midpoint), and also place both a peak and a
    // trough inside the same bucket so no single-sample picker can pass.
    let mut data: Vec<Option<f64>> = vec![Some(50.0); 500];

    // Bucket col = 4 covers indices 50..62 (cell x = 2).
    data[53] = Some(100.0); // Interior spike (not start=50, not mid=56, not end-1=61)

    // Bucket col = 10 covers indices 125..137 (cell x = 5): both peak and trough.
    data[128] = Some(100.0);
    data[133] = Some(0.0);

    // Explicit gap band across middle buckets (cell x = 9..=11).
    for slot in &mut data[200..300] {
        *slot = None;
    }

    // Bucket col = 34 covers indices 425..437 (cell x = 17).
    data[428] = Some(0.0); // Interior trough (not start=425, not mid=431, not end-1=436)

    let chart = TimeSeriesChart::new(vec![Series::new(&data)])
        .mode(ChartMode::Line)
        .axes(false)
        .zero_line(false)
        .y_bounds(0.0, 100.0);
    let buf = draw(20, 4, Rect::new(0, 0, 20, 4), chart);

    // Interior spike in bucket col = 4 (cell x = 2) must reach top row (y = 0).
    assert_ne!(
        braille_mask(buf.get(2, 0).unwrap().symbol()),
        0,
        "downsampling should preserve interior peak at index 53 in cell x = 2"
    );

    // Same-bucket peak + trough in bucket col = 10 (cell x = 5) must reach both
    // top row (y = 0) and bottom row (y = 3).
    assert_ne!(
        braille_mask(buf.get(5, 0).unwrap().symbol()),
        0,
        "downsampling should preserve peak in dual-extremum bucket at cell x = 5"
    );
    assert_ne!(
        braille_mask(buf.get(5, 3).unwrap().symbol()),
        0,
        "downsampling should preserve trough in dual-extremum bucket at cell x = 5"
    );

    // Middle columns (x = 9..=11) correspond to indices 225..275 (all None) -> empty.
    for x in 9..=11 {
        for y in 0..4 {
            assert_eq!(braille_mask(buf.get(x, y).unwrap().symbol()), 0);
        }
    }

    // Interior trough in bucket col = 34 (cell x = 17) must reach bottom row (y = 3).
    assert_ne!(
        braille_mask(buf.get(17, 3).unwrap().symbol()),
        0,
        "downsampling should preserve interior trough at index 428 in cell x = 17"
    );
}

fn extract_y_axis_labels(
    width: u16,
    height: u16,
    lo: f64,
    hi: f64,
    unit: &str,
) -> (String, String, String) {
    let data = [Some(lo), Some(hi)];
    let mut chart = TimeSeriesChart::new(vec![Series::new(&data)])
        .mode(ChartMode::Line)
        .y_bounds(lo, hi);
    if !unit.is_empty() {
        chart = chart.y_unit(unit);
    }
    let grid = rows(width, height, chart);
    let label_on = |row_idx: usize| -> String {
        grid[row_idx]
            .split('│')
            .next()
            .unwrap_or("")
            .trim()
            .to_owned()
    };
    (
        label_on(0),
        label_on(usize::from(height) / 2),
        label_on(usize::from(height) - 1),
    )
}

#[test]
fn chart_axis_labels_adapt_precision_to_range_and_support_scientific_notation() {
    // Ordinary integer ranges stay compact without trailing ".00".
    assert_eq!(
        extract_y_axis_labels(30, 7, 0.0, 100.0, "%"),
        ("100%".into(), "50%".into(), "0%".into())
    );
    assert_eq!(
        extract_y_axis_labels(30, 7, 0.0, 300.0, ""),
        ("300".into(), "150".into(), "0".into())
    );

    // Meaningful fractional values are preserved at medium and large fixed steps.
    assert_eq!(
        extract_y_axis_labels(30, 7, 0.0, 200.5, ""),
        ("200.5".into(), "100.25".into(), "0".into())
    );
    assert_eq!(
        extract_y_axis_labels(30, 7, 0.0, 201.0, ""),
        ("201".into(), "100.5".into(), "0".into())
    );
    assert_eq!(
        extract_y_axis_labels(30, 7, 0.0, 2.5, ""),
        ("2.5".into(), "1.25".into(), "0".into())
    );
    assert_eq!(
        extract_y_axis_labels(30, 7, 0.0, 0.25, ""),
        ("0.25".into(), "0.125".into(), "0".into())
    );

    // Tight high-magnitude fixed range: top, mid, and bottom labels stay distinct.
    assert_eq!(
        extract_y_axis_labels(30, 7, 1000.0, 1000.5, ""),
        ("1000.5".into(), "1000.25".into(), "1000".into())
    );

    // Very small differences in fixed-point ranges (beyond 6 decimals, up to f64 precision).
    for (lo, hi) in [
        (1.0, 1.0 + 1e-8),
        (1.0, 1.0 + 1e-12),
        (1.0, 1.0 + 2.0 * f64::EPSILON),
        (1000.0, 1000.0 + 1e-10),
    ] {
        let (top, mid, bot) = extract_y_axis_labels(40, 7, lo, hi, "");
        assert!(!top.is_empty() && !mid.is_empty() && !bot.is_empty());
        assert_ne!(top, mid, "top and mid collided for ({lo}, {hi}): {top}");
        assert_ne!(mid, bot, "mid and bot collided for ({lo}, {hi}): {mid}");
        assert_ne!(top, bot, "top and bot collided for ({lo}, {hi}): {top}");
    }

    // Tiny range: scientific notation instead of collapsing to 0.
    assert_eq!(
        extract_y_axis_labels(30, 7, 1e-6, 2e-6, ""),
        ("2e-6".into(), "1.5e-6".into(), "1e-6".into())
    );

    // Large range: compact scientific notation preserving fractional mantissas.
    assert_eq!(
        extract_y_axis_labels(30, 7, 0.0, 1e9, ""),
        ("1e9".into(), "5e8".into(), "0".into())
    );
    assert_eq!(
        extract_y_axis_labels(30, 7, 0.0, 2.5e6, ""),
        ("2.5e6".into(), "1.25e6".into(), "0".into())
    );

    // High-precision scientific ranges (beyond 6 sig figs, up to f64 precision).
    for (lo, hi) in [(1e9, 1e9 + 1.0), (1e9, 1e9 + 1e-5), (1e-6, 1e-6 + 1e-15)] {
        let (top, mid, bot) = extract_y_axis_labels(40, 7, lo, hi, "");
        assert!(!top.is_empty() && !mid.is_empty() && !bot.is_empty());
        assert_ne!(top, mid, "top and mid collided for ({lo:e}, {hi:e}): {top}");
        assert_ne!(mid, bot, "mid and bot collided for ({lo:e}, {hi:e}): {mid}");
        assert_ne!(top, bot, "top and bot collided for ({lo:e}, {hi:e}): {top}");
    }

    // Extreme finite range: must not overflow midpoint or labels.
    let (top, mid, bot) = extract_y_axis_labels(34, 7, -1e308, 1e308, "");
    assert_eq!(top, "1e308");
    assert_eq!(mid, "0");
    assert_eq!(bot, "-1e308");

    // Longer high-precision labels degrade gracefully on narrow windows and
    // clip cleanly without touching cells outside `area`.
    let high_prec = [Some(1e9), Some(1e9 + 5e-6), Some(1e9 + 1e-5)];
    for w in [4u16, 8, 14, 20] {
        let buf = draw(
            w,
            6,
            Rect::new(0, 0, w, 6),
            TimeSeriesChart::new(vec![Series::new(&high_prec)])
                .mode(ChartMode::Line)
                .y_bounds(1e9, 1e9 + 1e-5),
        );
        assert_whole_characters(&buf);
        assert!(
            (0..6).any(|y| (0..w).any(|x| is_braille(buf.get(x, y).unwrap().symbol()))),
            "narrow width {w} should still render plot when high-precision Y-axis is omitted"
        );
    }
    let mut clipped = Buffer::empty(14, 5);
    clipped.fill("#", RED);
    TimeSeriesChart::new(vec![Series::new(&high_prec)])
        .mode(ChartMode::Line)
        .y_bounds(1e9, 1e9 + 1e-5)
        .render(Rect::new(2, 1, 32, 7), &mut clipped);
    assert_whole_characters(&clipped);
    for y in 0..5 {
        for x in 0..2 {
            assert_eq!(clipped.get(x, y).unwrap().symbol(), "#");
        }
    }
    for x in 0..14 {
        assert_eq!(clipped.get(x, 0).unwrap().symbol(), "#");
    }

    // Mirrored labels retain unit on top/bottom and plain 0 at centre.
    let mirrored = [Some(29.5), Some(10.0)];
    let screen = rows(
        30,
        7,
        TimeSeriesChart::new(vec![Series::new(&mirrored)])
            .mode(ChartMode::Mirrored)
            .y_unit("M"),
    )
    .join("\n");
    assert!(
        screen.contains("29.5M"),
        "missing mirrored max in:\n{screen}"
    );
    assert!(screen.contains("0│"), "missing mirrored zero in:\n{screen}");
}

#[test]
fn chart_normalises_extreme_finite_values_and_tiny_nonzero_ranges() {
    // Extreme finite span (-1e308..1e308): y_max - y_min overflows f64.
    // Test strictly intermediate constant series so values never hit the
    // early `v <= y_min` / `v >= y_max` fast paths and MUST exercise the
    // overflow-safe normalisation math.
    let mid_series = [Some(0.0); 4];
    let mid_buf = draw(
        12,
        6,
        Rect::new(0, 0, 12, 6),
        TimeSeriesChart::new(vec![Series::new(&mid_series)])
            .mode(ChartMode::Line)
            .axes(false)
            .zero_line(false)
            .y_bounds(-1e308, 1e308),
    );
    // 6 rows = 24 dots; 0.0 is ratio 0.5 -> dot_y ~ 11..12 (rows 2..=3).
    assert!(
        (2..=3).any(|y| (0..12).any(|x| braille_mask(mid_buf.get(x, y).unwrap().symbol()) != 0)),
        "intermediate 0.0 in (-1e308..1e308) should plot in middle rows 2..=3"
    );
    for y in [0u16, 1, 4, 5] {
        for x in 0..12 {
            assert_eq!(
                braille_mask(mid_buf.get(x, y).unwrap().symbol()),
                0,
                "intermediate 0.0 should not collapse to row {y}"
            );
        }
    }

    // Upper-quarter intermediate value (+5e307, ratio 0.75 -> dot_y ~ 6, row 1).
    let upper_series = [Some(5e307); 4];
    let upper_buf = draw(
        12,
        6,
        Rect::new(0, 0, 12, 6),
        TimeSeriesChart::new(vec![Series::new(&upper_series)])
            .mode(ChartMode::Line)
            .axes(false)
            .zero_line(false)
            .y_bounds(-1e308, 1e308),
    );
    assert!(
        (0..12).any(|x| braille_mask(upper_buf.get(x, 1).unwrap().symbol()) != 0),
        "intermediate +5e307 in (-1e308..1e308) should plot in row 1"
    );
    for y in [0u16, 3, 4, 5] {
        for x in 0..12 {
            assert_eq!(
                braille_mask(upper_buf.get(x, y).unwrap().symbol()),
                0,
                "intermediate +5e307 should not plot in row {y}"
            );
        }
    }

    // Lower-quarter intermediate value (-5e307, ratio 0.25 -> dot_y ~ 17, row 4).
    let lower_series = [Some(-5e307); 4];
    let lower_buf = draw(
        12,
        6,
        Rect::new(0, 0, 12, 6),
        TimeSeriesChart::new(vec![Series::new(&lower_series)])
            .mode(ChartMode::Line)
            .axes(false)
            .zero_line(false)
            .y_bounds(-1e308, 1e308),
    );
    assert!(
        (0..12).any(|x| braille_mask(lower_buf.get(x, 4).unwrap().symbol()) != 0),
        "intermediate -5e307 in (-1e308..1e308) should plot in row 4"
    );
    for y in [0u16, 1, 2, 5] {
        for x in 0..12 {
            assert_eq!(
                braille_mask(lower_buf.get(x, y).unwrap().symbol()),
                0,
                "intermediate -5e307 should not plot in row {y}"
            );
        }
    }

    // Endpoints + intermediate together still span bottom to top.
    let extreme = [Some(-1e308), Some(0.0), Some(1e308)];
    let buf = draw(
        12,
        6,
        Rect::new(0, 0, 12, 6),
        TimeSeriesChart::new(vec![Series::new(&extreme)])
            .mode(ChartMode::Line)
            .axes(false)
            .zero_line(false),
    );
    assert!(
        (0..12).any(|x| braille_mask(buf.get(x, 0).unwrap().symbol()) != 0),
        "extreme max should reach top row"
    );
    assert!(
        (0..12).any(|x| braille_mask(buf.get(x, 5).unwrap().symbol()) != 0),
        "extreme min should reach bottom row"
    );

    // Tiny non-zero range (1e-20..2e-20): smaller than f64::EPSILON, but NOT
    // constant; must auto-scale across the full height.
    let tiny = [Some(1e-20), Some(1.5e-20), Some(2e-20)];
    let buf = draw(
        12,
        6,
        Rect::new(0, 0, 12, 6),
        TimeSeriesChart::new(vec![Series::new(&tiny)])
            .mode(ChartMode::Line)
            .axes(false)
            .zero_line(false),
    );
    assert!(
        (0..12).any(|x| braille_mask(buf.get(x, 0).unwrap().symbol()) != 0),
        "tiny range max should reach top row"
    );
    assert!(
        (0..12).any(|x| braille_mask(buf.get(x, 5).unwrap().symbol()) != 0),
        "tiny range min should reach bottom row"
    );

    // Constant extreme finite values must not overflow bounds to infinity.
    for constant in [f64::MAX, -f64::MAX, f64::MIN_POSITIVE, -f64::MIN_POSITIVE] {
        let data = [Some(constant), Some(constant), Some(constant)];
        let screen = rows(
            32,
            7,
            TimeSeriesChart::new(vec![Series::new(&data)]).mode(ChartMode::Line),
        )
        .join("\n");
        assert!(
            !screen.contains("inf") && !screen.contains("NaN"),
            "constant extreme {constant:e} produced non-finite label:\n{screen}"
        );
    }
}

#[test]
fn chart_background_change_stays_consistent_everywhere() {
    let custom_bg = Color::Rgb(18, 24, 38);
    let data = [Some(-10.0), Some(0.0), Some(15.0), Some(5.0)];

    // Both builder `.background(...)` and direct field mutation must keep every
    // cell's background consistent across legend, Y-axis, X-axis, and plot.
    let via_builder = DataPalette::WORKSTATION.background(Style::new().bg(custom_bg));
    let mut via_field = DataPalette::WORKSTATION;
    via_field.background = Style::new().bg(custom_bg);

    for palette in [via_builder, via_field] {
        let chart = TimeSeriesChart::new(vec![Series::new(&data).name("Signal")])
            .mode(ChartMode::Line)
            .palette(&palette)
            .y_unit("dB")
            .x_labels(["-60s", "0s"]);
        let buf = draw(30, 8, Rect::new(0, 0, 30, 8), chart);
        for y in 0..8 {
            for x in 0..30 {
                assert_eq!(
                    style(&buf, x, y).bg,
                    custom_bg,
                    "inconsistent background at ({x}, {y}) symbol {:?}",
                    buf.get(x, y).unwrap().symbol()
                );
            }
        }
    }
}

#[test]
fn chart_handles_mixed_series_lengths_and_leading_none_time_alignment() {
    // Mixed lengths render cleanly without panicking; each series stretches to
    // the full width based on its own length.
    let long = [Some(10.0), Some(40.0), Some(20.0), Some(80.0), Some(60.0)];
    let short = [Some(90.0), Some(30.0)];
    for mode in [ChartMode::Line, ChartMode::Area, ChartMode::Mirrored] {
        let buf = draw(
            20,
            6,
            Rect::new(0, 0, 20, 6),
            TimeSeriesChart::new(vec![
                Series::new(&long).name("Long"),
                Series::new(&short).name("Short"),
            ])
            .mode(mode),
        );
        assert_whole_characters(&buf);
    }

    // Time alignment via leading `None` samples: a late-starting series padded
    // with leading `None`s leaves the left half empty and aligns on the right.
    let full = [
        Some(20.0),
        Some(20.0),
        Some(20.0),
        Some(20.0),
        Some(20.0),
        Some(20.0),
        Some(20.0),
        Some(20.0),
        Some(20.0),
        Some(20.0),
    ];
    let late_aligned = [
        None,
        None,
        None,
        None,
        None,
        None,
        Some(80.0),
        Some(80.0),
        Some(80.0),
        Some(80.0),
    ];
    let color_full = Color::Rgb(0, 229, 255);
    let color_late = Color::Rgb(255, 123, 137);

    for mode in [ChartMode::Line, ChartMode::Area] {
        // Rendered alone: left columns (x = 0..5) must have zero Braille dots,
        // while right columns (x = 7..10) must be populated.
        let alone = draw(
            10,
            4,
            Rect::new(0, 0, 10, 4),
            TimeSeriesChart::new(vec![Series::new(&late_aligned).color(color_late)])
                .mode(mode)
                .axes(false)
                .zero_line(false)
                .y_bounds(0.0, 100.0),
        );
        for x in 0..5 {
            for y in 0..4 {
                assert_eq!(
                    braille_mask(alone.get(x, y).unwrap().symbol()),
                    0,
                    "mode {mode:?}: leading None region should be empty at ({x}, {y})"
                );
            }
        }
        assert!(
            (7..10).any(|x| (0..4).any(|y| braille_mask(alone.get(x, y).unwrap().symbol()) != 0)),
            "mode {mode:?}: right-aligned samples should be plotted"
        );

        // Rendered together with `full`: left side shows only `color_full`,
        // right side shows `color_late` on its top row.
        let combined = draw(
            10,
            4,
            Rect::new(0, 0, 10, 4),
            TimeSeriesChart::new(vec![
                Series::new(&full).color(color_full),
                Series::new(&late_aligned).color(color_late),
            ])
            .mode(mode)
            .axes(false)
            .zero_line(false)
            .y_bounds(0.0, 100.0),
        );
        for x in 0..5 {
            for y in 0..4 {
                if braille_mask(combined.get(x, y).unwrap().symbol()) != 0 {
                    assert_eq!(style(&combined, x, y).fg, color_full);
                }
            }
        }
        assert!(
            (7..10).any(|x| (0..2).any(|y| {
                braille_mask(combined.get(x, y).unwrap().symbol()) != 0
                    && style(&combined, x, y).fg == color_late
            })),
            "mode {mode:?}: aligned late series should appear on the right"
        );
    }
}

#[test]
fn chart_handles_excessively_long_unit_labels_without_overflow() {
    let huge_unit = "x".repeat(70_000);
    let data = [Some(10.0), Some(50.0), Some(90.0)];
    for mode in [ChartMode::Line, ChartMode::Area, ChartMode::Mirrored] {
        let chart = TimeSeriesChart::new(vec![Series::new(&data).name("CPU")])
            .mode(mode)
            .y_unit(huge_unit.as_str());
        let buf = draw(30, 8, Rect::new(0, 0, 30, 8), chart);
        assert_whole_characters(&buf);
        // Plot should still render even when the Y-axis is omitted due to width.
        assert!(
            (0..8).any(|y| (0..30).any(|x| is_braille(buf.get(x, y).unwrap().symbol()))),
            "mode {mode:?}: plot should still render with an excessively long unit label"
        );
    }
}

#[test]
fn chart_follows_terminal_resize() {
    let data = [Some(10.0), Some(40.0), Some(20.0), Some(80.0)];
    let mut terminal = Terminal::test(40, 10).unwrap();
    for (w, h) in [(40, 10), (12, 4), (3, 2), (0, 0), (1, 1), (60, 16)] {
        terminal.backend_mut().resize(w, h);
        terminal
            .draw(|frame| {
                frame.render_widget(
                    TimeSeriesChart::new(vec![Series::new(&data).name("Load")])
                        .mode(ChartMode::Area)
                        .y_bounds(0.0, 100.0)
                        .x_labels(["-60s", "0s"]),
                    frame.area(),
                );
            })
            .unwrap();
        assert_whole_characters(terminal.backend().buffer());
    }
}
