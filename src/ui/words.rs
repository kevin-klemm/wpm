//! The text being typed, with per-letter colouring and the caret.

use std::ops::Range;

use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};

use super::theme;
use crate::core::word::Word;

/// Lines of text on screen.
pub const VISIBLE_LINES: usize = 3;

/// The line, counting from 0 at the top, that the caret is kept above. When
/// the caret reaches it the top line scrolls away, so the active line stays
/// put, the way monkeytype scrolls.
pub const SCROLL_LINE: usize = 2;

/// Words laid out past the caret; comfortably more than fits on screen.
pub const LOOKAHEAD_WORDS: usize = 60;

/// How one word is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WordState {
    /// Committed and correct.
    Typed,
    /// Committed with a mistake left in it.
    Error,
    /// Being typed.
    Active,
    /// Not reached yet.
    Pending,
}

/// The cells a word occupies: its target, or what was typed if longer. In
/// free typing there is no target, so only what was typed.
pub fn word_width(word: &Word, freeform: bool) -> usize {
    if freeform {
        word.typed().len()
    } else {
        word.target().len().max(word.typed().len())
    }
}

/// Splits `words[first..end]` into lines no wider than `width`, with one
/// space between words. A word wider than a line gets a line to itself.
/// Returns the range of word indices on each line.
pub fn layout(
    words: &[Word],
    first: usize,
    end: usize,
    width: usize,
    freeform: bool,
) -> Vec<Range<usize>> {
    let mut lines = Vec::new();
    let mut start = first;
    let mut used = 0;
    for (i, word) in words.iter().enumerate().take(end).skip(first) {
        let w = word_width(word, freeform);
        if i > start && used + 1 + w > width {
            lines.push(start..i);
            start = i;
            used = w;
        } else if i == start {
            used = w;
        } else {
            used += 1 + w;
        }
    }
    if start < end {
        lines.push(start..end);
    }
    lines
}

/// Draws the words and remembers which word is at the top of the view.
#[derive(Debug, Default)]
pub struct WordsView {
    first: usize,
}

impl WordsView {
    /// Forgets the scroll position, for a new test.
    pub fn reset(&mut self) {
        self.first = 0;
    }

    /// The word at the top of the view.
    pub fn first(&self) -> usize {
        self.first
    }

    /// Scrolls so the active word sits above [`SCROLL_LINE`], and returns
    /// the layout from the top of the view.
    pub fn scroll(
        &mut self,
        words: &[Word],
        index: usize,
        width: usize,
        freeform: bool,
    ) -> Vec<Range<usize>> {
        // Backspacing into a line that has scrolled away: start from it.
        self.first = self.first.min(index);
        loop {
            let end = (index + LOOKAHEAD_WORDS).min(words.len());
            let lines = layout(words, self.first, end, width, freeform);
            let active = lines.iter().position(|r| r.contains(&index)).unwrap_or(0);
            if active < SCROLL_LINE {
                return lines;
            }
            self.first = lines[1].start;
        }
    }

    /// Draws up to [`VISIBLE_LINES`] lines into `area` and returns where the
    /// caret goes.
    pub fn render(
        &mut self,
        words: &[Word],
        index: usize,
        freeform: bool,
        area: Rect,
        buf: &mut Buffer,
    ) -> Option<Position> {
        let lines = self.scroll(words, index, usize::from(area.width), freeform);
        // Row and column of the caret, relative to the area's left edge.
        let mut caret: Option<(u16, usize)> = None;
        for (row, range) in lines.iter().take(VISIBLE_LINES).enumerate() {
            let y = area.y + row as u16;
            if y >= area.bottom() {
                break;
            }
            let mut spans = Vec::new();
            let mut x = 0usize;
            for i in range.clone() {
                let word = &words[i];
                if i > range.start {
                    spans.push(Span::raw(" "));
                    x += 1;
                }
                if i == index {
                    caret = Some((y, x + word.typed().len()));
                }
                spans.extend(word_spans(word, state_of(word, i, index), freeform));
                x += word_width(word, freeform);
            }
            buf.set_line(area.x, y, &Line::from(spans), area.width);
        }
        caret.map(|(y, cx)| {
            let max_x = area.right().saturating_sub(1);
            Position::new((area.x + cx as u16).min(max_x), y)
        })
    }
}

fn state_of(word: &Word, i: usize, index: usize) -> WordState {
    use std::cmp::Ordering::*;
    match i.cmp(&index) {
        Equal => WordState::Active,
        Greater => WordState::Pending,
        Less if word.is_correct() => WordState::Typed,
        Less => WordState::Error,
    }
}

