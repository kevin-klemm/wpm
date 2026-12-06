//! The test configuration: types, defaults, validation, labels and the
//! changes the settings bar can make.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// How a test is bounded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Time,
    Words,
    Quote,
    Zen,
}

/// Quote length categories, by character count.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum QuoteLength {
    Short,
    Medium,
    Long,
    All,
}

/// The built-in word lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    /// The 200 most common English words.
    English,
    /// The 1000 most common English words.
    English1k,
}

/// Durations offered for time mode, in seconds.
pub const TIME_PRESETS: [u32; 4] = [15, 30, 60, 120];
/// Lengths offered for words mode.
pub const WORD_PRESETS: [u32; 4] = [10, 25, 50, 100];
/// The longest time-mode test the settings accept, in seconds.
pub const MAX_SECONDS: u32 = 3600;
/// The longest words-mode test the settings accept.
pub const MAX_WORDS: u32 = 1000;

macro_rules! named_enum {
    ($ty:ident { $($variant:ident => $name:literal),+ $(,)? }) => {
        impl $ty {
            /// Every value, in display order.
            pub const ALL: &'static [$ty] = &[$($ty::$variant),+];

            /// The name used in settings files, labels and the CLI.
            pub fn name(self) -> &'static str {
                match self {
                    $($ty::$variant => $name),+
                }
            }
        }

        impl fmt::Display for $ty {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.name())
            }
        }

        impl FromStr for $ty {
            type Err = String;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                Self::ALL
                    .iter()
                    .copied()
                    .find(|v| v.name().eq_ignore_ascii_case(s))
                    .ok_or_else(|| {
                        let names: Vec<_> = Self::ALL.iter().map(|v| v.name()).collect();
                        format!("expected one of: {}", names.join(", "))
                    })
            }
        }
    };
}

named_enum!(Mode { Time => "time", Words => "words", Quote => "quote", Zen => "zen" });
named_enum!(QuoteLength { Short => "short", Medium => "medium", Long => "long", All => "all" });
named_enum!(Language { English => "english", English1k => "english1k" });

impl Mode {
    /// Whether the punctuation, numbers and language options affect this
    /// mode's text.
    pub fn uses_generated_words(self) -> bool {
        matches!(self, Mode::Time | Mode::Words)
    }
}

impl Language {
    /// The name shown in the settings bar.
    pub fn label(self) -> &'static str {
        match self {
            Language::English => "english",
            Language::English1k => "english 1k",
        }
    }
}

/// Everything needed to generate a test.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TestSettings {
    pub mode: Mode,
    /// Duration of a time-mode test.
    pub seconds: u32,
    /// Length of a words-mode test.
    pub word_count: u32,
    pub quote_length: QuoteLength,
    pub language: Language,
    /// Adds sentence punctuation and capitals to generated words.
    pub punctuation: bool,
    /// Replaces some generated words with numbers.
    pub numbers: bool,
}

impl Default for TestSettings {
    fn default() -> Self {
        Self {
            mode: Mode::Time,
            seconds: 30,
            word_count: 25,
            quote_length: QuoteLength::Medium,
            language: Language::English,
            punctuation: false,
            numbers: false,
        }
    }
}

/// A single change the settings bar can make.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingChange {
    /// Moves to the next (positive) or previous (negative) mode.
    Mode(isize),
    /// Moves through the current mode's duration, word count or quote length.
    Length(isize),
    TogglePunctuation,
    ToggleNumbers,
    /// Moves to the next word list.
    Language,
}

