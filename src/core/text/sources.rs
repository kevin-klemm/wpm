//! Text sources: what supplies the words of a test.

use std::rc::Rc;

use super::generator::{GeneratorOptions, generate_words};
use super::quotes::{Quote, split_words};
use crate::core::random::Random;

/// Supplies the words of a test. The engine asks for an initial batch, then
/// for more whenever the cursor nears the end of what it has. A finite source
/// returns an empty batch once it is exhausted.
pub trait TextSource {
    fn initial(&mut self) -> Vec<String>;
    fn more(&mut self) -> Vec<String>;
}

/// How many words a stream generates per request.
pub const DEFAULT_BATCH: usize = 50;

/// Random words from a pool: an endless stream, or a fixed number.
pub struct RandomWordSource {
    pool: Rc<[String]>,
    options: GeneratorOptions,
    rng: Box<dyn Random>,
    /// Words still to supply, or `None` for an endless stream.
    remaining: Option<usize>,
    batch: usize,
}

impl RandomWordSource {
    /// `total` is the number of words to supply, or `None` for a stream.
    pub fn new(
        pool: Rc<[String]>,
        options: GeneratorOptions,
        rng: Box<dyn Random>,
        total: Option<usize>,
    ) -> Self {
        Self {
            pool,
            options,
            rng,
            remaining: total,
            batch: DEFAULT_BATCH,
        }
    }

    /// Sets how many words a stream generates per request.
    pub fn with_batch(mut self, batch: usize) -> Self {
        self.batch = batch;
        self
    }

    fn take(&mut self, wanted: usize) -> Vec<String> {
        let n = self.remaining.map_or(wanted, |r| r.min(wanted));
        if let Some(r) = self.remaining.as_mut() {
            *r -= n;
        }
        generate_words(&self.pool, n, self.options, self.rng.as_mut())
    }
}

impl TextSource for RandomWordSource {
    /// A fixed-length test gets all of its words at once; a stream gets one
    /// batch.
    fn initial(&mut self) -> Vec<String> {
        let wanted = self.remaining.unwrap_or(self.batch);
        self.take(wanted)
    }

    fn more(&mut self) -> Vec<String> {
        self.take(self.batch)
    }
}

/// The words of a single passage.
pub struct QuoteSource {
    quote: Quote,
}

impl QuoteSource {
    pub fn new(quote: Quote) -> Self {
        Self { quote }
    }
}

impl TextSource for QuoteSource {
    fn initial(&mut self) -> Vec<String> {
        split_words(&self.quote.text)
    }

    fn more(&mut self) -> Vec<String> {
        Vec::new()
    }
}

/// No target text at all, for free typing.
pub struct EmptySource;

impl TextSource for EmptySource {
    fn initial(&mut self) -> Vec<String> {
        Vec::new()
    }

    fn more(&mut self) -> Vec<String> {
        Vec::new()
    }
}

/// Replays a fixed list of words first, then continues from another source.
/// Used to repeat a test over exactly the same text; a timed test that runs
/// past the replayed words carries on with fresh ones.
pub struct ReplaySource {
    words: Vec<String>,
    next: Box<dyn TextSource>,
}

impl ReplaySource {
    pub fn new(words: Vec<String>, next: Box<dyn TextSource>) -> Self {
        Self { words, next }
    }
}

impl TextSource for ReplaySource {
    fn initial(&mut self) -> Vec<String> {
        std::mem::take(&mut self.words)
    }

    fn more(&mut self) -> Vec<String> {
        self.next.more()
    }
}

/// A source over a fixed list of words, handy in tests and for custom text.
pub struct FixedSource {
    words: Vec<String>,
}

impl FixedSource {
    pub fn new<S: Into<String>>(words: impl IntoIterator<Item = S>) -> Self {
        Self {
            words: words.into_iter().map(Into::into).collect(),
        }
    }
}

impl TextSource for FixedSource {
    fn initial(&mut self) -> Vec<String> {
        std::mem::take(&mut self.words)
    }

    fn more(&mut self) -> Vec<String> {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::random::Mulberry32;

    fn pool() -> Rc<[String]> {
        ["a", "b", "c"].iter().map(|s| (*s).to_owned()).collect()
    }

    fn source(total: Option<usize>) -> RandomWordSource {
        RandomWordSource::new(
            pool(),
            GeneratorOptions::default(),
            Box::new(Mulberry32::new(1)),
            total,
        )
    }

    #[test]
    fn a_fixed_count_arrives_at_once_then_runs_dry() {
        let mut s = source(Some(7)).with_batch(3);
        assert_eq!(s.initial().len(), 7);
        assert!(s.more().is_empty());
    }

    #[test]
    fn a_stream_never_runs_dry() {
        let mut s = source(None).with_batch(4);
        assert_eq!(s.initial().len(), 4);
        for _ in 0..10 {
            assert_eq!(s.more().len(), 4);
        }
    }

    #[test]
    fn a_quote_supplies_its_words_once() {
        let mut s = QuoteSource::new(Quote {
            text: "to be or not".into(),
            source: String::new(),
        });
        assert_eq!(s.initial(), ["to", "be", "or", "not"]);
        assert!(s.more().is_empty());
    }

    #[test]
    fn empty_supplies_nothing() {
        assert!(EmptySource.initial().is_empty());
        assert!(EmptySource.more().is_empty());
    }

    #[test]
    fn replay_continues_from_the_next_source() {
        let mut s = ReplaySource::new(
            vec!["x".into(), "y".into()],
            Box::new(source(None).with_batch(2)),
        );
        assert_eq!(s.initial(), ["x", "y"]);
        assert_eq!(s.more().len(), 2);
    }

    #[test]
    fn fixed_supplies_its_words_once() {
        let mut s = FixedSource::new(["one", "two"]);
        assert_eq!(s.initial(), ["one", "two"]);
        assert!(s.more().is_empty());
    }
}