/// Builds one word. Correct letters are drawn in the text colour, wrong ones
/// show the expected letter in the error colour, untyped ones are dim, and
/// characters typed past the end follow in a darker error colour. A word
/// committed with a mistake is underlined. In free typing there is no
/// target, so everything typed is simply shown.
fn word_spans(word: &Word, state: WordState, freeform: bool) -> Vec<Span<'static>> {
    if freeform {
        return vec![Span::styled(word.typed_string(), theme::text())];
    }
    let underline = if state == WordState::Error {
        Modifier::UNDERLINED
    } else {
        Modifier::empty()
    };
    let letter = |c: char, style: Style| Span::styled(c.to_string(), style.add_modifier(underline));

    let typed = word.typed();
    let mut spans: Vec<Span<'static>> = word
        .target()
        .iter()
        .enumerate()
        .map(|(i, &expected)| {
            let style = match typed.get(i) {
                None => theme::sub(),
                Some(&c) if c == expected => theme::text(),
                Some(_) => theme::error(),
            };
            letter(expected, style)
        })
        .collect();
    spans.extend(word.extra().iter().map(|&c| letter(c, theme::extra())));
    spans
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(targets: &[&str]) -> Vec<Word> {
        targets.iter().map(|t| Word::new(t)).collect()
    }

    fn typed(target: &str, text: &str) -> Word {
        let mut w = Word::new(target);
        text.chars().for_each(|c| w.push(c));
        w
    }

    #[test]
    fn measures_words() {
        assert_eq!(word_width(&Word::new("abc"), false), 3);
        assert_eq!(word_width(&typed("ab", "abcd"), false), 4);
        assert_eq!(word_width(&typed("", "xyz"), true), 3);
    }

    #[test]
    fn lays_words_out_in_lines() {
        // "aa bb" fits in 5; "cc" wraps.
        let ws = words(&["aa", "bb", "cc", "dddddddd", "e"]);
        assert_eq!(layout(&ws, 0, 5, 5, false), vec![0..2, 2..3, 3..4, 4..5]);
        assert_eq!(layout(&ws, 1, 3, 80, false), vec![1..3]);
        assert!(layout(&ws, 2, 2, 80, false).is_empty());
    }

    #[test]
    fn scrolls_when_the_caret_reaches_the_third_line() {
        let ws = words(&["aa"; 20]);
        let mut view = WordsView::default();
        // Width 5 fits two words per line: lines are 0..2, 2..4, 4..6, ...
        view.scroll(&ws, 3, 5, false);
        assert_eq!(view.first(), 0);
        view.scroll(&ws, 4, 5, false);
        assert_eq!(view.first(), 2);
        view.scroll(&ws, 9, 5, false);
        assert_eq!(view.first(), 6);
        // Stepping back into a scrolled-away line brings it back.
        view.scroll(&ws, 5, 5, false);
        assert_eq!(view.first(), 5);
        view.reset();
        assert_eq!(view.first(), 0);
    }

    #[test]
    fn renders_letters_and_places_the_caret() {
        let ws = vec![typed("ab", "ab"), typed("cd", "cx"), Word::new("ef")];
        let mut view = WordsView::default();
        let area = Rect::new(2, 1, 20, 3);
        let mut buf = Buffer::empty(Rect::new(0, 0, 24, 5));
        let caret = view.render(&ws, 1, false, area, &mut buf);

        assert_eq!(caret, Some(Position::new(2 + 3 + 2, 1)));
        let row: String = (2..10).map(|x| buf[(x, 1)].symbol().to_owned()).collect();
        assert_eq!(row, "ab cd ef");
        assert_eq!(buf[(3, 1)].fg, theme::TEXT);
        assert_eq!(buf[(6, 1)].fg, theme::ERROR);
        assert_eq!(buf[(8, 1)].fg, theme::SUB);
    }

    #[test]
    fn underlines_committed_mistakes_and_shows_extra_letters() {
        let ws = vec![typed("ab", "abz"), Word::new("cd")];
        let mut view = WordsView::default();
        let area = Rect::new(0, 0, 20, 3);
        let mut buf = Buffer::empty(area);
        view.render(&ws, 1, false, area, &mut buf);
        assert_eq!(buf[(2, 0)].symbol(), "z");
        assert_eq!(buf[(2, 0)].fg, theme::EXTRA);
        assert!(buf[(0, 0)].modifier.contains(Modifier::UNDERLINED));
        assert!(!buf[(4, 0)].modifier.contains(Modifier::UNDERLINED));
    }

    #[test]
    fn renders_free_typing() {
        let ws = vec![typed("", "hey"), Word::default()];
        let mut view = WordsView::default();
        let area = Rect::new(0, 0, 20, 3);
        let mut buf = Buffer::empty(area);
        let caret = view.render(&ws, 1, true, area, &mut buf);
        assert_eq!(caret, Some(Position::new(4, 0)));
    }

    #[test]
    fn keeps_the_caret_inside_the_area() {
        let ws = vec![typed("ab", "abcdefghij")];
        let mut view = WordsView::default();
        let area = Rect::new(0, 0, 5, 3);
        let mut buf = Buffer::empty(area);
        let caret = view.render(&ws, 0, false, area, &mut buf);
        assert_eq!(caret, Some(Position::new(4, 0)));
    }
}
