//! Random word generation, with optional numbers and punctuation.

use crate::core::random::{Random, pick, random_int};

/// Options that season plain words into harder text.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GeneratorOptions {
    pub punctuation: bool,
    pub numbers: bool,
}

/// Splits a newline-separated word list, dropping blank lines.
pub fn parse_word_list(raw: &str) -> Vec<String> {
    raw.lines()
        .map(str::trim)
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Draws `count` words at random from `pool`.
///
/// Consecutive duplicates are avoided, since a repeated word reads like a
/// rendering glitch mid-test. An empty pool yields no words.
pub fn generate_words(
    pool: &[String],
    count: usize,
    options: GeneratorOptions,
    rng: &mut dyn Random,
) -> Vec<String> {
    let mut out: Vec<String> = Vec::with_capacity(count);
    for _ in 0..count {
        let Some(mut word) = pick(rng, pool) else {
            return out;
        };
        while pool.len() > 1 && out.last() == Some(word) {
            word = pick(rng, pool).unwrap_or(word);
        }
        out.push(word.clone());
    }
    if options.numbers {
        apply_numbers(&mut out, rng);
    }
    if options.punctuation {
        apply_punctuation(&mut out, rng);
    }
    out
}

/// Replaces roughly one word in ten with a number of one to four digits.
pub fn apply_numbers(words: &mut [String], rng: &mut dyn Random) {
    for word in words.iter_mut() {
        if rng.next_f64() < 0.1 {
            let digits = 1 + random_int(rng, 4) as u32;
            *word = random_int(rng, 10usize.pow(digits)).to_string();
        }
    }
}

/// Adds sentence punctuation, capitals and the occasional quoted or bracketed
/// word, in roughly the proportions that make a line read like prose rather
/// than a word salad. The text always ends with a sentence mark.
pub fn apply_punctuation(words: &mut [String], rng: &mut dyn Random) {
    let Some(last) = words.len().checked_sub(1) else {
        return;
    };
    let mut start_sentence = true;

    for i in 0..words.len() {
        let mut w = std::mem::take(&mut words[i]);
        if start_sentence {
            w = capitalize(&w);
            start_sentence = false;
        }
        if is_numeric(&w) || i == last {
            words[i] = w;
            continue;
        }

        let r = rng.next_f64();
        if r < 0.04 {
            w = format!("\"{w}\"");
        } else if r < 0.07 {
            w = format!("({w})");
        } else if r < 0.1 {
            w.push_str("'s");
        } else if r < 0.14 {
            w.push(',');
        } else if r < 0.17 {
            w.push(';');
        } else if r < 0.19 {
            w.push(':');
        } else if r < 0.21 {
            w = format!("{w}-{}", words[i + 1]);
        } else if r < 0.3 {
            w.push(sentence_end(rng));
            start_sentence = true;
        }
        words[i] = w;
    }

    let ends_with_mark = words[last].ends_with(['.', '!', '?', ',', ';', ':']);
    if !ends_with_mark {
        words[last].push('.');
    }
}

fn sentence_end(rng: &mut dyn Random) -> char {
    match random_int(rng, 10) {
        0 => '!',
        1 | 2 => '?',
        _ => '.',
    }
}

fn is_numeric(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_digit())
}

