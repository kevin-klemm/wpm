//! Wrapping that breaks only between whole items, so an option such as
//! `english 1k` or a hint such as `^c quit` is never split across lines.

use ratatui::text::{Line, Span};

/// One unbreakable run of styled text.
pub type Item = Vec<Span<'static>>;

fn item_width(item: &Item) -> usize {
    item.iter().map(Span::width).sum()
}

/// Packs `items` into lines no wider than `width`, with `separator` between
/// items on the same line. An item wider than `width` gets a line to itself.
pub fn pack(items: Vec<Item>, separator: &Span<'static>, width: usize) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    let mut current: Vec<Span<'static>> = Vec::new();
    let mut used = 0;
    for item in items {
        let w = item_width(&item);
        if !current.is_empty() && used + separator.width() + w > width {
            lines.push(Line::from(std::mem::take(&mut current)));
            used = 0;
        }
        if !current.is_empty() {
            current.push(separator.clone());
            used += separator.width();
        }
        current.extend(item);
        used += w;
    }
    if !current.is_empty() {
        lines.push(Line::from(current));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items(words: &[&str]) -> Vec<Item> {
        words
            .iter()
            .map(|w| vec![Span::raw((*w).to_owned())])
            .collect()
    }

    fn texts(lines: &[Line]) -> Vec<String> {
        lines
            .iter()
            .map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect())
            .collect()
    }

    #[test]
    fn keeps_everything_on_one_line_when_it_fits() {
        let lines = pack(items(&["aa", "bb", "cc"]), &Span::raw(" | "), 12);
        assert_eq!(texts(&lines), ["aa | bb | cc"]);
    }

    #[test]
    fn breaks_between_items() {
        let lines = pack(items(&["aa", "bb", "cc"]), &Span::raw(" | "), 8);
        assert_eq!(texts(&lines), ["aa | bb", "cc"]);
    }

    #[test]
    fn gives_an_oversized_item_its_own_line() {
        let lines = pack(items(&["a", "toolongitem", "b"]), &Span::raw(" "), 4);
        assert_eq!(texts(&lines), ["a", "toolongitem", "b"]);
    }

    #[test]
    fn packs_nothing_into_no_lines() {
        assert!(pack(Vec::new(), &Span::raw(" "), 10).is_empty());
    }
}
