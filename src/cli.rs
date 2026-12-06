//! Command-line options.

use clap::Parser;

use crate::core::settings::{Language, MAX_SECONDS, MAX_WORDS, Mode, QuoteLength, TestSettings};

/// A minimal typing test for the terminal.
///
/// Options set up the first test; between tests, the arrow keys and ^p ^n ^l
/// change them. Settings and personal bests are kept in ~/.config/wpm.
#[derive(Debug, Default, Parser)]
#[command(name = "wpm", version, about, long_about)]
pub struct Cli {
    /// Timed test lasting SECONDS
    #[arg(short, long, value_name = "SECONDS", group = "mode",
          value_parser = clap::value_parser!(u32).range(1..=i64::from(MAX_SECONDS)))]
    pub time: Option<u32>,

    /// Test of COUNT words
    #[arg(short, long, value_name = "COUNT", group = "mode",
          value_parser = clap::value_parser!(u32).range(1..=i64::from(MAX_WORDS)))]
    pub words: Option<u32>,

    /// Type a quote: short, medium, long or all
    #[arg(short, long, value_name = "LENGTH", group = "mode",
          num_args = 0..=1, default_missing_value = "all")]
    pub quote: Option<QuoteLength>,

    /// Free typing with no target text; Esc finishes
    #[arg(short, long, group = "mode")]
    pub zen: bool,

    /// Add punctuation and capitals
    #[arg(short, long)]
    pub punctuation: bool,

    /// Mix in numbers
    #[arg(short, long)]
    pub numbers: bool,

    /// Word list: english (200 words) or english1k (1000 words)
    #[arg(short, long, value_name = "LIST")]
    pub language: Option<Language>,

    /// Print personal bests and exit
    #[arg(long)]
    pub stats: bool,
}

impl Cli {
    /// Applies the options on top of `settings`. Options not given leave
    /// the saved value alone.
    pub fn apply(&self, settings: TestSettings) -> TestSettings {
        let mut s = settings;
        if let Some(seconds) = self.time {
            s.mode = Mode::Time;
            s.seconds = seconds;
        }
        if let Some(count) = self.words {
            s.mode = Mode::Words;
            s.word_count = count;
        }
        if let Some(length) = self.quote {
            s.mode = Mode::Quote;
            s.quote_length = length;
        }
        if self.zen {
            s.mode = Mode::Zen;
        }
        if self.punctuation {
            s.punctuation = true;
        }
        if self.numbers {
            s.numbers = true;
        }
        if let Some(language) = self.language {
            s.language = language;
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    fn parse(args: &[&str]) -> Result<Cli, clap::Error> {
        Cli::try_parse_from(std::iter::once("wpm").chain(args.iter().copied()))
    }

    #[test]
    fn the_command_definition_is_valid() {
        Cli::command().debug_assert();
    }

    #[test]
    fn no_options_keep_the_saved_settings() {
        let saved = TestSettings {
            mode: Mode::Words,
            punctuation: true,
            ..TestSettings::default()
        };
        assert_eq!(parse(&[]).unwrap().apply(saved), saved);
    }

    #[test]
    fn selects_modes() {
        let d = TestSettings::default();
        let t = parse(&["-t", "60"]).unwrap().apply(d);
        assert_eq!((t.mode, t.seconds), (Mode::Time, 60));
        let w = parse(&["--words", "50"]).unwrap().apply(d);
        assert_eq!((w.mode, w.word_count), (Mode::Words, 50));
        let q = parse(&["-q", "long"]).unwrap().apply(d);
        assert_eq!((q.mode, q.quote_length), (Mode::Quote, QuoteLength::Long));
        let any = parse(&["--quote"]).unwrap().apply(d);
        assert_eq!(any.quote_length, QuoteLength::All);
        assert_eq!(parse(&["-z"]).unwrap().apply(d).mode, Mode::Zen);
    }

    #[test]
    fn sets_modifiers() {
        let s = parse(&["-pn", "-l", "english1k"])
            .unwrap()
            .apply(TestSettings::default());
        assert!(s.punctuation && s.numbers);
        assert_eq!(s.language, Language::English1k);
    }

    #[test]
    fn rejects_conflicting_or_invalid_options() {
        assert!(parse(&["-t", "30", "-z"]).is_err());
        assert!(parse(&["-t", "0"]).is_err());
        assert!(parse(&["-w", "5000"]).is_err());
        assert!(parse(&["-q", "huge"]).is_err());
        assert!(parse(&["-l", "klingon"]).is_err());
    }
}
