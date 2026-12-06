//! Builds typing tests from settings.

use std::rc::Rc;

use super::clock::Clock;
use super::random::{Random, fork};
use super::rules::ModeRules;
use super::settings::{Language, Mode, TestSettings};
use super::text::generator::GeneratorOptions;
use super::text::quotes::{Quote, pick_quote};
use super::text::sources::{EmptySource, QuoteSource, RandomWordSource, ReplaySource, TextSource};
use super::typing_test::TypingTest;

/// Where the words and quotes come from.
pub trait ContentProvider {
    fn words(&self, language: Language) -> Rc<[String]>;
    fn quotes(&self) -> &[Quote];
}

/// A test together with what it was built from.
pub struct PreparedTest {
    pub settings: TestSettings,
    pub test: TypingTest,
    /// The passage being typed, in quote mode.
    pub quote: Option<Quote>,
}

/// Builds typing tests from settings.
pub struct TestFactory {
    content: Box<dyn ContentProvider>,
    rng: Box<dyn Random>,
    clock: Rc<dyn Clock>,
}

impl TestFactory {
    pub fn new(
        content: Box<dyn ContentProvider>,
        rng: Box<dyn Random>,
        clock: Rc<dyn Clock>,
    ) -> Self {
        Self {
            content,
            rng,
            clock,
        }
    }

    /// A new test with freshly generated text.
    pub fn create(&mut self, settings: TestSettings) -> PreparedTest {
        if settings.mode == Mode::Quote {
            let quote = pick_quote(
                self.content.quotes(),
                settings.quote_length,
                self.rng.as_mut(),
            )
            .cloned();
            let source: Box<dyn TextSource> = match &quote {
                Some(q) => Box::new(QuoteSource::new(q.clone())),
                None => Box::new(EmptySource),
            };
            return self.build(settings, source, quote);
        }
        let source = self.word_source(&settings);
        self.build(settings, source, None)
    }

    /// A new test over exactly the same text as `previous`. A timed test
    /// that runs past the replayed words carries on with fresh ones.
    pub fn repeat(&mut self, previous: &PreparedTest) -> PreparedTest {
        let settings = previous.settings;
        let continuation: Box<dyn TextSource> = if settings.mode == Mode::Time {
            self.word_source(&settings)
        } else {
            Box::new(EmptySource)
        };
        let targets = if previous.test.is_freeform() {
            Vec::new()
        } else {
            previous.test.targets()
        };
        let source = Box::new(ReplaySource::new(targets, continuation));
        self.build(settings, source, previous.quote.clone())
    }

    fn word_source(&mut self, settings: &TestSettings) -> Box<dyn TextSource> {
        let total = match settings.mode {
            Mode::Time => None,
            Mode::Words => Some(settings.word_count as usize),
            Mode::Quote | Mode::Zen => return Box::new(EmptySource),
        };
        let options = GeneratorOptions {
            punctuation: settings.punctuation,
            numbers: settings.numbers,
        };
        Box::new(RandomWordSource::new(
            self.content.words(settings.language),
            options,
            Box::new(fork(self.rng.as_mut())),
            total,
        ))
    }

    fn build(
        &self,
        settings: TestSettings,
        source: Box<dyn TextSource>,
        quote: Option<Quote>,
    ) -> PreparedTest {
        let rules = ModeRules::for_settings(&settings);
        PreparedTest {
            settings,
            test: TypingTest::new(rules, source, Rc::clone(&self.clock)),
            quote,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::clock::ManualClock;
    use crate::core::random::Mulberry32;
    use crate::core::settings::QuoteLength;

    struct Fixture {
        quotes: Vec<Quote>,
    }

    impl ContentProvider for Fixture {
        fn words(&self, language: Language) -> Rc<[String]> {
            let word = match language {
                Language::English => "en",
                Language::English1k => "k",
            };
            Rc::from(vec![word.to_owned()])
        }

        fn quotes(&self) -> &[Quote] {
            &self.quotes
        }
    }

    fn factory(quotes: Vec<Quote>) -> TestFactory {
        TestFactory::new(
            Box::new(Fixture { quotes }),
            Box::new(Mulberry32::new(1)),
            Rc::new(ManualClock::new()),
        )
    }

    fn settings(mode: Mode) -> TestSettings {
        TestSettings {
            mode,
            ..TestSettings::default()
        }
    }

    fn quote(text: &str) -> Quote {
        Quote {
            text: text.into(),
            source: "src".into(),
        }
    }

    #[test]
    fn creates_a_words_test_of_the_requested_length() {
        let mut f = factory(vec![]);
        let p = f.create(TestSettings {
            word_count: 10,
            language: Language::English1k,
            ..settings(Mode::Words)
        });
        assert_eq!(p.test.targets(), vec!["k"; 10]);
        assert!(p.quote.is_none());
    }

    #[test]
    fn creates_an_endless_time_test() {
        let mut f = factory(vec![]);
        let p = f.create(settings(Mode::Time));
        assert_eq!(p.test.words().len(), 50);
        assert_eq!(p.test.rules().time_limit_ms, Some(30_000.0));
    }

    #[test]
    fn creates_a_quote_test() {
        let mut f = factory(vec![quote("to be or not")]);
        let p = f.create(TestSettings {
            quote_length: QuoteLength::Short,
            ..settings(Mode::Quote)
        });
        assert_eq!(p.test.targets(), ["to", "be", "or", "not"]);
        assert_eq!(p.quote, Some(quote("to be or not")));
    }

    #[test]
    fn copes_with_no_quotes() {
        let mut f = factory(vec![]);
        let p = f.create(settings(Mode::Quote));
        assert_eq!(p.test.targets(), [""]);
        assert!(p.quote.is_none());
    }

    #[test]
    fn creates_a_zen_test_with_no_text() {
        let mut f = factory(vec![]);
        let p = f.create(settings(Mode::Zen));
        assert!(p.test.is_freeform());
        assert_eq!(p.test.targets(), [""]);
    }

    #[test]
    fn repeats_the_same_words() {
        let mut f = factory(vec![quote("a b c")]);
        let first = f.create(settings(Mode::Quote));
        let again = f.repeat(&first);
        assert_eq!(again.test.targets(), first.test.targets());
        assert_eq!(again.quote, first.quote);
        assert_eq!(again.settings, first.settings);
    }

    #[test]
    fn a_repeated_time_test_continues_with_fresh_words() {
        let mut f = factory(vec![]);
        let first = f.create(settings(Mode::Time));
        let mut again = f.repeat(&first);
        assert_eq!(again.test.targets(), first.test.targets());
        for _ in 0..first.test.words().len() {
            "en ".chars().for_each(|c| again.test.type_char(c));
        }
        assert!(!again.test.is_finished());
        assert!(again.test.words().len() > first.test.words().len());
    }

    #[test]
    fn a_repeated_zen_test_starts_empty() {
        let mut f = factory(vec![]);
        let mut first = f.create(settings(Mode::Zen));
        "abc ".chars().for_each(|c| first.test.type_char(c));
        let again = f.repeat(&first);
        assert_eq!(again.test.targets(), [""]);
    }
}
