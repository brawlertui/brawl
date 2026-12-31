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
    let widgets: [fn(Rect, &mut Buffer); 5] = [
        |area, buf| Paragraph::new("a").render(area, buf),
        |area, buf| Panel::new().render(area, buf),
        |area, buf| List::new(&[], &mut ListState::default()).render(area, buf),
        |area, buf| Gauge::new(0.5).render(area, buf),
        |area, buf| ProgressBar::new(0.5).render(area, buf),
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
