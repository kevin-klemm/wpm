//! The word lists and quotes compiled into the binary.

use std::cell::OnceCell;
use std::rc::Rc;

use crate::core::factory::ContentProvider;
use crate::core::settings::Language;
use crate::core::text::generator::parse_word_list;
use crate::core::text::quotes::{Quote, parse_quotes};

const ENGLISH: &str = include_str!("../data/english.txt");
const ENGLISH_1K: &str = include_str!("../data/english1k.txt");
const QUOTES: &str = include_str!("../data/quotes.json");

/// The bundled content, parsed on first use.
#[derive(Default)]
pub struct BundledContent {
    english: OnceCell<Rc<[String]>>,
    english_1k: OnceCell<Rc<[String]>>,
    quotes: OnceCell<Vec<Quote>>,
}

impl BundledContent {
    pub fn new() -> Self {
        Self::default()
    }
}

impl ContentProvider for BundledContent {
    fn words(&self, language: Language) -> Rc<[String]> {
        let (cell, raw) = match language {
            Language::English => (&self.english, ENGLISH),
            Language::English1k => (&self.english_1k, ENGLISH_1K),
        };
        Rc::clone(cell.get_or_init(|| parse_word_list(raw).into()))
    }

    fn quotes(&self) -> &[Quote] {
        self.quotes.get_or_init(|| {
            // The data is compiled in and checked by the tests below, so a
            // parse failure is a build defect rather than a runtime condition.
            parse_quotes(QUOTES).expect("bundled quotes are valid")
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::settings::QuoteLength;
    use crate::core::text::quotes::fits_length;

    #[test]
    fn bundles_both_word_lists() {
        let content = BundledContent::new();
        let english = content.words(Language::English);
        let english_1k = content.words(Language::English1k);
        assert!(english.len() >= 190, "{}", english.len());
        assert!(english_1k.len() >= 900, "{}", english_1k.len());
        assert!(
            english
                .iter()
                .chain(english_1k.iter())
                .all(|w| !w.is_empty() && !w.contains(char::is_whitespace))
        );
    }

    #[test]
    fn caches_word_lists() {
        let content = BundledContent::new();
        let a = content.words(Language::English);
        let b = content.words(Language::English);
        assert!(Rc::ptr_eq(&a, &b));
    }

    #[test]
    fn bundles_quotes_in_every_length() {
        let content = BundledContent::new();
        let quotes = content.quotes();
        assert!(!quotes.is_empty());
        for length in [QuoteLength::Short, QuoteLength::Medium, QuoteLength::Long] {
            assert!(
                quotes
                    .iter()
                    .any(|q| fits_length(length, q.text.chars().count())),
                "no {length} quote"
            );
        }
    }
}