/// Upper-cases the first letter, skipping any leading non-letters.
pub fn capitalize(s: &str) -> String {
    match s.char_indices().find(|(_, c)| c.is_alphabetic()) {
        Some((i, c)) => {
            let mut out = String::with_capacity(s.len());
            out.push_str(&s[..i]);
            out.extend(c.to_uppercase());
            out.push_str(&s[i + c.len_utf8()..]);
            out
        }
        None => s.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::random::Mulberry32;

    fn pool(words: &[&str]) -> Vec<String> {
        words.iter().map(|w| (*w).to_owned()).collect()
    }

    #[test]
    fn parses_word_lists() {
        assert_eq!(parse_word_list("a\r\n b \n\n c\n"), pool(&["a", "b", "c"]));
    }

    #[test]
    fn generates_the_requested_count_from_the_pool() {
        let p = pool(&["one", "two", "three"]);
        let words = generate_words(&p, 50, GeneratorOptions::default(), &mut Mulberry32::new(1));
        assert_eq!(words.len(), 50);
        assert!(words.iter().all(|w| p.contains(w)));
    }

    #[test]
    fn avoids_consecutive_duplicates() {
        let p = pool(&["a", "b"]);
        let words = generate_words(
            &p,
            200,
            GeneratorOptions::default(),
            &mut Mulberry32::new(9),
        );
        assert!(words.windows(2).all(|w| w[0] != w[1]));
    }

    #[test]
    fn allows_repeats_from_a_single_word_pool() {
        let words = generate_words(
            &pool(&["x"]),
            3,
            GeneratorOptions::default(),
            &mut Mulberry32::new(1),
        );
        assert_eq!(words, pool(&["x", "x", "x"]));
    }

    #[test]
    fn handles_empty_pools_and_counts() {
        let opts = GeneratorOptions::default();
        assert!(generate_words(&[], 5, opts, &mut Mulberry32::new(1)).is_empty());
        assert!(generate_words(&pool(&["a"]), 0, opts, &mut Mulberry32::new(1)).is_empty());
    }

    #[test]
    fn is_reproducible_from_a_seed() {
        let p = pool(&["a", "b", "c", "d"]);
        let opts = GeneratorOptions {
            punctuation: true,
            numbers: true,
        };
        let a = generate_words(&p, 30, opts, &mut Mulberry32::new(4));
        let b = generate_words(&p, 30, opts, &mut Mulberry32::new(4));
        assert_eq!(a, b);
    }

    #[test]
    fn mixes_in_numbers() {
        let mut words = vec!["word".to_owned(); 500];
        apply_numbers(&mut words, &mut Mulberry32::new(2));
        let numbers: Vec<_> = words.iter().filter(|w| is_numeric(w)).collect();
        assert!(
            numbers.len() > 20 && numbers.len() < 100,
            "{}",
            numbers.len()
        );
        assert!(numbers.iter().all(|n| n.len() <= 4));
    }

    #[test]
    fn punctuates_like_prose() {
        let mut words = vec!["word".to_owned(); 300];
        apply_punctuation(&mut words, &mut Mulberry32::new(3));
        assert!(words[0].starts_with('W'));
        assert!(
            words
                .last()
                .unwrap()
                .ends_with(['.', '!', '?', ',', ';', ':'])
        );
        assert!(words.iter().any(|w| w.ends_with(',')));
        assert!(
            words
                .iter()
                .any(|w| w.starts_with('"') || w.starts_with('('))
        );
        // The word after a sentence end is capitalized.
        for pair in words.windows(2) {
            if pair[0].ends_with(['.', '!', '?']) {
                assert!(
                    pair[1]
                        .chars()
                        .find(|c| c.is_alphabetic())
                        .unwrap()
                        .is_uppercase()
                );
            }
        }
    }

    #[test]
    fn ends_with_a_full_stop_when_needed() {
        let mut words = vec!["only".to_owned()];
        apply_punctuation(&mut words, &mut Mulberry32::new(1));
        assert_eq!(words, ["Only."]);
        let mut empty: Vec<String> = vec![];
        apply_punctuation(&mut empty, &mut Mulberry32::new(1));
        assert!(empty.is_empty());
    }

    #[test]
    fn capitalizes_the_first_letter() {
        assert_eq!(capitalize("hello"), "Hello");
        assert_eq!(capitalize("\"quoted\""), "\"Quoted\"");
        assert_eq!(capitalize("éclair"), "Éclair");
        assert_eq!(capitalize("123"), "123");
    }
}
