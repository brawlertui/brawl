//! Every Brawl widget on one screen.
//!
//! The application owns all the state here. Brawl only draws it.

use std::io;

use brawl::{Alignment, Border, Gauge, Line, List, ListState, Panel, Paragraph, ProgressBar};
use brawl::{Span, Theme};
use bruiser::{Event, Frame, KeyCode, KeyEvent, Rect};

const THEMES: [(&str, Theme); 3] = [
    ("Terminal", Theme::TERMINAL),
    ("Tokyo Night", Theme::TOKYO_NIGHT),
    ("Catppuccin Latte", Theme::CATPPUCCIN_LATTE),
];

const BORDERS: [Border; 4] = [
    Border::Rounded,
    Border::Plain,
    Border::Double,
    Border::Thick,
];

const TOPICS: [(&str, &str); 7] = [
    (
        "Panels",
        "A panel is a border, a title and some padding.\n\nDraw the panel first, then draw \
         anything you like in the space it leaves. Press b to change the border.",
    ),
    (
        "Paragraphs",
        "A paragraph wraps at spaces, and breaks a word only when it is wider than the whole \
         area.\n\nIt can also be scrolled. Try PageDown and PageUp in a small window. The \
         application asks how many rows the text needs, so it knows where to stop.\n\n    \
         Spaces at the start of a line are kept, so simple indents work.",
    ),
    (
        "Lists",
        "The list on the left scrolls to keep the selected item in view.\n\nThe selection \
         belongs to the application. Brawl never reads the keyboard.",
    ),
    (
        "Gauges",
        "A gauge fills a block and puts a label in the middle. A progress bar takes one row.\
         \n\nPress Left and Right to change them. Neither looks full until it is.",
    ),
    (
        "Themes",
        "A theme is a plain set of styles. Press t for the next one.\n\nThe first uses the \
         terminal's own colours. Widgets work without a theme too.",
    ),
    (
        "日本語",
        "漢字やかなは二桁の幅を使います。折り返しても文字が半分に切れることはありません。\
         \n\nWide characters are never cut in half. Accents stay on their letters: \
         cafe\u{301}, nai\u{308}ve.",
    ),
    (
        "Small windows",
        "Make this window smaller. Everything is measured again on each draw.",
    ),
];

struct Showcase {
    topics: ListState,
    scroll: usize,
    /// The furthest the text can scroll, from the last draw.
    scroll_end: usize,
    /// How much is done, from 0 to 100.
    percent: u8,
    theme: usize,
    border: usize,
}

fn main() -> io::Result<()> {
    bruiser::run(|terminal| {
        let mut showcase = Showcase::new();
        loop {
            terminal.draw(|frame| showcase.draw(frame))?;
            if let Event::Key(key) = terminal.read_event()? {
                if !showcase.key(key) {
                    return Ok(());
                }
            }
        }
    })
}

impl Showcase {
    fn new() -> Self {
        Self {
            topics: ListState::new(Some(0)),
            scroll: 0,
            scroll_end: 0,
            percent: 40,
            theme: 0,
            border: 0,
        }
    }

