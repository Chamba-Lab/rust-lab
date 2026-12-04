//! Lab 2.3 · References and borrowing.
//!
//! The catalog of a neighborhood library. Every function borrows what it
//! receives: it reads it and gives nothing back, and the caller keeps it.

// While a body is still `todo!()`, its parameters are unused and the compiler
// warns about each one. This line silences those warnings; delete it when you finish.
#![allow(unused_variables)]

/// Task 1: how many bytes the title of a book has.
pub fn title_length(title: &String) -> usize {
    todo!()
}

/// Task 2: whether a loan of `days` days is a long one: more than 14 days.
pub fn is_long_loan(days: &u32) -> bool {
    todo!()
}

/// Task 3: how many titles of a shelf have at least `min_length` bytes.
pub fn count_long_titles(shelf: &[String; 5], min_length: usize) -> usize {
    todo!()
}

/// Task 4: the label of a shelf: its section, a dash and its number, as in "B-12".
pub fn shelf_label(section: &String, number: u32) -> String {
    todo!()
}
