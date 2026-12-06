//! Fixed passages to type.

use serde::Deserialize;

use crate::core::random::{Random, pick};
use crate::core::settings::QuoteLength;

/// A fixed passage and where it comes from.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Quote {
    pub text: String,
    #[serde(default)]
    pub source: String,
}

/// Whether a passage of `chars` characters belongs in a length category.
pub fn fits_length(length: QuoteLength, chars: usize) -> bool {
    match length {
        QuoteLength::Short => chars <= 100,
        QuoteLength::Medium => chars > 100 && chars <= 180,
        QuoteLength::Long => chars > 180,
        QuoteLength::All => true,
    }
}

/// Picks a quote in the requested length category, falling back to the
/// whole collection when the category is empty. `None` only when there are
/// no quotes at all.
pub fn pick_quote<'a>(
    quotes: &'a [Quote],
    length: QuoteLength,
    rng: &mut dyn Random,
) -> Option<&'a Quote> {
    let pool: Vec<&Quote> = quotes
        .iter()
        .filter(|q| fits_length(length, q.text.chars().count()))
        .collect();
    if pool.is_empty() {
        pick(rng, quotes)
    } else {
        pick(rng, &pool).copied()
    }
}

/// Splits a passage into the words the engine consumes.
pub fn split_words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_owned).collect()
}

/// Parses and validates quote data: a JSON array of `{ "text", "source" }`.
pub fn parse_quotes(json: &str) -> Result<Vec<Quote>, String> {
    let quotes: Vec<Quote> =
        serde_json::from_str(json).map_err(|e| format!("invalid quotes: {e}"))?;
    quotes
        .into_iter()
        .enumerate()
        .map(|(i, q)| {
            let text = q.text.trim();
            if text.is_empty() {
                Err(format!("quote {i} has no text"))
            } else {
                Ok(Quote {
                    text: text.to_owned(),
                    source: q.source,
                })
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::random::Mulberry32;

    fn quote(len: usize) -> Quote {
        Quote {
            text: "x".repeat(len),
            source: String::new(),
        }
    }

    #[test]
    fn classifies_lengths_at_the_boundaries() {
        assert!(fits_length(QuoteLength::Short, 100));
        assert!(!fits_length(QuoteLength::Short, 101));
        assert!(fits_length(QuoteLength::Medium, 101));
        assert!(fits_length(QuoteLength::Medium, 180));
        assert!(fits_length(QuoteLength::Long, 181));
        assert!(fits_length(QuoteLength::All, 0));
    }

    #[test]
    fn picks_from_the_requested_category() {
        let quotes = [quote(50), quote(150), quote(250)];
        let mut rng = Mulberry32::new(1);
        for _ in 0..20 {
            let q = pick_quote(&quotes, QuoteLength::Medium, &mut rng).unwrap();
            assert_eq!(q.text.len(), 150);
        }
    }

    #[test]
    fn falls_back_to_everything_when_a_category_is_empty() {
        let quotes = [quote(50)];
        let q = pick_quote(&quotes, QuoteLength::Long, &mut Mulberry32::new(1));
        assert_eq!(q, Some(&quotes[0]));
        assert_eq!(
            pick_quote(&[], QuoteLength::All, &mut Mulberry32::new(1)),
            None
        );
    }

    #[test]
    fn splits_on_any_whitespace() {
        assert_eq!(split_words("  a  b\n c\t"), ["a", "b", "c"]);
    }

    #[test]
    fn parses_and_validates_quotes() {
        let q = parse_quotes(r#"[{"text": " hi there ", "source": "me"}, {"text": "x"}]"#).unwrap();
        assert_eq!(q[0].text, "hi there");
        assert_eq!(q[0].source, "me");
        assert_eq!(q[1].source, "");
        assert!(
            parse_quotes(r#"[{"text": "  "}]"#)
                .unwrap_err()
                .contains("quote 0")
        );
        assert!(parse_quotes("{}").is_err());
    }
}
