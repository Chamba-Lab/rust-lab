//! Lab 2.5 · Strings and slices.
//!
//! The messaging app of a school. Every function borrows a slice (`&str` or
//! `&[u32]`), so it accepts a whole value or just a part of one.

// While a body is still `todo!()`, its parameters are unused and the compiler
// warns about each one. This line silences those warnings; delete it when you finish.
#![allow(unused_variables)]

/// Task 1: the first word of a message: everything before the first space.
/// A message without spaces is one word.
pub fn first_word(text: &str) -> &str {
    todo!()
}

/// Task 2: the average of any number of grades, with its decimals.
/// With no grades, the average is 0.0.
pub fn average(grades: &[u32]) -> f64 {
    todo!()
}

/// Task 3: how many characters a message has, as a person counts them.
pub fn char_count(text: &str) -> usize {
    todo!()
}

/// Task 4: the start of a message for the notification preview: its first
/// `max_chars` characters, or the whole message if it is shorter.
pub fn preview(message: &str, max_chars: usize) -> String {
    todo!()
}
