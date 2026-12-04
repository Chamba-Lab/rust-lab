//! Lab 2.3 · References and borrowing.
//!
//! The catalog of a neighborhood library. Every function borrows what it
//! receives: it reads it and gives nothing back, and the caller keeps it.

/// Task 1: how many bytes the title of a book has.
pub fn title_length(title: &String) -> usize {
    title.len()
}

/// Task 2: whether a loan of `days` days is a long one: more than 14 days.
pub fn is_long_loan(days: &u32) -> bool {
    *days > 14
}

/// Task 3: how many titles of a shelf have at least `min_length` bytes.
pub fn count_long_titles(shelf: &[String; 5], min_length: usize) -> usize {
    let mut count = 0;
    for title in shelf {
        if title.len() >= min_length {
            count += 1;
        }
    }
    count
}

/// Task 4: the label of a shelf: its section, a dash and its number, as in "B-12".
pub fn shelf_label(section: &String, number: u32) -> String {
    format!("{section}-{number}")
}
