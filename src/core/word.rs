//! One target word and whatever has been typed against it.

/// A target word and the characters typed for it.
///
/// Characters are stored as `char`s so that positions line up with what is
/// drawn on screen, one cell per character.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Word {
    target: Vec<char>,
    typed: Vec<char>,
}

impl Word {
    pub fn new(target: &str) -> Self {
        Self {
            target: target.chars().collect(),
            typed: Vec::new(),
        }
    }

    pub fn target(&self) -> &[char] {
        &self.target
    }

    pub fn typed(&self) -> &[char] {
        &self.typed
    }

    pub fn target_string(&self) -> String {
        self.target.iter().collect()
    }

    pub fn typed_string(&self) -> String {
        self.typed.iter().collect()
    }

    /// Whether the word has been typed exactly.
    pub fn is_correct(&self) -> bool {
        self.typed == self.target
    }

    /// Whether any character has been typed for this word.
    pub fn is_started(&self) -> bool {
        !self.typed.is_empty()
    }

    /// Whether nothing typed so far is wrong. An unfinished word is still
    /// clean; one with characters past its end is not.
    pub fn is_clean(&self) -> bool {
        self.target.starts_with(&self.typed)
    }

    /// Characters typed past the end of the target.
    pub fn extra(&self) -> &[char] {
        self.typed.get(self.target.len()..).unwrap_or_default()
    }

    pub(crate) fn push(&mut self, c: char) {
        self.typed.push(c);
    }

    pub(crate) fn pop(&mut self) {
        self.typed.pop();
    }

    pub(crate) fn clear(&mut self) {
        self.typed.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(target: &str, text: &str) -> Word {
        let mut w = Word::new(target);
        text.chars().for_each(|c| w.push(c));
        w
    }

    #[test]
    fn reports_correctness_and_progress() {
        assert!(!Word::new("cat").is_started());
        assert!(typed("cat", "cat").is_correct());
        assert!(!typed("cat", "ca").is_correct());
        assert!(typed("cat", "ca").is_clean());
        assert!(!typed("cat", "cx").is_clean());
        assert!(!typed("cat", "cats").is_clean());
    }

    #[test]
    fn exposes_extra_characters() {
        assert_eq!(typed("ab", "abcd").extra(), &['c', 'd']);
        assert!(typed("ab", "a").extra().is_empty());
    }

    #[test]
    fn edits_typed_text() {
        let mut w = typed("dog", "dox");
        w.pop();
        assert_eq!(w.typed_string(), "do");
        w.clear();
        assert!(!w.is_started());
        assert_eq!(w.target_string(), "dog");
    }
}