impl TestSettings {
    /// Coerces untrusted input, such as settings read back from disk, into
    /// valid settings. Anything missing or malformed takes its default.
    pub fn normalize(input: &Value) -> Self {
        let d = Self::default();
        let field = |key: &str| input.get(key);
        let parsed = |key: &str| field(key).and_then(Value::as_str);
        let positive = |key: &str, max: u32| {
            field(key)
                .and_then(Value::as_u64)
                .filter(|n| (1..=u64::from(max)).contains(n))
                .and_then(|n| u32::try_from(n).ok())
        };
        let flag = |key: &str| field(key).and_then(Value::as_bool);
        Self {
            mode: parsed("mode")
                .and_then(|s| s.parse().ok())
                .unwrap_or(d.mode),
            seconds: positive("seconds", MAX_SECONDS).unwrap_or(d.seconds),
            word_count: positive("wordCount", MAX_WORDS).unwrap_or(d.word_count),
            quote_length: parsed("quoteLength")
                .and_then(|s| s.parse().ok())
                .unwrap_or(d.quote_length),
            language: parsed("language")
                .and_then(|s| s.parse().ok())
                .unwrap_or(d.language),
            punctuation: flag("punctuation").unwrap_or(d.punctuation),
            numbers: flag("numbers").unwrap_or(d.numbers),
        }
    }

    /// The short description of a configuration, shown in the UI and used to
    /// group personal bests, for example `time 30` or `words 50 punctuation`.
    pub fn label(&self) -> String {
        let mut parts: Vec<String> = vec![self.mode.name().to_owned()];
        match self.mode {
            Mode::Time => parts.push(self.seconds.to_string()),
            Mode::Words => parts.push(self.word_count.to_string()),
            Mode::Quote => parts.push(self.quote_length.name().to_owned()),
            Mode::Zen => {}
        }
        if self.mode.uses_generated_words() {
            if self.language != Self::default().language {
                parts.push(self.language.name().to_owned());
            }
            if self.punctuation {
                parts.push("punctuation".to_owned());
            }
            if self.numbers {
                parts.push("numbers".to_owned());
            }
        }
        parts.join(" ")
    }

    /// The settings after `change`. Options a mode does not use are left
    /// alone, so a change never alters something the user cannot see.
    pub fn apply(self, change: SettingChange) -> Self {
        let generated = self.mode.uses_generated_words();
        match change {
            SettingChange::Mode(step) => Self {
                mode: cycle(Mode::ALL, self.mode, step),
                ..self
            },
            SettingChange::Length(step) => match self.mode {
                Mode::Time => Self {
                    seconds: cycle(&TIME_PRESETS, self.seconds, step),
                    ..self
                },
                Mode::Words => Self {
                    word_count: cycle(&WORD_PRESETS, self.word_count, step),
                    ..self
                },
                Mode::Quote => Self {
                    quote_length: cycle(QuoteLength::ALL, self.quote_length, step),
                    ..self
                },
                Mode::Zen => self,
            },
            SettingChange::TogglePunctuation if generated => Self {
                punctuation: !self.punctuation,
                ..self
            },
            SettingChange::ToggleNumbers if generated => Self {
                numbers: !self.numbers,
                ..self
            },
            SettingChange::Language if generated => Self {
                language: cycle(Language::ALL, self.language, 1),
                ..self
            },
            SettingChange::TogglePunctuation
            | SettingChange::ToggleNumbers
            | SettingChange::Language => self,
        }
    }
}

