//! Project 2.P · A word counter.
//!
//! Every function borrows the text as a `&str` and copies nothing: counts are
//! numbers, and the longest word is a slice of the same text. A word is any
//! run of characters between whitespace (spaces, tabs or line breaks), so
//! punctuation stays part of its word: "hola," is one word.

/// How many words the text has.
pub fn word_count(text: &str) -> usize {
    let mut count = 0;
    for _ in text.split_whitespace() {
        count += 1;
    }
    count
}

/// How many lines the text has. A line break at the very end does not start
/// a new line, and "\r\n" (Windows) counts as one line break.
pub fn line_count(text: &str) -> usize {
    let mut count = 0;
    for _ in text.lines() {
        count += 1;
    }
    count
}

/// How many characters a word has, as a person counts them.
fn char_count(word: &str) -> usize {
    let mut count = 0;
    for _ in word.chars() {
        count += 1;
    }
    count
}

/// The longest word, measured in characters, as a slice of `text`. On a tie
/// the first one wins; a text without words gives "".
pub fn longest_word(text: &str) -> &str {
    let mut longest = "";
    let mut longest_chars = 0;
    for word in text.split_whitespace() {
        let chars = char_count(word);
        if chars > longest_chars {
            longest = word;
            longest_chars = chars;
        }
    }
    longest
}

/// How many times `word` appears as a whole word, with the same letters,
/// accents and capitals.
pub fn occurrences(text: &str, word: &str) -> usize {
    let mut count = 0;
    for candidate in text.split_whitespace() {
        if candidate == word {
            count += 1;
        }
    }
    count
}

/// The average length of the words, in characters. A text without words gives 0.0.
pub fn average_word_length(text: &str) -> f64 {
    let words = word_count(text);
    if words == 0 {
        return 0.0;
    }
    let mut chars = 0;
    for word in text.split_whitespace() {
        chars += char_count(word);
    }
    chars as f64 / words as f64
}
