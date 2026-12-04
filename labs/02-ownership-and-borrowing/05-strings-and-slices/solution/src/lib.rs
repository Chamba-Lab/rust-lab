//! Lab 2.5 · Strings and slices.
//!
//! The messaging app of a school. Every function borrows a slice (`&str` or
//! `&[u32]`), so it accepts a whole value or just a part of one.

/// Task 1: the first word of a message: everything before the first space.
/// A message without spaces is one word.
pub fn first_word(text: &str) -> &str {
    let bytes = text.as_bytes();
    for i in 0..bytes.len() {
        if bytes[i] == b' ' {
            return &text[..i];
        }
    }
    text
}

/// Task 2: the average of any number of grades, with its decimals.
/// With no grades, the average is 0.0.
pub fn average(grades: &[u32]) -> f64 {
    if grades.is_empty() {
        return 0.0;
    }
    let mut sum = 0;
    for grade in grades {
        sum += grade;
    }
    sum as f64 / grades.len() as f64
}

/// Task 3: how many characters a message has, as a person counts them.
pub fn char_count(text: &str) -> usize {
    let mut count = 0;
    for _ in text.chars() {
        count += 1;
    }
    count
}

/// Task 4: the start of a message for the notification preview: its first
/// `max_chars` characters, or the whole message if it is shorter.
pub fn preview(message: &str, max_chars: usize) -> String {
    let mut result = String::new();
    let mut left = max_chars;
    for c in message.chars() {
        if left == 0 {
            break;
        }
        result.push(c);
        left -= 1;
    }
    result
}