    /// Returns false when it is time to leave.
    fn key(&mut self, key: KeyEvent) -> bool {
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => return false,
            KeyCode::Char('c') if key.modifiers.ctrl => return false,
            KeyCode::Up => {
                self.topics.select_previous(TOPICS.len());
                self.scroll = 0;
            }
            KeyCode::Down => {
                self.topics.select_next(TOPICS.len());
                self.scroll = 0;
            }
            KeyCode::PageUp => self.scroll = self.scroll.saturating_sub(1),
            KeyCode::PageDown => self.scroll = (self.scroll + 1).min(self.scroll_end),
            KeyCode::Left => self.percent = self.percent.saturating_sub(5),
            KeyCode::Right => self.percent = (self.percent + 5).min(100),
            KeyCode::Char('t') => self.theme = (self.theme + 1) % THEMES.len(),
            KeyCode::Char('b') => self.border = (self.border + 1) % BORDERS.len(),
            _ => {}
        }
        true
    }

    fn draw(&mut self, frame: &mut Frame<'_>) {
        let (theme_name, theme) = THEMES[self.theme];
        let area = frame.area();
        if area.width < 44 || area.height < 14 {
            let note = "Brawl showcase\nThis needs 44 columns and 14 rows. Press q to leave.";
            frame.render_widget(Paragraph::new(note).wrap().theme(&theme), area);
            return;
        }

        let (header, rest) = area.split_top(1);
        let (body, footer) = rest.split_top(rest.height - 2);
        let (left, right) = body.split_left(20);
        let (reading, progress) = right.split_top(right.height - 5);

        let (name, version) = header.split_left(header.width / 2);
        frame.render_widget(
            Paragraph::from_lines(vec![Span::styled(" Brawl showcase", theme.title).into()])
                .theme(&theme),
            name,
        );
        frame.render_widget(
            Paragraph::new(format!("{theme_name} "))
                .style(theme.muted)
                .alignment(Alignment::Right),
            version,
        );

        let inner = self.panel(frame, left, "Topics", theme);
        let names: Vec<Line> = TOPICS.iter().map(|(name, _)| Line::from(*name)).collect();
        frame.render_widget(List::new(&names, &mut self.topics).theme(&theme), inner);

        let (title, text) = TOPICS[self.topics.selected().unwrap_or(0)];
        let inner = self.panel(frame, reading, title, theme);
        let paragraph = Paragraph::new(text).wrap().theme(&theme);
        let rows = paragraph.line_count(inner.width);
        self.scroll_end = rows.saturating_sub(usize::from(inner.height));
        // A bigger window may have brought the end closer.
        self.scroll = self.scroll.min(self.scroll_end);
        frame.render_widget(paragraph.scroll(self.scroll), inner);

        let inner = self.panel(frame, progress, "Progress", theme);
        self.progress(frame, inner, theme);

        let key = |key: &'static str| Span::styled(key, theme.accent);
        let hints = vec![
            Line::new(vec![
                key(" Up/Down"),
                Span::new(" topic  "),
                key("PgUp/PgDn"),
                Span::new(" scroll"),
            ]),
            Line::new(vec![
                key(" Left/Right"),
                Span::new(" progress  "),
                key("t"),
                Span::new(" theme  "),
                key("b"),
                Span::new(" border  "),
                key("q"),
                Span::new(" quit"),
            ]),
        ];
        frame.render_widget(Paragraph::from_lines(hints).style(theme.muted), footer);
    }

    /// Draw a panel and return the space inside it.
    fn panel(&self, frame: &mut Frame<'_>, area: Rect, title: &str, theme: Theme) -> Rect {
        let panel = Panel::new()
            .title(title)
            .border(BORDERS[self.border])
            .padding(1, 0)
            .theme(&theme);
        let inner = panel.inner(area);
        frame.render_widget(panel, area);
        inner
    }

    fn progress(&self, frame: &mut Frame<'_>, area: Rect, theme: Theme) {
        let ratio = f64::from(self.percent) / 100.0;
        let (gauge, rest) = area.split_top(1);
        let (bar, status) = rest.split_top(1);
        frame.render_widget(Gauge::new(ratio).theme(&theme), gauge);
        frame.render_widget(ProgressBar::new(ratio).theme(&theme), bar);
        let word = match self.percent {
            0 => Span::styled("Not started", theme.error),
            100 => Span::styled("Finished", theme.success),
            _ => Span::styled("Working", theme.warning),
        };
        let line = Line::new(vec![Span::new("Status: "), word]);
        frame.render_widget(Paragraph::from_lines(vec![line]).theme(&theme), status);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bruiser::Terminal;

    fn screen(showcase: &mut Showcase, width: u16, height: u16) -> String {
        let mut terminal = Terminal::test(width, height).unwrap();
        terminal.draw(|frame| showcase.draw(frame)).unwrap();
        let buf = terminal.backend().buffer();
        let row = |y| (0..width).map(move |x| buf.get(x, y).unwrap().symbol());
        (0..height)
            .map(|y| row(y).collect::<String>() + "\n")
            .collect()
    }

    #[test]
    fn draws_at_every_size() {
        for width in (0..90).step_by(3) {
            for height in 0..30 {
                screen(&mut Showcase::new(), width, height);
            }
        }
    }

    #[test]
    fn keys_change_the_screen() {
        let mut showcase = Showcase::new();
        let mut press = |code| {
            assert!(showcase.key(KeyEvent::new(code)));
            screen(&mut showcase, 64, 18)
        };
        assert!(press(KeyCode::Down).contains("> Paragraphs"));
        assert!(press(KeyCode::Right).contains("45%"));
        assert!(press(KeyCode::Char('t')).contains("Tokyo Night"));
        assert!(press(KeyCode::Char('b')).contains("┌ Topics"));
        assert!(!showcase.key(KeyEvent::new(KeyCode::Esc)));
    }

    #[test]
    fn scrolling_stops_at_the_end() {
        let mut showcase = Showcase::new();
        showcase.topics.select(Some(1));
        for _ in 0..50 {
            screen(&mut showcase, 44, 14);
            showcase.key(KeyEvent::new(KeyCode::PageDown));
        }
        assert_eq!(showcase.scroll, showcase.scroll_end);
        assert!(screen(&mut showcase, 44, 14).contains("work."));
        screen(&mut showcase, 200, 60);
        assert_eq!(showcase.scroll, 0);
    }
}