/// Steps through `items` from `current`, wrapping at both ends. A value not
/// in the list (a custom length from the command line) moves to the first
/// item going forwards and the last going backwards.
fn cycle<T: Copy + PartialEq>(items: &[T], current: T, step: isize) -> T {
    let n = items.len() as isize;
    let i = match items.iter().position(|&x| x == current) {
        Some(i) => (i as isize + step).rem_euclid(n),
        None if step < 0 => n - 1,
        None => 0,
    };
    items[i as usize]
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn normalizes_valid_settings_unchanged() {
        let s = TestSettings {
            mode: Mode::Words,
            seconds: 60,
            word_count: 50,
            quote_length: QuoteLength::Long,
            language: Language::English1k,
            punctuation: true,
            numbers: true,
        };
        let value = serde_json::to_value(s).unwrap();
        assert_eq!(TestSettings::normalize(&value), s);
    }

    #[test]
    fn normalizes_garbage_to_defaults() {
        let d = TestSettings::default();
        assert_eq!(TestSettings::normalize(&json!(null)), d);
        assert_eq!(TestSettings::normalize(&json!("nope")), d);
        let bad = json!({
            "mode": "sprint", "seconds": 0, "wordCount": 5000,
            "quoteLength": 3, "language": "klingon", "punctuation": "yes"
        });
        assert_eq!(TestSettings::normalize(&bad), d);
    }

    #[test]
    fn keeps_valid_fields_next_to_invalid_ones() {
        let s = TestSettings::normalize(&json!({ "mode": "zen", "seconds": -4 }));
        assert_eq!(s.mode, Mode::Zen);
        assert_eq!(s.seconds, 30);
    }

    #[test]
    fn labels_configurations() {
        let d = TestSettings::default();
        assert_eq!(d.label(), "time 30");
        let words = TestSettings {
            mode: Mode::Words,
            word_count: 50,
            punctuation: true,
            numbers: true,
            language: Language::English1k,
            ..d
        };
        assert_eq!(words.label(), "words 50 english1k punctuation numbers");
        let quote = TestSettings {
            mode: Mode::Quote,
            punctuation: true,
            ..d
        };
        assert_eq!(quote.label(), "quote medium");
        let zen = TestSettings {
            mode: Mode::Zen,
            ..d
        };
        assert_eq!(zen.label(), "zen");
    }

    #[test]
    fn parses_names_case_insensitively() {
        assert_eq!("Quote".parse::<Mode>(), Ok(Mode::Quote));
        assert_eq!("english1k".parse::<Language>(), Ok(Language::English1k));
        let err = "huge".parse::<QuoteLength>().unwrap_err();
        assert!(err.contains("short, medium, long, all"), "{err}");
    }

    #[test]
    fn cycles_modes_and_lengths() {
        let d = TestSettings::default();
        assert_eq!(d.apply(SettingChange::Mode(1)).mode, Mode::Words);
        assert_eq!(d.apply(SettingChange::Mode(-1)).mode, Mode::Zen);
        assert_eq!(d.apply(SettingChange::Length(1)).seconds, 60);
        assert_eq!(d.apply(SettingChange::Length(-2)).seconds, 120);

        let words = TestSettings {
            mode: Mode::Words,
            ..d
        };
        assert_eq!(words.apply(SettingChange::Length(1)).word_count, 50);
        let quote = TestSettings {
            mode: Mode::Quote,
            ..d
        };
        assert_eq!(
            quote.apply(SettingChange::Length(1)).quote_length,
            QuoteLength::Long
        );
        let zen = TestSettings {
            mode: Mode::Zen,
            ..d
        };
        assert_eq!(zen.apply(SettingChange::Length(1)), zen);
    }

    #[test]
    fn moves_a_custom_length_onto_the_presets() {
        let custom = TestSettings {
            seconds: 45,
            ..TestSettings::default()
        };
        assert_eq!(custom.apply(SettingChange::Length(1)).seconds, 15);
        assert_eq!(custom.apply(SettingChange::Length(-1)).seconds, 120);
    }

    #[test]
    fn toggles_modifiers_only_where_they_apply() {
        let d = TestSettings::default();
        let p = d.apply(SettingChange::TogglePunctuation);
        assert!(p.punctuation);
        assert!(!p.apply(SettingChange::TogglePunctuation).punctuation);
        assert!(d.apply(SettingChange::ToggleNumbers).numbers);
        assert_eq!(
            d.apply(SettingChange::Language).language,
            Language::English1k
        );

        let quote = TestSettings {
            mode: Mode::Quote,
            ..d
        };
        for change in [
            SettingChange::TogglePunctuation,
            SettingChange::ToggleNumbers,
            SettingChange::Language,
        ] {
            assert_eq!(quote.apply(change), quote);
        }
    }
}
