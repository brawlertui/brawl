# Architecture

## Who does what

- **Bruiser** owns the foundations: cells, the buffer, text width, rectangles, styles, input and the terminal itself.
- **Brawl** owns what is drawn with them: widgets, styled text and themes.
- **The application** owns its state, its layout and its keys.

If a widget needs a new foundation, it is added to Bruiser and justified there. Brawl does not keep a private copy. Two came from Phase 1: `graphemes`, which measures text exactly as the buffer draws it, and `Rect::split_top` and `Rect::split_left`.

## How a widget works

A widget is a plain value that implements `bruiser::Widget`. Build it, draw it, and it is gone. Nothing is remembered between frames.

Three rules hold for every widget:

1. **It paints its whole area.** Nothing older shows through. Layers are drawn back to front: a panel, then its content in `Panel::inner`.
2. **It is cut off, not squeezed.** If part of the area is outside the buffer, the widget is laid out at full size and the outside part is missing. That way a panel and its content always agree. A list still scrolls by the rows that show, so its selected item is never in the missing part.
3. **It never draws outside its area**, and an empty area draws nothing. The one exception is Bruiser's: covering half of a wide character blanks the other half.

## State

`ListState` belongs to the application and is lent to `List` for one draw. The application changes the selection. Drawing changes only the scroll position. Because the list borrows its state, there is no need for a second kind of widget trait.

Selecting an item that no longer exists is safe. Nothing is highlighted, and the selection is left for the application to correct.

`Paragraph` is given its scroll position. `line_count` says how many rows the text needs, so the application can stop at the end.

## Text

A `Line` is made of `Span`s. A span without a style takes the widget's, so text keeps its background. A span with a style uses all of it, background included. A selected list row uses the selected style throughout.

Characters are measured by Bruiser and drawn one at a time. Two spans that would join into a different character, such as the halves of a flag, keep the width they were measured at.

Wrapping breaks at ordinary spaces, and breaks a word only when it is wider than the area. Text without spaces, such as Japanese, breaks between any two characters. Language-specific line breaking rules are not implemented.

## Themes

A `Theme` is a struct of styles with public fields. There is no global theme and no lookup. A widget's `theme` method copies the styles it needs, and any later style call replaces them. Widgets start with `Theme::TERMINAL`, which uses the terminal's own colours.
